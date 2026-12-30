//! Getting update information (U06) and installers (U07).

use std::{
    cmp::Reverse,
    error::Error,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use futures::{StreamExt, stream::FuturesUnordered};
use reqwest::{Response, StatusCode, Url, header, redirect};
use roamkey_ipc::update::UpdateError;
use sha2::{Digest, Sha256};
use tokio::{
    fs::{self, File},
    io::{AsyncSeekExt, AsyncWriteExt},
    time::{sleep, timeout},
};

use super::{
    feed::{Feed, MAX_FEED_BYTES, Package, TrustedKey, is_secure_url},
    keys,
    version::Version,
};

/// The same for everyone: requests say nothing about this computer.
const USER_AGENT: &str = "RoamKey";
const MAX_REDIRECTS: usize = 5;
/// How often every address is tried without getting any further before a
/// download fails.
const ROUNDS: usize = 2;
/// Progress is reported this often even when the percentage stays the same.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(500);

/// Cheap to clone.
#[derive(Clone)]
pub struct Client {
    limits: Limits,
}

/// Tests use shorter ones.
#[derive(Clone, Copy)]
struct Limits {
    connect: Duration,
    /// For one source of update information, from the request to the last byte.
    feed: Duration,
    /// For comparing the speed of the download addresses.
    probe: Duration,
    probe_bytes: u64,
    /// Without any data for this long, another address is used.
    stall: Duration,
    /// Before trying the same addresses again.
    pause: Duration,
    /// Getting this much further, in bytes, makes more tries worthwhile.
    advance: u64,
    /// Tries of one download, however far each of them gets.
    tries: usize,
}

const LIMITS: Limits = Limits {
    connect: Duration::from_secs(10),
    feed: Duration::from_secs(15),
    probe: Duration::from_secs(4),
    probe_bytes: 256 * 1024,
    stall: Duration::from_secs(20),
    pause: Duration::from_secs(2),
    advance: 64 * 1024,
    tries: 200,
};

impl Client {
    pub fn new() -> Result<Self, UpdateError> {
        Ok(Self { limits: LIMITS })
    }

    /// Ask all `sources` at once and return the first answer that is genuine
    /// and not older than `seen_sequence`, with its text. With `want`, an answer
    /// without that version only counts once the others have failed or lack
    /// it, too, unless it says that the version was withdrawn.
    pub async fn feed(
        &self,
        sources: &[String],
        keys: &[TrustedKey],
        seen_sequence: u64,
        want: Option<Version>,
    ) -> Result<(String, Feed), UpdateError> {
        let http = &self.http(sources).await?;
        let mut answers: FuturesUnordered<_> = sources
            .iter()
            .map(|source| async move {
                let answer = timeout(self.limits.feed, feed_text(http, source))
                    .await
                    .unwrap_or_else(|_| Err(NoFeed::Unreachable("no answer in time".to_owned())))
                    .and_then(|text| {
                        let feed = Feed::open(&text, keys, seen_sequence)
                            .map_err(|e| NoFeed::Bad(e.to_string()))?;
                        Ok((text, feed))
                    });
                (source, answer)
            })
            .collect();

        let mut without_want: Option<(String, Feed)> = None;
        let mut only_bad = !sources.is_empty();
        while let Some((source, answer)) = answers.next().await {
            match answer {
                Ok((text, feed)) => {
                    let settled = want.is_none_or(|version| {
                        feed.release(version).is_some() || feed.withdrawn.contains(&version)
                    });
                    if settled {
                        return Ok((text, feed));
                    }
                    if without_want
                        .as_ref()
                        .is_none_or(|(_, other)| other.sequence < feed.sequence)
                    {
                        without_want = Some((text, feed));
                    }
                }
                Err(NoFeed::Bad(why)) => {
                    log::warn!("update information from {} refused: {why}", host(source));
                }
                Err(NoFeed::Unreachable(why)) => {
                    log::warn!("no update information from {}: {why}", host(source));
                    only_bad = false;
                }
            }
        }
        without_want.ok_or(if only_bad {
            UpdateError::BadInfo
        } else {
            UpdateError::NoInfo
        })
    }

    /// Download `package` to `to` and check its size and SHA-256. `progress`
    /// gets percentages from 0 to 100. Dropping the future stops the download;
    /// on an error, and only then, nothing is left at `to`.
    ///
    /// Until it is complete the file is next to `to`, with `.part` appended. It
    /// stays there when the future is dropped.
    pub async fn download(
        &self,
        package: &Package,
        to: &Path,
        progress: impl FnMut(u8),
    ) -> Result<(), UpdateError> {
        let part = part_path(to);
        let result = self.download_via(package, &part, to, progress).await;
        if result.is_err() {
            let _ = fs::remove_file(&part).await;
        }
        result
    }

    async fn download_via(
        &self,
        package: &Package,
        part: &Path,
        to: &Path,
        progress: impl FnMut(u8),
    ) -> Result<(), UpdateError> {
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir).await.map_err(file_error)?;
        }
        match fs::remove_file(to).await {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(file_error(e)),
            _ => (),
        }
        let mut file = Partial::create(part).await?;
        let mut progress = Progress::new(package.size, progress);
        progress.at(0);

        let http = self.http(&package.urls).await?;
        let urls = self.by_speed(&http, package).await;
        let mut corrupt = false;
        let mut only_wrong_size = true;
        // Since the download last got further, to `reached`. That is never lowered
        // when an address without ranges starts over, or it could go on forever.
        let mut tries = 0;
        let mut reached = 0;
        for url in urls.iter().cycle().take(self.limits.tries) {
            if tries == ROUNDS * urls.len() {
                break;
            }
            if tries > 0 && tries % urls.len() == 0 {
                sleep(self.limits.pause).await;
            }
            tries += 1;

            let restarts = file.restarts;
            let fault = match self
                .transfer(&http, url, package.size, &mut file, &mut progress)
                .await
            {
                Ok(()) if file.sha256() == package.sha256 => {
                    file.finish().await?;
                    return fs::rename(part, to).await.map_err(file_error);
                }
                Ok(()) => Fault::Corrupt("wrong checksum"),
                Err(fault) => fault,
            };
            if file.restarts == restarts && file.len >= reached + self.limits.advance {
                reached = file.len;
                tries = 0;
            }
            match fault {
                Fault::Here(e) => return Err(e),
                Fault::Source(why) => {
                    log::warn!("update download from {}: {why}", host(url));
                    only_wrong_size = false;
                }
                Fault::WrongSize => {
                    log::warn!("update download from {}: wrong size", host(url));
                }
                // The start can be from another address than the end, so nothing
                // of it is of use.
                Fault::Corrupt(why) => {
                    log::warn!("update download from {}: {why}", host(url));
                    if corrupt {
                        return Err(UpdateError::Corrupt);
                    }
                    corrupt = true;
                    tries = 0;
                    reached = 0;
                    file.restart().await?;
                }
            }
        }
        Err(if only_wrong_size {
            UpdateError::Corrupt
        } else {
            UpdateError::Download
        })
    }

    /// The addresses of `package`, fastest first. All are asked for the same
    /// part of the file, so the first to deliver it is the fastest.
    async fn by_speed<'a>(&self, http: &reqwest::Client, package: &'a Package) -> Vec<&'a str> {
        let urls: Vec<&str> = package.urls.iter().map(String::as_str).collect();
        if urls.len() < 2 {
            return urls;
        }
        let received: Vec<_> = urls.iter().map(|_| AtomicU64::new(0)).collect();
        let mut probes: FuturesUnordered<_> = urls
            .iter()
            .zip(&received)
            .map(|(url, received)| async move {
                let probe = self.probe(http, url, package.size, received).await;
                if let Err(fault) = &probe {
                    log::info!("update download from {} not usable: {fault:?}", host(url));
                    received.store(0, Ordering::Relaxed);
                }
                probe.is_ok()
            })
            .collect();
        let first = async {
            while let Some(complete) = probes.next().await {
                if complete {
                    break;
                }
            }
        };
        let _ = timeout(self.limits.probe, first).await;

        let mut order: Vec<_> = urls.iter().copied().zip(&received).collect();
        // Stable: without a difference, the published order counts.
        order.sort_by_key(|(_, received)| Reverse(received.load(Ordering::Relaxed)));
        order.into_iter().map(|(url, _)| url).collect()
    }

    /// Get the start of the file, keeping count in `received`.
    async fn probe(
        &self,
        http: &reqwest::Client,
        url: &str,
        size: u64,
        received: &AtomicU64,
    ) -> Result<(), Fault> {
        let wanted = self.limits.probe_bytes.min(size);
        let range = format!("bytes=0-{}", wanted - 1);
        let (mut response, _) = self.open(http, url, 0, Some(range), size).await?;
        let mut got = 0;
        while got < wanted {
            got += self.chunk(&mut response).await?.len() as u64;
            received.store(got.min(wanted), Ordering::Relaxed);
        }
        Ok(())
    }

    /// Add what is missing in `file` from `url`.
    async fn transfer(
        &self,
        http: &reqwest::Client,
        url: &str,
        size: u64,
        file: &mut Partial,
        progress: &mut Progress<impl FnMut(u8)>,
    ) -> Result<(), Fault> {
        let range = (file.len > 0).then(|| format!("bytes={}-", file.len));
        let (mut response, start) = self.open(http, url, file.len, range, size).await?;
        if start != file.len {
            file.restart().await?;
        }
        while file.len < size {
            let chunk = self.chunk(&mut response).await?;
            if chunk.len() as u64 > size - file.len {
                return Err(Fault::Corrupt("longer than published"));
            }
            file.add(&chunk).await?;
            progress.at(file.len);
        }
        Ok(())
    }

    /// Request a file of `size` bytes, or the `range` of it that starts at
    /// `from`. Also returns where the answer starts: at `from`, or at 0 when
    /// the server does not do ranges.
    async fn open(
        &self,
        http: &reqwest::Client,
        url: &str,
        from: u64,
        mut range: Option<String>,
        size: u64,
    ) -> Result<(Response, u64), Fault> {
        loop {
            let mut request = http.get(url);
            if let Some(range) = &range {
                request = request.header(header::RANGE, range);
            }
            let response = timeout(self.limits.stall, request.send())
                .await
                .map_err(|_| Fault::Source("no answer".to_owned()))?
                .map_err(|e| Fault::Source(describe(e)))?;
            match response.status() {
                StatusCode::OK => {
                    return match response.content_length() {
                        Some(length) if length != size => Err(Fault::WrongSize),
                        _ => Ok((response, 0)),
                    };
                }
                StatusCode::PARTIAL_CONTENT if range.is_some() => match content_range(&response) {
                    Some((_, Some(total))) if total != size => return Err(Fault::WrongSize),
                    Some((start, _)) if start == from => return Ok((response, from)),
                    _ => range = None,
                },
                // Whole files may still work.
                StatusCode::RANGE_NOT_SATISFIABLE if range.is_some() => range = None,
                status => return Err(Fault::Source(format!("status {status}"))),
            }
        }
    }

    async fn chunk(
        &self,
        response: &mut Response,
    ) -> Result<impl std::ops::Deref<Target = [u8]>, Fault> {
        match timeout(self.limits.stall, response.chunk()).await {
            Ok(Ok(Some(chunk))) => Ok(chunk),
            Ok(Ok(None)) => Err(Fault::Source("ended early".to_owned())),
            Ok(Err(e)) => Err(Fault::Source(describe(e))),
            Err(_) => Err(Fault::Source("no data".to_owned())),
        }
    }

    /// For requests to `urls`. Made for every use, so that it follows changes of
    /// the system's proxy settings, and not on this thread, because reading
    /// them and the system's certificates takes a while.
    async fn http(&self, urls: &[String]) -> Result<reqwest::Client, UpdateError> {
        if let Some(url) = urls.iter().find(|url| !is_secure_url(url)) {
            log::error!("not an address for updates: {url:?}");
            return Err(UpdateError::Other);
        }
        let mut builder = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .referer(false)
            .connect_timeout(self.limits.connect)
            .redirect(redirect::Policy::custom(|attempt| {
                // The first one is the original address.
                if attempt.previous().len() > MAX_REDIRECTS {
                    attempt.error("too many redirects")
                } else if !is_secure_url(attempt.url().as_str()) {
                    attempt.error("redirected to an address that is not https")
                } else {
                    attempt.follow()
                }
            }));
        if urls.iter().all(|url| keys::allows_plain_http(url)) {
            // Only this computer in a test build: nothing a proxy or
            // certificates are needed for.
            builder = builder.no_proxy().tls_built_in_root_certs(false);
        }
        match tokio::task::spawn_blocking(|| builder.build()).await {
            Ok(Ok(http)) => Ok(http),
            Ok(Err(e)) => {
                log::error!("cannot set up https: {}", describe(e));
                Err(UpdateError::Other)
            }
            Err(e) => {
                log::error!("cannot set up https: {e}");
                Err(UpdateError::Other)
            }
        }
    }
}

/// Why a source has no update information.
enum NoFeed {
    Unreachable(String),
    Bad(String),
}

async fn feed_text(http: &reqwest::Client, source: &str) -> Result<String, NoFeed> {
    let unreachable = |e| NoFeed::Unreachable(describe(e));
    let mut response = http.get(source).send().await.map_err(unreachable)?;
    if response.status() != StatusCode::OK {
        let status = response.status();
        return Err(NoFeed::Unreachable(format!("status {status}")));
    }
    let mut text = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
        if chunk.len() > MAX_FEED_BYTES - text.len() {
            return Err(NoFeed::Bad("too large".to_owned()));
        }
        text.extend_from_slice(&chunk);
    }
    String::from_utf8(text).map_err(|_| NoFeed::Bad("not text".to_owned()))
}

/// Why an address did not deliver.
#[derive(Debug)]
enum Fault {
    /// It does not work now. What was received is good and can be continued.
    Source(String),
    /// It has a file of another size. Nothing was taken from it.
    WrongSize,
    /// What was received is not the published file.
    Corrupt(&'static str),
    /// The problem is on this computer.
    Here(UpdateError),
}

impl From<UpdateError> for Fault {
    fn from(e: UpdateError) -> Self {
        Self::Here(e)
    }
}

/// The file being downloaded.
struct Partial {
    file: File,
    hash: Sha256,
    len: u64,
    /// How often everything received was thrown away.
    restarts: usize,
}

impl Partial {
    async fn create(path: &Path) -> Result<Self, UpdateError> {
        Ok(Self {
            file: File::create(path).await.map_err(file_error)?,
            hash: Sha256::new(),
            len: 0,
            restarts: 0,
        })
    }

    async fn add(&mut self, data: &[u8]) -> Result<(), UpdateError> {
        self.file.write_all(data).await.map_err(file_error)?;
        self.hash.update(data);
        self.len += data.len() as u64;
        Ok(())
    }

    async fn restart(&mut self) -> Result<(), UpdateError> {
        self.file.set_len(0).await.map_err(file_error)?;
        self.file.rewind().await.map_err(file_error)?;
        self.hash = Sha256::new();
        self.len = 0;
        self.restarts += 1;
        Ok(())
    }

    fn sha256(&self) -> [u8; 32] {
        self.hash.clone().finalize().into()
    }

    /// Errors of the last write only show up here.
    async fn finish(mut self) -> Result<(), UpdateError> {
        self.file.flush().await.map_err(file_error)
    }
}

struct Progress<F> {
    report: F,
    size: u64,
    /// What was reported last, and when.
    last: Option<(u8, Instant)>,
}

impl<F: FnMut(u8)> Progress<F> {
    fn new(size: u64, report: F) -> Self {
        Self {
            report,
            size,
            last: None,
        }
    }

    fn at(&mut self, len: u64) {
        let percent = (len * 100 / self.size) as u8;
        let news = self
            .last
            .is_none_or(|(last, when)| last != percent || when.elapsed() >= PROGRESS_INTERVAL);
        if news {
            self.last = Some((percent, Instant::now()));
            (self.report)(percent);
        }
    }
}

fn part_path(to: &Path) -> PathBuf {
    let mut name = OsString::from(to);
    name.push(".part");
    name.into()
}

fn file_error(e: io::Error) -> UpdateError {
    log::warn!("cannot save the update: {e}");
    match e.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => UpdateError::NoSpace,
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
            UpdateError::NotWritable
        }
        _ => UpdateError::Other,
    }
}

/// Start and total size in `Content-Range: bytes 5-9/10`; the total can be `*`.
fn content_range(response: &Response) -> Option<(u64, Option<u64>)> {
    let value = response.headers().get(header::CONTENT_RANGE)?;
    let (range, total) = value
        .to_str()
        .ok()?
        .strip_prefix("bytes ")?
        .split_once('/')?;
    let (start, _) = range.split_once('-')?;
    let total = match total {
        "*" => None,
        total => Some(total.parse().ok()?),
    };
    Some((start.parse().ok()?, total))
}

/// With the causes, which the error itself leaves out, and without the
/// address: after a redirect that can contain access tokens.
fn describe(e: reqwest::Error) -> String {
    let e = e.without_url();
    let mut text = e.to_string();
    let mut cause = e.source();
    while let Some(e) = cause {
        text += &format!(": {e}");
        cause = e.source();
    }
    text
}

fn host(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        sync::{
            Arc, Mutex,
            atomic::{AtomicU32, AtomicUsize},
        },
    };

    use tokio::{
        io::AsyncReadExt,
        net::{TcpListener, TcpStream},
        task::JoinHandle,
    };

    use super::{
        super::feed::testing::{payload, sealed, signing_key},
        *,
    };

    /// Longer than any test should take: a test that waits for one of these
    /// makes it shorter.
    const LONG: Duration = Duration::from_secs(60);
    const TEST_LIMITS: Limits = Limits {
        connect: LONG,
        feed: LONG,
        probe: LONG,
        probe_bytes: 10_000,
        stall: LONG,
        pause: Duration::from_millis(10),
        advance: 10_000,
        tries: 200,
    };

    fn client() -> Client {
        Client {
            limits: TEST_LIMITS,
        }
    }

    /// Fails when `future` waits for one of [`TEST_LIMITS`].
    async fn soon<T>(future: impl Future<Output = T>) -> T {
        timeout(LONG / 2, future).await.expect("waited too long")
    }

    struct Request {
        path: String,
        /// Everything before the body, in lower case.
        head: String,
        /// Start and end of the requested range.
        range: Option<(usize, Option<usize>)>,
    }

    impl Request {
        /// Asks for the start of the file only.
        fn is_probe(&self) -> bool {
            matches!(self.range, Some((_, Some(_))))
        }
    }

    struct Reply {
        delay: Duration,
        head: String,
        body: Vec<u8>,
        /// Between pieces of 1000 bytes.
        pace: Duration,
        /// Keep the connection open after the body.
        hang: bool,
    }

    impl Reply {
        fn new(status: &str, headers: &str, body: impl Into<Vec<u8>>) -> Self {
            Self {
                delay: Duration::ZERO,
                head: format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n"),
                body: body.into(),
                pace: Duration::ZERO,
                hang: false,
            }
        }

        fn whole(body: impl Into<Vec<u8>>) -> Self {
            let body = body.into();
            Self::new(
                "200 OK",
                &format!("Content-Length: {}\r\n", body.len()),
                body,
            )
        }

        /// Without saying how long it is.
        fn unannounced(body: impl Into<Vec<u8>>) -> Self {
            Self::new("200 OK", "", body)
        }

        fn missing() -> Self {
            Self::new("404 Not Found", "Content-Length: 0\r\n", "")
        }

        fn redirect(to: &str) -> Self {
            let headers = format!("Location: {to}\r\nContent-Length: 0\r\n");
            Self::new("302 Found", &headers, "")
        }

        /// What was asked for of `file`.
        fn file(request: &Request, file: &[u8]) -> Self {
            let Some((start, end)) = request.range else {
                return Self::whole(file);
            };
            let end = end.map_or(file.len(), |end| file.len().min(end + 1));
            let headers = format!(
                "Content-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\n",
                end - 1,
                file.len(),
                end - start
            );
            Self::new("206 Partial Content", &headers, &file[start..end])
        }

        /// Only the first `len` bytes of the body, then the connection closes.
        fn cut(mut self, len: usize) -> Self {
            self.body.truncate(len);
            self
        }

        fn hang(mut self) -> Self {
            self.hang = true;
            self
        }

        fn pace(mut self, pace: Duration) -> Self {
            self.pace = pace;
            self
        }

        fn delay(mut self, delay: Duration) -> Self {
            self.delay = delay;
            self
        }
    }

    /// An HTTP server on this computer.
    struct Server {
        address: String,
        requests: Arc<Mutex<Vec<Request>>>,
        /// Connections being answered.
        busy: Arc<AtomicUsize>,
        task: JoinHandle<()>,
    }

    impl Server {
        async fn new(answer: impl Fn(&Request) -> Reply + Send + Sync + 'static) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let busy = Arc::new(AtomicUsize::new(0));
            let answer = Arc::new(answer);
            let task = tokio::spawn({
                let (requests, busy) = (requests.clone(), busy.clone());
                async move {
                    while let Ok((stream, _)) = listener.accept().await {
                        let (requests, busy) = (requests.clone(), busy.clone());
                        let answer = answer.clone();
                        tokio::spawn(async move {
                            busy.fetch_add(1, Ordering::Relaxed);
                            // Fails when the client hangs up, as it should.
                            let _ = Self::serve(stream, &*answer, &requests).await;
                            busy.fetch_sub(1, Ordering::Relaxed);
                        });
                    }
                }
            });
            Self {
                address,
                requests,
                busy,
                task,
            }
        }

        async fn serve(
            mut stream: TcpStream,
            answer: impl Fn(&Request) -> Reply,
            requests: &Mutex<Vec<Request>>,
        ) -> io::Result<()> {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                head.push(stream.read_u8().await?);
            }
            let head = String::from_utf8(head).unwrap();
            let path = head.split(' ').nth(1).unwrap().to_owned();
            let head = head.to_lowercase();
            let range = head.split_once("\r\nrange: bytes=").map(|(_, rest)| {
                let (start, end) = rest.lines().next().unwrap().split_once('-').unwrap();
                (start.parse().unwrap(), end.parse().ok())
            });
            let request = Request { path, head, range };
            let reply = answer(&request);
            requests.lock().unwrap().push(request);

            sleep(reply.delay).await;
            stream.write_all(reply.head.as_bytes()).await?;
            for piece in reply.body.chunks(1000) {
                stream.write_all(piece).await?;
                if !reply.pace.is_zero() {
                    sleep(reply.pace).await;
                }
            }
            if reply.hang {
                stream.read_u8().await?;
            }
            stream.shutdown().await
        }

        fn url(&self, path: &str) -> String {
            format!("{}{path}", self.address)
        }

        /// The ranges requested so far, without the probes.
        fn ranges(&self) -> Vec<Option<usize>> {
            let requests = self.requests.lock().unwrap();
            requests
                .iter()
                .filter(|r| !r.is_probe())
                .map(|r| r.range.map(|(start, _)| start))
                .collect()
        }

        /// How many requests were made for `path`, without the probes.
        fn count(&self, path: &str) -> usize {
            let requests = self.requests.lock().unwrap();
            let asked = |r: &&Request| r.path == path && !r.is_probe();
            requests.iter().filter(asked).count()
        }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    /// A folder that is removed at the end, and a file name in it.
    struct Target(PathBuf);

    impl Target {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let name = format!(
                "roamkey-update-fetch-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            Self(std::env::temp_dir().join(name))
        }

        fn file(&self) -> PathBuf {
            self.0.join("download").join("RoamKey.dmg")
        }

        fn content(&self) -> Option<Vec<u8>> {
            std::fs::read(self.file()).ok()
        }

        #[track_caller]
        fn assert_empty(&self) {
            let mut left = std::fs::read_dir(self.0.join("download")).unwrap();
            assert!(left.next().is_none(), "something was left behind");
        }
    }

    impl Drop for Target {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn installer() -> Vec<u8> {
        (0..100_000u32).map(|i| (i * 7 + i / 251) as u8).collect()
    }

    fn package(content: &[u8], urls: &[String]) -> Package {
        Package {
            name: "RoamKey.dmg".to_owned(),
            size: content.len() as u64,
            sha256: Sha256::digest(content).into(),
            min_os: "15.0".to_owned(),
            urls: urls.to_vec(),
        }
    }

    /// Downloads the installer from `urls`; also returns the progress.
    async fn download(urls: &[String], to: &Target) -> (Result<(), UpdateError>, Vec<u8>) {
        let mut progress = Vec::new();
        let package = package(&installer(), urls);
        let result = client()
            .download(&package, &to.file(), |percent| progress.push(percent))
            .await;
        (result, progress)
    }

    fn feed_text(sequence: u64, versions: &[&str]) -> String {
        sealed(&payload(sequence, versions).to_string(), 1)
    }

    /// Asks all `servers`, having seen sequence 5.
    async fn get_feed(
        servers: &[&Server],
        want: Option<&str>,
    ) -> Result<(String, Feed), UpdateError> {
        let sources: Vec<_> = servers.iter().map(|s| s.url("/feed.json")).collect();
        let want = want.map(|v| v.parse().unwrap());
        let keys = [signing_key(1).1];
        client().feed(&sources, &keys, 5, want).await
    }

    async fn feed_server(text: String, delay_ms: u64) -> Server {
        let delay = Duration::from_millis(delay_ms);
        Server::new(move |_| Reply::whole(text.clone()).delay(delay)).await
    }

    async fn unreachable_server() -> Server {
        Server::new(|_| Reply::missing()).await
    }

    #[tokio::test]
    async fn the_first_genuine_information_counts() {
        let old = feed_text(4, &["0.30.0"]);
        let good = feed_text(6, &["0.20.0"]);
        let forged = sealed(&payload(9, &["0.40.0"]).to_string(), 2);
        let slow_good = feed_server(good.clone(), 100).await;
        for bad in [old, forged, "<html>".to_owned()] {
            let bad = feed_server(bad, 0).await;
            let (text, feed) = get_feed(&[&bad, &slow_good], None).await.unwrap();
            assert_eq!((text, feed.sequence), (good.clone(), 6));
        }
        let missing = unreachable_server().await;
        assert!(get_feed(&[&missing, &slow_good], None).await.is_ok());
    }

    #[tokio::test]
    async fn a_slow_source_does_not_hold_up_a_fast_one() {
        let fast = feed_server(feed_text(6, &["0.20.0"]), 0).await;
        let hanging = Server::new(|_| Reply::missing().delay(LONG)).await;
        let (_, feed) = soon(get_feed(&[&hanging, &fast], None)).await.unwrap();
        assert_eq!(feed.sequence, 6);

        let client = Client {
            limits: Limits {
                feed: Duration::from_millis(200),
                ..TEST_LIMITS
            },
        };
        let result = soon(client.feed(&[hanging.url("/")], &[], 0, None)).await;
        assert_eq!(result, Err(UpdateError::NoInfo), "times out");
    }

    #[tokio::test]
    async fn a_wanted_version_is_looked_for_everywhere() {
        let newer = feed_server(feed_text(7, &["0.21.0"]), 0).await;
        let older = feed_server(feed_text(6, &["0.20.0"]), 100).await;
        let missing = unreachable_server().await;
        for (servers, want, sequence) in [
            ([&newer, &older], None, 7),
            ([&newer, &older], Some("0.21.0"), 7),
            ([&newer, &older], Some("0.20.0"), 6),
            // Nobody has it: the newest answer shows that.
            ([&newer, &older], Some("0.19.5"), 7),
            ([&missing, &older], Some("0.19.5"), 6),
        ] {
            let (_, feed) = get_feed(&servers, want).await.unwrap();
            assert_eq!(feed.sequence, sequence, "{want:?}");
        }
    }

    #[tokio::test]
    async fn a_source_that_lags_behind_does_not_bring_a_withdrawn_version_back() {
        let mut current = payload(7, &["0.19.5"]);
        current["withdrawn"] = serde_json::json!(["0.20.0"]);
        let current = feed_server(sealed(&current.to_string(), 1), 0).await;
        let lagging = feed_server(feed_text(6, &["0.20.0"]), 100).await;
        let (_, feed) = get_feed(&[&current, &lagging], Some("0.20.0"))
            .await
            .unwrap();
        assert_eq!(feed.sequence, 7);
    }

    #[tokio::test]
    async fn bad_information_is_told_from_none() {
        let forged = feed_server(sealed(&payload(9, &["0.40.0"]).to_string(), 2), 0).await;
        let old = feed_server(feed_text(4, &["0.30.0"]), 0).await;
        let missing = unreachable_server().await;
        let get = |servers: [&Server; 2]| {
            let sources = servers.map(|s| s.url("/feed.json"));
            async move {
                let keys = [signing_key(1).1];
                client().feed(&sources, &keys, 5, None).await.unwrap_err()
            }
        };
        assert_eq!(get([&forged, &old]).await, UpdateError::BadInfo);
        assert_eq!(get([&forged, &missing]).await, UpdateError::NoInfo);
        assert_eq!(get([&missing, &missing]).await, UpdateError::NoInfo);
        let none = client().feed(&[], &[], 0, None).await;
        assert_eq!(none, Err(UpdateError::NoInfo));
    }

    #[tokio::test]
    async fn endless_information_is_cut_off() {
        let endless = Server::new(|_| Reply::unannounced(vec![b' '; 1 << 20]).hang()).await;
        let result = soon(get_feed(&[&endless], None)).await;
        assert_eq!(result, Err(UpdateError::BadInfo));
    }

    #[tokio::test]
    async fn requests_say_nothing_about_this_computer() {
        let text = feed_text(6, &["0.20.0"]);
        let server = Server::new(move |request| match request.path.as_str() {
            "/feed.json" => {
                let mut reply = Reply::redirect("/moved");
                reply.head = reply
                    .head
                    .replace("\r\n\r\n", "\r\nSet-Cookie: id=1\r\n\r\n");
                reply
            }
            _ => Reply::whole(text.clone()),
        })
        .await;
        get_feed(&[&server], None).await.unwrap();
        let requests = server.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        for request in &*requests {
            let mut headers: Vec<_> = request.head.trim_end().lines().skip(1).collect();
            headers.sort_unstable();
            let host = format!("host: {}", &server.address["http://".len()..]);
            assert_eq!(headers, ["accept: */*", &*host, "user-agent: roamkey"]);
        }
    }

    #[tokio::test]
    async fn redirects_are_limited_and_stay_on_https() {
        let text = feed_text(6, &["0.20.0"]);
        let server = Server::new(move |request| {
            let hops: usize = request
                .path
                .rsplit('/')
                .next()
                .unwrap()
                .parse()
                .unwrap_or(0);
            match (request.path.as_str(), hops) {
                ("/insecure", _) => Reply::redirect("http://roamkey.invalid/feed.json"),
                (_, 0) => Reply::whole(text.clone()),
                (_, hops) => Reply::redirect(&format!("/{}", hops - 1)),
            }
        })
        .await;
        let get = |path: &str| {
            let sources = [server.url(path)];
            async move {
                let keys = [signing_key(1).1];
                let result = client().feed(&sources, &keys, 0, None).await;
                result.map(|(_, feed)| feed.sequence)
            }
        };
        assert_eq!(get("/5").await, Ok(6));
        assert_eq!(get("/6").await, Err(UpdateError::NoInfo));
        assert_eq!(get("/insecure").await, Err(UpdateError::NoInfo));

        let plain = ["http://roamkey.invalid/feed.json".to_owned()];
        let result = client().feed(&plain, &[], 0, None).await;
        assert_eq!(result, Err(UpdateError::Other));
    }

    #[tokio::test]
    async fn an_installer_is_downloaded() {
        let server = Server::new(|request| Reply::file(request, &installer())).await;
        let target = Target::new();
        std::fs::create_dir_all(target.0.join("download")).unwrap();
        std::fs::write(target.file(), "from before").unwrap();
        let (result, progress) = download(&[server.url("/a")], &target).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
        assert_eq!(server.requests.lock().unwrap().len(), 1, "no probe");
        assert_eq!((progress.first(), progress.last()), (Some(&0), Some(&100)));
        assert!(progress.is_sorted(), "{progress:?}");
        assert!(!part_path(&target.file()).exists());
    }

    #[tokio::test]
    async fn a_broken_download_goes_on_where_it_stopped() {
        let server = Server::new(|request| {
            let reply = Reply::file(request, &installer());
            match request.range {
                None => reply.cut(30_000),
                Some(_) => reply,
            }
        })
        .await;
        let target = Target::new();
        let (result, progress) = download(&[server.url("/a")], &target).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
        assert_eq!(server.ranges(), [None, Some(30_000)]);
        assert!(progress.is_sorted(), "{progress:?}");
    }

    #[tokio::test]
    async fn a_stalled_address_is_replaced() {
        let stalling = Server::new(|request| {
            let reply = Reply::file(request, &installer());
            if request.is_probe() {
                reply
            } else {
                reply.cut(40_000).hang()
            }
        })
        .await;
        let other = Server::new(|request| {
            if request.is_probe() {
                Reply::missing()
            } else {
                Reply::file(request, &installer())
            }
        })
        .await;
        let client = Client {
            limits: Limits {
                stall: Duration::from_secs(1),
                ..TEST_LIMITS
            },
        };
        let target = Target::new();
        let package = package(&installer(), &[other.url("/b"), stalling.url("/a")]);
        let result = soon(client.download(&package, &target.file(), |_| ())).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
        assert_eq!(stalling.ranges(), [None]);
        assert_eq!(other.ranges(), [Some(40_000)]);
    }

    #[tokio::test]
    async fn servers_without_ranges_send_everything_again() {
        for wrong_range in [
            // Ignores the range.
            None,
            // Refuses it.
            Some(("416 Range Not Satisfiable", "")),
            // Sends another part than asked for, or does not say which.
            Some((
                "206 Partial Content",
                "Content-Range: bytes 5-99999/100000\r\n",
            )),
            Some(("206 Partial Content", "")),
        ] {
            let first = AtomicUsize::new(0);
            let server = Server::new(move |request| match (request.range, wrong_range) {
                (Some(_), Some((status, headers))) => Reply::new(status, headers, vec![0; 10]),
                _ if first.fetch_add(1, Ordering::Relaxed) == 0 => {
                    Reply::whole(installer()).cut(30_000)
                }
                _ => Reply::whole(installer()),
            })
            .await;
            let target = Target::new();
            let (result, _) = download(&[server.url("/a")], &target).await;
            assert_eq!(result, Ok(()), "{wrong_range:?}");
            assert_eq!(target.content(), Some(installer()));
        }
    }

    #[tokio::test]
    async fn a_replaced_file_is_refused() {
        let mut other = installer();
        other[50_000] ^= 1;
        let server = Server::new(move |request| match request.path.as_str() {
            "/bad" => Reply::file(request, &other),
            // Loses every speed test.
            _ if request.is_probe() => Reply::missing(),
            _ => Reply::file(request, &installer()),
        })
        .await;

        let target = Target::new();
        let (result, _) = download(&[server.url("/bad")], &target).await;
        assert_eq!(result, Err(UpdateError::Corrupt));
        assert_eq!(server.count("/bad"), 2, "one more try");
        target.assert_empty();

        // The other address has the right one.
        let (result, _) = download(&[server.url("/bad"), server.url("/good")], &target).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
        assert_eq!(server.count("/bad"), 3);
    }

    #[tokio::test]
    async fn a_file_of_another_size_is_refused() {
        let longer = [installer(), vec![0; 5000]].concat();
        let server = Server::new(move |request| match request.path.as_str() {
            "/announced" => Reply::file(request, &longer),
            _ => Reply::unannounced(vec![0; longer.len()]).hang(),
        })
        .await;
        for path in ["/announced", "/unannounced"] {
            let target = Target::new();
            let (result, progress) = download(&[server.url(path)], &target).await;
            assert_eq!(result, Err(UpdateError::Corrupt), "{path}");
            assert!(progress.iter().all(|&percent| percent <= 100));
            target.assert_empty();
        }
    }

    #[tokio::test]
    async fn the_fastest_address_is_used() {
        let server = Server::new(|request| {
            let reply = Reply::file(request, &installer());
            match request.path.as_str() {
                "/slow" => reply.cut(5000).hang(),
                "/missing" => Reply::missing(),
                _ => reply,
            }
        })
        .await;
        let target = Target::new();
        let urls = ["/missing", "/slow", "/fast"].map(|path| server.url(path));
        // Does not wait for the slow one either.
        let (result, _) = soon(download(&urls, &target)).await;
        assert_eq!(result, Ok(()));
        assert_eq!(server.count("/fast"), 1);
        assert_eq!(server.count("/slow") + server.count("/missing"), 0);
    }

    /// GitHub and Gitee as in a release: whichever is blocked, the other one is
    /// enough to find the version and to download it.
    #[tokio::test]
    async fn one_reachable_site_is_enough() {
        let text = feed_text(6, &["0.20.0"]);
        for blocked in [None, Some(0), Some(1)] {
            let mut sites = Vec::new();
            for site in 0..2 {
                let text = text.clone();
                sites.push(
                    Server::new(move |request| {
                        if blocked == Some(site) {
                            Reply::missing().delay(LONG)
                        } else if request.path == "/feed.json" {
                            Reply::whole(text.clone())
                        } else {
                            Reply::file(request, &installer())
                        }
                    })
                    .await,
                );
            }
            let (_, feed) = soon(get_feed(&[&sites[0], &sites[1]], Some("0.20.0")))
                .await
                .unwrap();
            assert_eq!(feed.sequence, 6, "{blocked:?} is blocked");

            let target = Target::new();
            let urls = [sites[0].url("/file"), sites[1].url("/file")];
            let (result, _) = soon(download(&urls, &target)).await;
            assert_eq!(result, Ok(()), "{blocked:?} is blocked");
            assert_eq!(target.content(), Some(installer()));
        }
    }

    /// What is published at this moment, from each site as if the other one
    /// were blocked.
    #[tokio::test]
    #[ignore = "uses the internet and downloads two installers"]
    async fn the_real_sites_each_serve_an_update() {
        let client = Client::new().unwrap();
        for site in ["github.com", "gitee.com"] {
            let sources: Vec<_> = keys::sources()
                .into_iter()
                .filter(|source| host(source) == site)
                .collect();
            assert_eq!(sources.len(), 1, "{site}");
            let start = Instant::now();
            let (_, feed) = client
                .feed(&sources, &keys::trusted(), 0, None)
                .await
                .unwrap_or_else(|e| panic!("{site}: {e:?}"));
            let release = &feed.releases[0];
            println!(
                "{site}: number {} offers {} after {:?}",
                feed.sequence,
                release.version,
                start.elapsed()
            );

            let mut package = release.packages["macos-arm64"].clone();
            package.urls.retain(|url| host(url) == site);
            assert_eq!(package.urls.len(), 1, "{site}");
            let (start, target) = (Instant::now(), Target::new());
            let result = client.download(&package, &target.file(), |_| ()).await;
            assert_eq!(result, Ok(()), "{site}");
            println!("{site}: installer after {:?}", start.elapsed());
        }
    }

    #[tokio::test]
    async fn slow_addresses_are_ordered_by_what_they_sent() {
        let server = Server::new(|request| {
            let sent = match request.path.as_str() {
                "/dead" => return Reply::missing(),
                "/slower" => 3000,
                _ => 6000,
            };
            Reply::file(request, &installer()).cut(sent).hang()
        })
        .await;
        let urls = ["/dead", "/slower", "/slow"].map(|path| server.url(path));
        let package = package(&installer(), &urls);
        let client = Client {
            limits: Limits {
                probe: Duration::from_secs(1),
                ..TEST_LIMITS
            },
        };
        let http = client.http(&urls).await.unwrap();
        let order = soon(client.by_speed(&http, &package)).await;
        assert_eq!(order, [&urls[2], &urls[1], &urls[0]]);
    }

    #[tokio::test]
    async fn every_address_is_tried_twice() {
        let server = Server::new(|_| Reply::missing()).await;
        let target = Target::new();
        for urls in [
            vec![server.url("/only")],
            vec![server.url("/a"), server.url("/b")],
        ] {
            let (result, _) = download(&urls, &target).await;
            assert_eq!(result, Err(UpdateError::Download));
            target.assert_empty();
        }
        for path in ["/only", "/a", "/b"] {
            assert_eq!(server.count(path), 2, "{path}");
        }
    }

    #[tokio::test]
    async fn a_download_that_gets_further_is_not_given_up() {
        // Six interruptions, then the rest.
        let server = Server::new(|request| Reply::file(request, &installer()).cut(15_000)).await;
        let target = Target::new();
        let (result, progress) = download(&[server.url("/a")], &target).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
        let resumed = (1..=6).map(|i| Some(i * 15_000));
        let ranges: Vec<_> = std::iter::once(None).chain(resumed).collect();
        assert_eq!(server.ranges(), ranges);
        assert!(progress.is_sorted(), "{progress:?}");
    }

    #[tokio::test]
    async fn small_steps_count_together() {
        let server = Server::new(|request| Reply::file(request, &installer()).cut(6000)).await;
        let target = Target::new();
        let (result, _) = download(&[server.url("/a")], &target).await;
        assert_eq!(result, Ok(()));
        assert_eq!(target.content(), Some(installer()));
    }

    #[tokio::test]
    async fn starting_over_again_and_again_is_not_getting_further() {
        // Even though it gets a little further each time.
        let requests = AtomicUsize::new(0);
        let server = Server::new(move |_| {
            let request = requests.fetch_add(1, Ordering::Relaxed);
            Reply::whole(installer()).cut(20_000 + request * 15_000)
        })
        .await;
        let target = Target::new();
        let (result, _) = download(&[server.url("/a")], &target).await;
        assert_eq!(result, Err(UpdateError::Download));
        assert_eq!(server.count("/a"), 3, "the first one was new");
        target.assert_empty();
    }

    #[tokio::test]
    async fn addresses_undoing_each_others_work_are_given_up() {
        let server = Server::new(|request| match request.path.as_str() {
            "/ranges" => Reply::file(request, &installer()).cut(40_000),
            _ => Reply::whole(installer()).cut(20_000),
        })
        .await;
        let target = Target::new();
        let urls = ["/ranges", "/whole"].map(|path| server.url(path));
        let (result, _) = soon(download(&urls, &target)).await;
        assert_eq!(result, Err(UpdateError::Download));
        assert!(server.ranges().len() < 12, "{:?}", server.ranges());
        target.assert_empty();
    }

    #[tokio::test]
    async fn the_number_of_tries_is_limited() {
        let server = Server::new(|request| Reply::file(request, &installer()).cut(15_000)).await;
        let client = Client {
            limits: Limits {
                tries: 5,
                ..TEST_LIMITS
            },
        };
        let target = Target::new();
        let package = package(&installer(), &[server.url("/a")]);
        let result = client.download(&package, &target.file(), |_| ()).await;
        assert_eq!(result, Err(UpdateError::Download));
        assert_eq!(server.count("/a"), 5);
        target.assert_empty();
    }

    #[tokio::test]
    async fn dropping_the_future_stops_the_download() {
        let server = Server::new(|request| {
            Reply::file(request, &installer()).pace(Duration::from_millis(200))
        })
        .await;
        let target = Target::new();
        let package = package(&installer(), &[server.url("/a")]);
        let (client, file) = (client(), target.file());
        let half = tokio::sync::Notify::new();
        tokio::select! {
            result = client.download(&package, &file, |percent| {
                if percent >= 2 {
                    half.notify_one();
                }
            }) => panic!("finished: {result:?}"),
            () = half.notified() => (),
        }
        assert_eq!(server.busy.load(Ordering::Relaxed), 1);
        // Sending all of it would take 20 seconds.
        let hung_up = async {
            while server.busy.load(Ordering::Relaxed) > 0 {
                sleep(Duration::from_millis(10)).await;
            }
        };
        timeout(Duration::from_secs(10), hung_up).await.unwrap();
        assert_eq!(target.content(), None);
    }

    #[test]
    fn problems_with_the_file_are_told_apart() {
        let error = |kind: io::ErrorKind| file_error(kind.into());
        assert_eq!(error(io::ErrorKind::StorageFull), UpdateError::NoSpace);
        assert_eq!(error(io::ErrorKind::QuotaExceeded), UpdateError::NoSpace);
        assert_eq!(
            error(io::ErrorKind::PermissionDenied),
            UpdateError::NotWritable
        );
        #[cfg(unix)]
        assert_eq!(
            file_error(io::Error::from_raw_os_error(libc::ENOSPC)),
            UpdateError::NoSpace
        );
    }

    #[tokio::test]
    async fn a_folder_that_cannot_be_made_ends_the_download() {
        let target = Target::new();
        std::fs::write(&target.0, "a file").unwrap();
        let (result, _) = download(&["http://127.0.0.1:9/a".to_owned()], &target).await;
        std::fs::remove_file(&target.0).unwrap();
        assert!(result.is_err());
    }

    #[test]
    fn both_can_run_on_any_thread() {
        fn is_send(_: impl Future + Send) {}
        let client = client();
        let package = package(b"x", &[]);
        is_send(client.feed(&[], &[], 0, None));
        is_send(client.download(&package, Path::new("x"), |_| ()));
    }
}

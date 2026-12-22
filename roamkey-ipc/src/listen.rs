use futures::{
    Stream, StreamExt,
    future::join_all,
    stream::{SelectAll, TakeUntil},
};
#[cfg(unix)]
use std::path::PathBuf;
use std::{
    future::Future,
    io::ErrorKind,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    time::Duration,
};

use tokio::io::{AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader, ReadHalf};
use tokio::sync::{
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    oneshot,
};
use tokio::task::JoinHandle;
use tokio_stream::wrappers::LinesStream;

#[cfg(unix)]
use tokio::net::{UnixListener as FrontendSocket, UnixStream as FrontendStream};

#[cfg(windows)]
use tokio::net::{TcpListener as FrontendSocket, TcpStream as FrontendStream};

use crate::{FrontendEvent, FrontendRequest, IpcError, IpcListenerCreationError};

/// Bytes waiting for one frontend before it counts as stuck and is
/// disconnected. A full Sync with pictures of 20 computers is about 2 MB.
const MAX_BACKLOG: usize = 16 << 20;

/// Requests of one frontend, until it hangs up or is cut off.
type Requests = TakeUntil<LinesStream<BufReader<ReadHalf<FrontendStream>>>, CutOff>;
type CutOff = Pin<Box<dyn Future<Output = ()> + Send>>;

pub struct AsyncFrontendListener {
    listener: FrontendSocket,
    #[cfg(unix)]
    socket_path: PathBuf,
    line_streams: SelectAll<Requests>,
    writers: Vec<FrontendWriter>,
}

/// The sending side of one frontend. Events are queued here and written by
/// a task of their own, so a frontend that does not read holds up neither
/// the service nor the other frontends.
struct FrontendWriter {
    queue: UnboundedSender<Arc<str>>,
    /// Bytes queued and not yet written.
    backlog: Arc<AtomicUsize>,
    task: JoinHandle<()>,
    cut_off: oneshot::Sender<()>,
}

impl FrontendWriter {
    /// Must be called within a tokio runtime. The future resolves when the
    /// frontend was cut off, and only then: one that hung up may have left
    /// requests that still have to be read.
    fn spawn<W: AsyncWrite + Send + Unpin + 'static>(tx: W) -> (Self, CutOff) {
        let (queue, events) = unbounded_channel();
        let (cut_off, cut) = oneshot::channel();
        let backlog = Arc::new(AtomicUsize::new(0));
        let task = tokio::spawn(write_events(tx, events, backlog.clone()));
        let cut = async move {
            if cut.await.is_err() {
                std::future::pending::<()>().await;
            }
        };
        let writer = Self {
            queue,
            backlog,
            task,
            cut_off,
        };
        (writer, Box::pin(cut))
    }

    /// Queue `line`. `false` if nothing more can be sent to this frontend.
    fn send(&self, line: Arc<str>) -> bool {
        let len = line.len();
        if self.backlog.load(Ordering::Relaxed) + len > MAX_BACKLOG {
            return false;
        }
        self.backlog.fetch_add(len, Ordering::Relaxed);
        self.queue.send(line).is_ok()
    }

    /// Close a frontend that does not read, in both directions: it sees
    /// the connection end and can connect again.
    fn cut_off(self) {
        self.task.abort();
        let _ = self.cut_off.send(());
    }
}

/// Write queued events in order until the queue is closed or the frontend
/// is gone.
async fn write_events<W: AsyncWrite + Unpin>(
    mut tx: W,
    mut events: UnboundedReceiver<Arc<str>>,
    backlog: Arc<AtomicUsize>,
) {
    while let Some(line) = events.recv().await {
        // An event can be much larger than the socket buffer.
        if tx.write_all(line.as_bytes()).await.is_err() {
            return;
        }
        backlog.fetch_sub(line.len(), Ordering::Relaxed);
    }
}

impl AsyncFrontendListener {
    pub async fn new() -> Result<Self, IpcListenerCreationError> {
        #[cfg(unix)]
        let (socket_path, listener) = {
            let socket_path = crate::default_socket_path()?;

            log::debug!("remove socket: {socket_path:?}");
            if socket_path.exists() {
                // try to connect to see if some other instance
                // of roamkey is already running
                match FrontendStream::connect(&socket_path).await {
                    // connected -> roamkey is already running
                    Ok(_) => return Err(IpcListenerCreationError::AlreadyRunning),
                    // roamkey is not running but a socket was left behind
                    Err(e) => {
                        log::debug!("{socket_path:?}: {e} - removing left behind socket");
                        let _ = std::fs::remove_file(&socket_path);
                    }
                }
            }
            let listener = match FrontendSocket::bind(&socket_path) {
                Ok(ls) => ls,
                // some other roamkey instance has bound the socket in the meantime
                Err(e) if e.kind() == ErrorKind::AddrInUse => {
                    return Err(IpcListenerCreationError::AlreadyRunning);
                }
                Err(e) => return Err(IpcListenerCreationError::Bind(e)),
            };
            (socket_path, listener)
        };

        #[cfg(windows)]
        let listener = match FrontendSocket::bind("127.0.0.1:5252").await {
            Ok(ls) => ls,
            // some other roamkey instance has bound the socket in the meantime
            Err(e) if e.kind() == ErrorKind::AddrInUse => {
                return Err(IpcListenerCreationError::AlreadyRunning);
            }
            Err(e) => return Err(IpcListenerCreationError::Bind(e)),
        };

        let adapter = Self {
            listener,
            #[cfg(unix)]
            socket_path,
            line_streams: SelectAll::new(),
            writers: vec![],
        };

        Ok(adapter)
    }

    /// Number of frontends connected right now. A closed connection stops
    /// counting once this stream was polled after it closed.
    pub fn connections(&self) -> usize {
        self.line_streams.len()
    }

    /// Send `notify` to every connected frontend. Only queues it; each
    /// frontend gets its events in the order they were broadcast.
    pub fn broadcast(&mut self, notify: FrontendEvent) {
        if self.writers.is_empty() {
            return;
        }
        // encode event
        let mut json = serde_json::to_string(&notify).unwrap();
        json.push('\n');
        let line: Arc<str> = json.into();

        for writer in std::mem::take(&mut self.writers) {
            if writer.send(line.clone()) {
                self.writers.push(writer);
            } else if writer.task.is_finished() {
                log::debug!("a frontend is gone");
            } else {
                log::warn!("disconnecting a frontend that does not read its events");
                writer.cut_off();
            }
        }
    }

    /// Before the service exits: wait until everything broadcast so far was
    /// written, at most `limit` (a frontend may not be reading). Nothing
    /// can be broadcast to these frontends afterwards.
    pub async fn flush(&mut self, limit: Duration) {
        let tasks = std::mem::take(&mut self.writers)
            .into_iter()
            .map(|writer| writer.task);
        if tokio::time::timeout(limit, join_all(tasks)).await.is_err() {
            log::debug!("not every frontend took its last events");
        }
    }
}

#[cfg(unix)]
impl Drop for AsyncFrontendListener {
    fn drop(&mut self) {
        log::debug!("remove socket: {:?}", self.socket_path);
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

impl Stream for AsyncFrontendListener {
    type Item = Result<FrontendRequest, IpcError>;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Poll::Ready(Some(Ok(l))) = self.line_streams.poll_next_unpin(cx) {
            let request = serde_json::from_str(l.as_str()).map_err(|e| e.into());
            return Poll::Ready(Some(request));
        }
        let mut sync = false;
        while let Poll::Ready(Ok((stream, _))) = self.listener.poll_accept(cx) {
            let (rx, tx) = tokio::io::split(stream);
            let (writer, cut_off) = FrontendWriter::spawn(tx);
            let buf_reader = BufReader::new(rx);
            let lines = buf_reader.lines();
            let lines = LinesStream::new(lines).take_until(cut_off);
            self.line_streams.push(lines);
            self.writers.push(writer);
            sync = true;
        }
        if sync {
            Poll::Ready(Some(Ok(FrontendRequest::Sync)))
        } else {
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::Lines;

    /// A listener on an endpoint of its own, and how to connect to it.
    struct Fixture {
        listener: AsyncFrontendListener,
        #[cfg(unix)]
        dir: PathBuf,
        #[cfg(windows)]
        addr: std::net::SocketAddr,
    }

    impl Fixture {
        async fn new(name: &str) -> Self {
            #[cfg(unix)]
            {
                // Short: socket paths are limited to about 100 bytes.
                let dir = std::env::temp_dir().join(format!("rk-{name}-{}", std::process::id()));
                std::fs::create_dir_all(&dir).unwrap();
                let socket_path = dir.join("s");
                let _ = std::fs::remove_file(&socket_path);
                Self {
                    listener: AsyncFrontendListener {
                        listener: FrontendSocket::bind(&socket_path).unwrap(),
                        socket_path,
                        line_streams: SelectAll::new(),
                        writers: vec![],
                    },
                    dir,
                }
            }
            #[cfg(windows)]
            {
                let _ = name;
                let listener = FrontendSocket::bind("127.0.0.1:0").await.unwrap();
                Self {
                    addr: listener.local_addr().unwrap(),
                    listener: AsyncFrontendListener {
                        listener,
                        line_streams: SelectAll::new(),
                        writers: vec![],
                    },
                }
            }
        }

        /// Connect a frontend and take the Sync this causes.
        async fn connect(&mut self) -> FrontendStream {
            #[cfg(unix)]
            let stream = FrontendStream::connect(self.dir.join("s")).await.unwrap();
            #[cfg(windows)]
            let stream = FrontendStream::connect(self.addr).await.unwrap();
            assert!(matches!(
                self.listener.next().await,
                Some(Ok(FrontendRequest::Sync))
            ));
            stream
        }
    }

    #[cfg(unix)]
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn big(len: usize) -> FrontendEvent {
        FrontendEvent::DesktopNotice("x".repeat(len))
    }

    async fn next<R: tokio::io::AsyncRead + Unpin>(
        lines: &mut Lines<BufReader<R>>,
    ) -> FrontendEvent {
        let line = tokio::time::timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("an event in time")
            .unwrap()
            .expect("still connected");
        serde_json::from_str(&line).expect("a whole event")
    }

    fn port_of(event: FrontendEvent) -> u16 {
        match event {
            FrontendEvent::PortChanged(port, None) => port,
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[tokio::test]
    async fn events_larger_than_the_socket_buffer_arrive_whole_and_in_order() {
        let mut f = Fixture::new("big").await;
        let mut lines = BufReader::new(f.connect().await).lines();
        for round in 0..3 {
            f.listener.broadcast(big(200_000));
            f.listener
                .broadcast(FrontendEvent::PortChanged(round, None));
        }
        for round in 0..3 {
            match next(&mut lines).await {
                FrontendEvent::DesktopNotice(text) => assert_eq!(text.len(), 200_000),
                other => panic!("unexpected event {other:?}"),
            }
            assert_eq!(port_of(next(&mut lines).await), round);
        }
    }

    #[tokio::test]
    async fn a_frontend_that_does_not_read_is_cut_off_without_holding_up_others() {
        const EVENT: usize = 1 << 20;
        let mut f = Fixture::new("stuck").await;
        let mut stuck = f.connect().await;
        let mut lines = BufReader::new(f.connect().await).lines();
        assert_eq!(f.listener.connections(), 2);

        // More than the limit, whatever the socket takes in between.
        let rounds = (MAX_BACKLOG / EVENT) as u16 + 8;
        for round in 0..rounds {
            // Not async: it cannot wait for anyone.
            f.listener.broadcast(big(EVENT));
            f.listener
                .broadcast(FrontendEvent::PortChanged(round, None));
            assert!(matches!(
                next(&mut lines).await,
                FrontendEvent::DesktopNotice(_)
            ));
            assert_eq!(port_of(next(&mut lines).await), round);
        }
        assert_eq!(f.listener.writers.len(), 1);

        // Its requests are no longer read either ...
        let idle = tokio::time::timeout(Duration::from_millis(200), f.listener.next()).await;
        assert!(idle.is_err());
        assert_eq!(f.listener.connections(), 1);
        // ... and it finds the connection closed, not half open.
        let mut rest = Vec::new();
        let end = tokio::time::timeout(
            Duration::from_secs(10),
            tokio::io::AsyncReadExt::read_to_end(&mut stuck, &mut rest),
        );
        let _ = end.await.expect("the connection ends");
        assert!(rest.len() < MAX_BACKLOG);
        let mut refused = false;
        for _ in 0..50 {
            if stuck.write_all(b"x").await.is_err() {
                refused = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(refused, "writing to the closed connection fails");
    }

    /// `roamkey cli activate` sends one request and exits without reading.
    ///
    /// Known not to hold on Windows: the frontend connection is TCP there,
    /// and once the peer has closed, writing to it makes Windows throw away
    /// what the peer sent and we have not read yet. A request can be lost.
    #[tokio::test]
    #[cfg_attr(windows, ignore = "known issue: the request can be lost on Windows")]
    async fn a_request_left_by_a_frontend_that_hung_up_is_still_read() {
        let mut f = Fixture::new("bye").await;
        let mut stream = f.connect().await;
        let request = serde_json::to_string(&FrontendRequest::EnableCapture).unwrap();
        stream
            .write_all(format!("{request}\n").as_bytes())
            .await
            .unwrap();
        drop(stream);
        for _ in 0..3 {
            f.listener.broadcast(big(100_000));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(f.listener.writers.is_empty());
        assert!(matches!(
            f.listener.next().await,
            Some(Ok(FrontendRequest::EnableCapture))
        ));
    }

    #[tokio::test]
    async fn flush_delivers_what_was_queued_and_does_not_wait_forever() {
        let mut f = Fixture::new("flush").await;
        let mut lines = BufReader::new(f.connect().await).lines();
        let _stuck = f.connect().await;
        f.listener.broadcast(big(300_000));
        f.listener.broadcast(FrontendEvent::PortChanged(7, None));
        let reader = async {
            next(&mut lines).await;
            port_of(next(&mut lines).await)
        };
        let started = std::time::Instant::now();
        let ((), port) = tokio::join!(f.listener.flush(Duration::from_millis(300)), reader);
        assert_eq!(port, 7);
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}

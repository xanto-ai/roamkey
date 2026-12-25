//! 文件拖拽只定向发送给松开鼠标时的对端，既不广播，也不占用普通剪贴板。
//!
//! This file is the part shared by macOS and Windows. Finding the drop
//! target, putting files into a folder and handing them to an app live in
//! the platform module.
use super::archive::OnceAt;
use super::failure::{self, Reason};
use super::*;
use input_event::DragPreview;
use roamkey_proto::{CAP_DRAG_PREVIEW_V1, CAP_FILE_DRAG_V1, ProtoEvent};
use std::path::Path;
use std::time::SystemTime;

#[cfg(any(windows, test))]
#[cfg_attr(not(windows), allow(dead_code))]
mod long_path;
#[cfg(target_os = "macos")]
mod macos;
mod pending;
#[cfg(any(windows, test))]
mod session;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_os = "macos")]
pub(super) use macos::{
    finder_paste_command, folder_from, move_to_drops, remove_received, window_command,
};
#[cfg(windows)]
use windows as platform;

/// Staging directories are named `.roamkey-` plus six random alphanumerics.
pub(super) const STAGING_PREFIX: &str = ".roamkey-";
/// How long received files stay that did not go into a folder.
const KEPT_FOR: Duration = Duration::from_secs(86400);
const STAGING_RANDOM: usize = 6;

#[derive(Debug)]
pub(crate) enum Source {
    Local(Vec<PathBuf>),
    Relay { offer_id: u64, upstream: Upstream },
}

impl Source {
    /// What a notice calls it, if known.
    pub(crate) fn subject(&self) -> Option<Subject> {
        match self {
            Self::Local(paths) => Some(subject_of(paths)),
            Self::Relay { .. } => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Offers(VecDeque<(u64, Instant, String, Source)>);
impl Offers {
    pub(super) fn insert(&mut self, recipient: String, source: Source) -> u64 {
        let id = loop {
            let n = tls::random_u64();
            if n != 0 && !self.0.iter().any(|o| o.0 == n) {
                break n;
            }
        };
        if self.0.len() >= MAX_OFFERS {
            self.0.pop_front();
        }
        self.0.push_back((id, Instant::now(), recipient, source));
        id
    }
    pub(super) fn take(&mut self, id: u64, recipient: &str) -> Option<Source> {
        self.0.retain(|o| o.1.elapsed() < Duration::from_secs(150));
        let idx = self.0.iter().position(|o| o.0 == id && o.2 == recipient)?;
        self.0.remove(idx).map(|o| o.3)
    }
}

impl FileTransfer {
    pub(crate) fn register_drag(&self, recipient: String, source: Source) -> u64 {
        self.ctx.drags.lock().unwrap().insert(recipient, source)
    }

    pub(crate) fn push_drag(&self, addr: SocketAddr, fp: &str, id: u64, token: u64) -> bool {
        let Some(source) = self.ctx.drags.lock().unwrap().take(id, fp) else {
            return false;
        };
        let ctx = self.ctx.clone();
        let fp = fp.to_owned();
        self.rt().spawn(async move {
            let result = push_drag_stream(&ctx, addr, fp, token, source).await;
            if let Err(e) = result {
                log::warn!("failed to send dropped files: {e}");
            }
        });
        true
    }

    /// Fetch dropped files and put them where the button was released:
    /// `local_point` if the release happened here, else the cursor.
    /// `peer_name` is only shown to the user.
    pub(crate) fn receive_drop(
        &self,
        id: u64,
        upstream: Upstream,
        expected: Option<String>,
        local_point: Option<(f64, f64)>,
        peer_name: String,
    ) {
        let ctx = self.ctx.clone();
        let notices = self.drop_notices(peer_name, None);
        // L09 comes first: a test instance must not look at the real desktop.
        let place = match test_drop_dir() {
            Some(dir) => Place::Test(dir),
            None => match platform::drop_point(local_point) {
                Some(point) => Place::Point(point),
                None => {
                    let e = io::Error::other("cannot read the cursor position");
                    return conclude(Err(e), &notices);
                }
            },
        };
        self.rt().spawn(async move {
            let result = receive(&ctx, id, &upstream, expected, place, &notices).await;
            conclude(result, &notices);
        });
    }

    /// The user dropped files of the computer called `peer_name` here, but
    /// they can't be fetched: it is no longer `connected`, or receiving files
    /// from it is turned off.
    pub(crate) fn drop_refused(&self, connected: bool, peer_name: String) {
        let e = if connected {
            io::Error::other("receiving files from this computer is turned off")
        } else {
            io::Error::new(io::ErrorKind::NotConnected, "the computer disconnected")
        };
        conclude(Err(e), &self.drop_notices(peer_name, None));
    }

    /// The user dropped files on the computer called `peer_name`, which did
    /// not get to know. `subject` as from [`Source::subject`].
    pub(crate) fn drop_not_sent(&self, subject: Option<Subject>, peer_name: String) {
        let e = failure::error(Reason::NotSent);
        conclude(Err(e), &self.drop_notices(peer_name, subject));
    }

    /// Notices about one drop, named after its preview if need be.
    fn drop_notices(&self, peer_name: String, subject: Option<Subject>) -> Notices {
        let notices = self.ctx.notices(peer_name);
        #[cfg(target_os = "macos")]
        let notices = notices.shown_in(&self.ctx.transfers, Instant::now());
        let shown = SHOWN.take();
        if let Some(subject) = subject.or(shown) {
            notices.set_subject(subject);
        }
        notices
    }
}

pub(super) async fn push_drag_stream(
    ctx: &Arc<Ctx>,
    addr: SocketAddr,
    fp: String,
    token: u64,
    source: Source,
) -> io::Result<()> {
    let mut stream = dial(ctx, addr, fp).await?;
    write_request(&mut stream, REQ_PUSH, token).await?;
    check_status(&mut stream).await?;
    serve(ctx, source, &mut stream).await
}

pub(super) async fn serve<W: AsyncWrite + Unpin>(
    ctx: &Arc<Ctx>,
    source: Source,
    out: &mut W,
) -> io::Result<()> {
    match source {
        Source::Local(paths) => {
            // Links have to be sent for the receiver to refuse them.
            send_local(ctx, &paths, out, &mut (), archive::LinkMode::Mark).await?;
        }
        Source::Relay { offer_id, upstream } => {
            let mut stream = open_stream(ctx, &upstream, offer_id, REQ_DRAG_FETCH_V1, None).await?;
            tokio::io::copy(&mut stream, out).await?;
        }
    }
    out.shutdown().await
}

pub(crate) fn hover_event(serial: u32, caps: u32, preview: DragPreview) -> Option<ProtoEvent> {
    if caps & CAP_FILE_DRAG_V1 == 0 {
        None
    } else if caps & CAP_DRAG_PREVIEW_V1 != 0 {
        Some(ProtoEvent::FilePreview {
            serial,
            return_offer: None,
            preview,
        })
    } else {
        Some(ProtoEvent::FileHover { serial })
    }
}

/// L09: drop everything into this folder instead of looking at the desktop.
fn test_drop_dir() -> Option<PathBuf> {
    let dir = std::env::var_os("ROAMKEY_TEST_DROP_DIR").filter(|dir| !dir.is_empty())?;
    let dir = PathBuf::from(dir);
    // Path lengths are checked against the full path.
    Some(std::path::absolute(&dir).unwrap_or(dir))
}

/// Test instances (L09, dummy capture) must not draw on the real desktop.
pub(super) fn isolated() -> bool {
    test_drop_dir().is_some() || input_capture::dummy_backend_active()
}

/// What the preview showed last. A drop says nothing about its contents, but
/// it ends the drag whose preview was just being refreshed.
static SHOWN: Shown = Shown(Mutex::new(None));

struct Shown(Mutex<Option<(Subject, Instant)>>);

impl Shown {
    const VALID: Duration = Duration::from_secs(3);

    fn set(&self, image: &DragPreview) {
        let subject = match image.count {
            _ if image.is_unnamed() => None,
            1 => Some(named(&image.name)),
            count => Some(Subject::Count(count)),
        };
        *self.0.lock().unwrap() = subject.map(|subject| (subject, Instant::now()));
    }

    fn take(&self) -> Option<Subject> {
        let (subject, at) = self.0.lock().unwrap().take()?;
        (at.elapsed() < Self::VALID).then_some(subject)
    }
}

/// The icon and name that follow the cursor, drawn by a child process.
#[derive(Default)]
pub(crate) struct Preview {
    /// What is being shown, if anything.
    image: Option<DragPreview>,
    /// `None` in test instances, which only log.
    child: Option<tokio::process::Child>,
    refreshed: Option<Instant>,
    out: Output,
}

impl Preview {
    pub(crate) fn show(&mut self, image: &DragPreview) {
        SHOWN.set(image);
        self.show_with(image, isolated());
    }
    fn show_with(&mut self, image: &DragPreview, isolated: bool) {
        if self.image.as_ref() != Some(image) {
            self.hide();
        }
        self.refreshed = Some(Instant::now());
        if self.image.is_none() {
            if !isolated {
                let Some(child) = spawn_preview(&labelled(image, roamkey_i18n::current_language()))
                else {
                    return;
                };
                self.child = Some(child);
            }
            self.image = Some(image.clone());
            self.out
                .record(TestRecord::PreviewShown { count: image.count });
        }
    }
    pub(crate) fn hide(&mut self) {
        self.child = None;
        if self.image.take().is_some() {
            self.out.record(TestRecord::PreviewHidden);
        }
        self.refreshed = None;
    }
    pub(crate) fn expire(&mut self) {
        if self
            .refreshed
            .is_some_and(|t| t.elapsed() > Duration::from_millis(700))
        {
            self.hide();
        }
    }
}

/// `image` as shown to the user: with words where there is no name.
fn labelled(image: &DragPreview, lang: Language) -> DragPreview {
    let mut image = image.clone();
    if image.is_unnamed() {
        image.name = roamkey_i18n::translate_in(lang, "notify-unnamed-files", None);
    }
    image
}

fn spawn_preview(image: &DragPreview) -> Option<tokio::process::Child> {
    // 文件名走匿名管道，不出现在进程列表、剪贴板或临时文件里。
    let mut child = platform::helper_command()
        .ok()?
        .arg("--preview")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let mut pipe = child.stdin.take()?;
    let data = format!(
        "{}\n{}\n{}",
        image.count,
        u8::from(image.folder),
        image.name
    );
    tokio::spawn(async move {
        let _ = pipe.write_all(data.as_bytes()).await;
    });
    Some(child)
}

/// Tell the user how it went.
fn conclude(result: io::Result<Delivered>, notices: &Notices) {
    match result {
        Ok(Delivered { count, renames }) => {
            log::info!("file drop finished: {count} items");
            // Drags with links in them fail, so none are ever skipped.
            notices.delivered(count, &renames, 0);
        }
        Err(e) => {
            log::warn!("file drop failed: {e}");
            notices.failed(&e);
        }
    }
}

/// Where the button was released.
enum Place {
    /// L09.
    Test(PathBuf),
    Point(platform::DropPoint),
}

/// Where received files go.
pub(super) enum Target {
    Folder(PathBuf),
    App(platform::AppTarget),
    /// Nothing there takes files: keep them in the receive folder.
    Unsupported(Reason),
}

/// A completed drop.
#[derive(Debug)]
pub(super) struct Delivered {
    pub(super) count: usize,
    pub(super) renames: Vec<names::Rename>,
}

async fn receive(
    ctx: &Arc<Ctx>,
    id: u64,
    upstream: &Upstream,
    expected: Option<String>,
    place: Place,
    notices: &Notices,
) -> io::Result<Delivered> {
    let (target, kind) = match place {
        Place::Test(dir) => (Ok(Target::Folder(dir)), "test_dir"),
        #[cfg(target_os = "macos")]
        Place::Point(point) => platform::resolve_target(point, &notices.control()).await,
        #[cfg(windows)]
        Place::Point(point) => {
            let target = platform::resolve_target(point).await;
            let kind = match &target {
                Ok(Target::Folder(_)) => "folder",
                Ok(Target::App(_)) => "app",
                Ok(Target::Unsupported(_)) | Err(_) => "none",
            };
            (target, kind)
        }
    };
    notices.record(TestRecord::DropTarget { kind });
    receive_into(ctx, id, upstream, expected, target?, notices).await
}

/// Fetch offer `id` into a staging directory and hand it to `target`.
/// Whatever goes wrong, the target folder keeps only complete entries and
/// the staging directory goes away, unless the error says that the files
/// were kept ([`failure::files_kept`]).
pub(super) async fn receive_into(
    ctx: &Arc<Ctx>,
    id: u64,
    upstream: &Upstream,
    expected: Option<String>,
    target: Target,
    notices: &Notices,
) -> io::Result<Delivered> {
    // Before asking for any data, so that a read-only folder fails early.
    let mut staging = match &target {
        Target::Folder(dir) => platform::staging_for(dir).await?,
        Target::App(_) | Target::Unsupported(_) => Staging::in_drops().await?,
    };
    let work = async {
        let mut stream = open_stream(ctx, upstream, id, REQ_DRAG_FETCH_V1, expected).await?;
        fill_and_deliver(&mut stream, &mut staging, target, notices).await
    };
    #[cfg(target_os = "macos")]
    let control = notices.control();
    #[cfg(target_os = "macos")]
    let work = control.unless_cancelled(work);
    let result = work.await;
    staging.discard().await;
    result
}

async fn fill_and_deliver<R: AsyncRead + Unpin>(
    stream: &mut R,
    staging: &mut Staging,
    target: Target,
    notices: &Notices,
) -> io::Result<Delivered> {
    let dir = staging.path().to_owned();
    let final_dir = match &target {
        Target::Folder(dir) => Some(dir.as_path()),
        Target::App(_) | Target::Unsupported(_) => None,
    };
    let progress = OnceAt::new(NOTIFY_START_BYTES, || {
        notices.receiving(arriving(&dir), None);
    });
    #[cfg(target_os = "macos")]
    let mut progress = notices.counting(progress, &dir);
    #[cfg(windows)]
    let mut progress = progress;
    let unpacking = archive::read_drag_archive(stream, &dir, final_dir, &mut progress);
    // On macOS the window shows the progress and lets the user cancel. A
    // stream that stalls ends by itself.
    #[cfg(windows)]
    let unpacking = async {
        let limit = Duration::from_secs(3600);
        tokio::time::timeout(limit, unpacking).await?
    };
    let unpacked = unpacking.await?;
    let (roots, renames) = (unpacked.roots, unpacked.renames);
    if roots.is_empty() {
        return Err(io::Error::other("nothing was sent"));
    }
    let count = roots.len();
    notices.set_subject(subject_of(&roots));
    #[cfg(target_os = "macos")]
    if !matches!(target, Target::Folder(_)) {
        // From here on the files stay, whatever happens to the drop or to
        // this program.
        notices.commit()?;
        staging.keep();
        notices.kept(&roots);
    }
    match target {
        Target::Folder(dir) => {
            #[cfg(target_os = "macos")]
            {
                let result = platform::put_into(staging.take(), roots, dir, notices).await;
                if result.as_ref().is_err_and(failure::files_kept) {
                    notices.renamed(&renames);
                }
                result?;
            }
            #[cfg(windows)]
            platform::put_into(roots, dir, notices).await?;
        }
        Target::App(app) => {
            let result = platform::deliver(app, &dir, &roots).await;
            match &result {
                // 浏览器和聊天软件可能在拖放结束后才开始读取文件。
                Ok(()) => {
                    staging.keep();
                    #[cfg(target_os = "macos")]
                    notices.put_into_app();
                }
                Err(e) if failure::files_kept(e) => {
                    staging.keep();
                    notices.renamed(&renames);
                }
                Err(_) => {}
            }
            result?;
        }
        Target::Unsupported(reason) => {
            staging.keep();
            #[cfg(windows)]
            if let Err(e) = platform::reveal(&roots).await {
                log::warn!("cannot show the receive folder: {e}");
            }
            notices.renamed(&renames);
            return Err(failure::error(reason));
        }
    }
    Ok(Delivered { count, renames })
}

/// Receive folder for files that didn't make it to where they were dropped,
/// and for files handed to apps.
pub(super) fn drops_root() -> Option<PathBuf> {
    Some(cache_root()?.join("drops"))
}

/// Name for a transfer still running: archives don't announce their
/// contents, so go by what has arrived in `staging`.
pub(super) fn arriving(staging: &Path) -> Option<Subject> {
    let entries: Vec<PathBuf> = std::fs::read_dir(staging)
        .map(|dir| dir.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    match entries.as_slice() {
        [only] => Some(subject_of(std::slice::from_ref(only))),
        _ => None,
    }
}

/// A staging directory, removed when dropped unless kept.
pub(super) struct Staging(Option<PathBuf>);

impl Staging {
    /// Hidden directory inside the folder the files are dropped into, so
    /// that moving them out later is a rename on the same volume.
    #[cfg(windows)]
    fn in_folder(dir: &Path) -> io::Result<Self> {
        Self::create(dir).map_err(|e| match e.kind() {
            // A read-only volume is one more folder we can't write to.
            io::ErrorKind::ReadOnlyFilesystem => io::Error::new(io::ErrorKind::PermissionDenied, e),
            _ => e,
        })
    }

    /// Directory in the receive folder.
    async fn in_drops() -> io::Result<Self> {
        let root = drops_root().ok_or_else(|| io::Error::other("no cache folder"))?;
        let create = async {
            tokio::fs::create_dir_all(&root).await?;
            let pruned = root.clone();
            tokio::task::spawn_blocking(move || prune_cache(&pruned, pending::shared())).await?;
            Self::create(&root)
        };
        create.await.map_err(|e| match e.kind() {
            // Would read as "no permission for the folder you dropped into".
            io::ErrorKind::PermissionDenied => io::Error::other(e.to_string()),
            _ => e,
        })
    }

    pub(super) fn create(parent: &Path) -> io::Result<Self> {
        let staging = tempfile::Builder::new()
            .prefix(STAGING_PREFIX)
            .rand_bytes(STAGING_RANDOM)
            .tempdir_in(parent)?;
        let staging = Self(Some(staging.keep()));
        platform::hide_staging(staging.path());
        Ok(staging)
    }

    pub(super) fn path(&self) -> &Path {
        self.0.as_deref().expect("neither kept nor discarded yet")
    }

    /// Whoever has the result decides what becomes of the directory.
    #[cfg(target_os = "macos")]
    fn take(&mut self) -> Self {
        Self(self.0.take())
    }

    /// Should the program end from now on, the directory stays, as if
    /// [kept](Self::keep).
    pub(super) fn release(&self) {
        if let Some(dir) = &self.0 {
            // The day begins now. A large transfer can take longer.
            if let Err(e) = platform::set_modified(dir, SystemTime::now()) {
                log::debug!("can't change the time of {}: {e}", dir.display());
            }
            platform::keep_staging(dir);
        }
    }

    /// Leave the directory on disk; [`prune_cache`] deletes it in a day.
    pub(super) fn keep(&mut self) {
        self.release();
        self.0 = None;
    }

    /// Delete it now, allowing time for a virus scanner to let go. Blocking.
    pub(super) fn delete(mut self) {
        if let Some(dir) = self.0.take() {
            platform::remove_staging(&dir, true);
        }
    }

    async fn discard(self) {
        // Moves all of `self`, so that it is still dropped if the runtime
        // shuts down before the closure runs.
        let _ = tokio::task::spawn_blocking(move || self.delete()).await;
    }
}

impl Drop for Staging {
    /// The transfer was aborted. This may be a runtime thread: don't wait.
    fn drop(&mut self) {
        if let Some(dir) = self.0.take() {
            platform::remove_staging(&dir, false);
        }
    }
}

// 拖入应用后留出一天给异步上传。只移除本模块创建的临时目录，正在使用的除外。
fn prune_cache(root: &Path, pending: Option<&pending::Pending>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(STAGING_PREFIX)
            && entry.file_type().is_ok_and(|ty| ty.is_dir())
            && entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > KEPT_FOR)
            && !pending.is_some_and(|pending| pending.in_use(&entry.path()))
        {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Delete staging directories that earlier runs could not. Blocking; meant
/// for startup.
pub(super) fn cleanup_pending() {
    if let Some(pending) = pending::shared() {
        pending.sweep();
    }
}

/// Entry point of the helper process.
pub fn native_drop() -> i32 {
    platform::native_drop()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_is_only_sent_to_a_capable_peer() {
        let image = DragPreview {
            name: "照片.png".into(),
            folder: false,
            count: 3,
        };
        assert!(hover_event(2, 0, image.clone()).is_none());
        assert!(matches!(
            hover_event(2, CAP_FILE_DRAG_V1, image.clone()),
            Some(ProtoEvent::FileHover { serial: 2 })
        ));
        let event = hover_event(2, CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1, image.clone());
        assert!(matches!(event, Some(ProtoEvent::FilePreview {
            serial: 2, return_offer: None, preview
        }) if preview == image));
    }
    #[test]
    fn only_intended_peer_can_read_an_unexpired_offer_once() {
        let mut offers = Offers::default();
        let id = offers.insert("甲".into(), Source::Local(vec!["/file".into()]));
        assert!(offers.take(id, "乙").is_none());
        assert!(offers.take(id, "甲").is_some());
        assert!(offers.take(id, "甲").is_none());
        let stale = offers.insert("甲".into(), Source::Local(vec![]));
        offers.0.front_mut().unwrap().1 -= Duration::from_secs(151);
        assert!(offers.take(stale, "甲").is_none());
    }
    fn image(name: &str) -> DragPreview {
        DragPreview {
            name: name.into(),
            folder: false,
            count: 1,
        }
    }

    #[test]
    fn preview_of_a_test_instance_is_only_logged() {
        let (out, seen) = Output::captured();
        let mut preview = Preview {
            out,
            ..Default::default()
        };
        preview.hide();
        preview.show_with(&image("a"), true);
        preview.show_with(&image("a"), true);
        assert!(preview.child.is_none());
        preview.show_with(&image("b"), true);
        preview.expire();
        preview.refreshed = Some(Instant::now() - Duration::from_secs(1));
        preview.expire();
        preview.expire();
        use TestRecord::{PreviewHidden, PreviewShown};
        assert_eq!(
            seen.lock().unwrap().records,
            [
                PreviewShown { count: 1 },
                PreviewHidden,
                PreviewShown { count: 1 },
                PreviewHidden
            ]
        );
    }

    #[test]
    fn a_drag_without_a_name_is_labelled_in_every_language() {
        for lang in Language::ALL {
            for name in [input_event::UNNAMED, "文件"] {
                let label = labelled(&image(name), lang);
                assert!(label.valid(), "{label:?}");
                let expected = roamkey_i18n::translate_in(lang, "notify-unnamed-files", None);
                assert_eq!(label.name, expected);
            }
            assert_eq!(labelled(&image("a.txt"), lang), image("a.txt"));
        }
        assert_eq!(labelled(&image("文件"), Language::En).name, "File");
    }

    /// An archive of `names`, each holding `content`.
    async fn packed(names: &[&str], content: &[u8]) -> Vec<u8> {
        let src = tempfile::tempdir().unwrap();
        let roots: Vec<PathBuf> = names.iter().map(|n| src.path().join(n)).collect();
        for root in &roots {
            std::fs::write(root, content).unwrap();
        }
        let mut data = Vec::new();
        archive::write_archive(&roots, &mut data, &mut (), archive::LinkMode::Emit)
            .await
            .unwrap();
        data
    }

    async fn drop_into(dir: &Path, stream: &[u8], notices: &Notices) -> io::Result<Delivered> {
        let mut staging = platform::staging_for(dir).await?;
        assert_eq!(staging.path().starts_with(dir), cfg!(windows));
        let target = Target::Folder(dir.into());
        let result = fill_and_deliver(&mut &stream[..], &mut staging, target, notices).await;
        staging.discard().await;
        result
    }

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[tokio::test]
    async fn test_folder_replaces_the_desktop_and_stays_clean_on_failure() {
        let cert = Certificate::generate_self_signed(["x".to_owned()]).unwrap();
        let (ctx, _events) = Ctx::new(
            cert,
            Default::default(),
            Default::default(),
            Output::captured().0,
            Default::default(),
        );
        let dir = tempfile::tempdir().unwrap();
        // Bound but not accepting transfers: closed right away.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { drop(listener.accept().await) });
        let upstream = Upstream::Client {
            addr,
            fingerprint: "00".into(),
        };
        let (notices, seen) = Notices::captured("mac");
        let place = Place::Test(dir.path().into());
        let result = receive(&ctx, 1, &upstream, None, place, &notices).await;
        conclude(result, &notices);
        assert!(entries(dir.path()).is_empty());
        let seen = seen.lock().unwrap();
        let kind = "test_dir";
        assert_eq!(seen.records[0], TestRecord::DropTarget { kind });
        assert!(matches!(seen.records[1], TestRecord::Failed { .. }));
        assert_eq!(seen.texts.len(), 1);
    }

    #[tokio::test]
    async fn completed_drop_is_recorded_without_a_notice() {
        let dir = tempfile::tempdir().unwrap();
        let (notices, seen) = Notices::captured("mac");
        let data = packed(&["a.txt", "b.txt"], b"x").await;
        conclude(drop_into(dir.path(), &data, &notices).await, &notices);
        assert_eq!(entries(dir.path()), ["a.txt", "b.txt"]);
        let seen = seen.lock().unwrap();
        assert!(seen.texts.is_empty());
        assert_eq!(
            seen.records,
            [TestRecord::Delivered {
                count: 2,
                renamed: 0,
                skipped_links: 0
            }]
        );
    }

    #[tokio::test]
    async fn large_drop_is_announced_once() {
        let dir = tempfile::tempdir().unwrap();
        let (notices, seen) = Notices::captured("mac");
        let data = packed(&["big.bin"], &vec![7; NOTIFY_START_BYTES as usize + 1]).await;
        conclude(drop_into(dir.path(), &data, &notices).await, &notices);
        let seen = seen.lock().unwrap();
        assert_eq!(
            seen.texts,
            ["Receiving \u{201c}big.bin\u{201d} from \u{201c}mac\u{201d}\u{2026}"]
        );
        assert_eq!(seen.records[0], TestRecord::Receiving);
        assert_eq!(seen.records.len(), 3);
    }

    #[tokio::test]
    async fn truncated_drop_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let (notices, _) = Notices::captured("mac");
        let data = packed(&["a.txt", "b.txt"], b"content").await;
        for cut in [0, 8, 20, data.len() - 1] {
            let err = drop_into(dir.path(), &data[..cut], &notices).await;
            let kind = failure::classify(&err.unwrap_err());
            assert_eq!(kind, failure::FailureKind::ConnectionLost);
            assert!(entries(dir.path()).is_empty(), "cut at {cut}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn dropped_links_fail_with_their_own_notice() {
        let (src, dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(src.path().join("a"), b"a").unwrap();
        std::os::unix::fs::symlink("a", src.path().join("link")).unwrap();
        let mut data = Vec::new();
        archive::write_archive(
            &[src.path().to_owned()],
            &mut data,
            &mut (),
            archive::LinkMode::Mark,
        )
        .await
        .unwrap();
        let (notices, seen) = Notices::captured("mac");
        conclude(drop_into(dir.path(), &data, &notices).await, &notices);
        assert!(entries(dir.path()).is_empty());
        let seen = seen.lock().unwrap();
        assert!(seen.texts[0].contains("symbolic links"));
        assert_eq!(
            seen.records[0],
            TestRecord::Failed {
                kind: "other",
                reason: Some("contains_link")
            }
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn read_only_folder_is_reported_as_not_writable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mode = std::fs::Permissions::from_mode;
        std::fs::set_permissions(dir.path(), mode(0o500)).unwrap();
        let result = platform::staging_for(dir.path()).await;
        std::fs::set_permissions(dir.path(), mode(0o700)).unwrap();
        // Root may write anyway.
        if let Err(e) = result {
            assert_eq!(failure::classify(&e), failure::FailureKind::NotWritable);
        }
    }

    #[test]
    fn aborted_transfer_removes_its_staging_directory() {
        let dir = tempfile::tempdir().unwrap();
        let staging = Staging::create(dir.path()).unwrap();
        std::fs::write(staging.path().join("half"), b"x").unwrap();
        drop(staging);
        assert!(entries(dir.path()).is_empty());
        let mut kept = Staging::create(dir.path()).unwrap();
        kept.keep();
        drop(kept);
        assert_eq!(entries(dir.path()).len(), 1);
    }

    #[test]
    fn received_files_stay_for_a_day_after_the_transfer() {
        let root = tempfile::tempdir().unwrap();
        let pending = pending::Pending::new(root.path().join("pending-cleanup.txt"));
        let long_ago = SystemTime::now() - KEPT_FOR - Duration::from_secs(3600);
        let staging = || {
            let staging = Staging::create(root.path()).unwrap();
            platform::set_modified(staging.path(), long_ago).unwrap();
            staging
        };
        // Still arriving, for longer than a day.
        let (arriving, mut kept) = (staging(), staging());
        let (busy, dir) = (arriving.path().to_owned(), kept.path().to_owned());
        pending.add(&busy);
        prune_cache(root.path(), Some(&pending));
        assert!(busy.exists() && !dir.exists());

        std::fs::create_dir(&dir).unwrap();
        platform::set_modified(&dir, long_ago).unwrap();
        kept.keep();
        prune_cache(root.path(), Some(&pending));
        assert!(dir.exists());
        for dir in [&busy, &dir] {
            pending.forget(dir);
            platform::set_modified(dir, long_ago).unwrap();
        }
        prune_cache(root.path(), Some(&pending));
        assert!(!busy.exists() && !dir.exists());
    }

    #[test]
    fn the_last_preview_names_the_drop_once() {
        let shown = Shown(Mutex::default());
        let show = |name: &str, folder, count| {
            shown.set(&DragPreview {
                name: name.into(),
                folder,
                count,
            });
        };
        show("a.txt", false, 1);
        assert_eq!(shown.take(), Some(Subject::Named("a.txt".into())));
        assert_eq!(shown.take(), None);
        show("a.txt", false, 3);
        assert_eq!(shown.take(), Some(Subject::Count(3)));
        // Stands for "unknown", and hides what was there before.
        for name in [input_event::UNNAMED, "文件"] {
            show("a.txt", false, 1);
            show(name, false, 1);
            assert_eq!(shown.take(), None);
        }
        show("文件", true, 1);
        shown.0.lock().unwrap().as_mut().unwrap().1 -= Shown::VALID;
        assert_eq!(shown.take(), None);
    }
}

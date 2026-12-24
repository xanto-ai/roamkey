//! Pasting on macOS (contracts 9.6): straight into the folder that is open in
//! Finder when ⌘V is pressed. Elsewhere, or if Finder may not be asked, the
//! files go to the clipboard, as on Windows.

use std::collections::HashSet;
use std::ffi::OsString;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::process::Command;

use super::*;

/// Finder usually answers right away. The download starts after this at the
/// latest.
const ANSWER_WAIT: Duration = Duration::from_millis(1500);
/// Without an answer by then there will be none, unless the user is being
/// asked for permission.
const ANSWER_LIMIT: Duration = Duration::from_secs(6);
/// Paths have at most 1024 bytes.
const MAX_ANSWER_BYTES: usize = 4096;

/// Offers being downloaded, each with the folder it goes to, or `None` for
/// the clipboard.
pub(super) type Downloading = Arc<Mutex<HashSet<Target>>>;
type Target = (u64, Option<PathBuf>);

/// An entry in [`Downloading`], removed with this value.
struct Claim {
    downloading: Downloading,
    target: Target,
}

impl Claim {
    /// `None` if the same is under way.
    fn new(downloading: &Downloading, target: Target) -> Option<Self> {
        let new = downloading.lock().expect("lock").insert(target.clone());
        new.then(|| Self {
            downloading: downloading.clone(),
            target,
        })
    }

    /// The folder was not known before. Returns whether nothing else is on
    /// its way there.
    fn set_folder(&mut self, folder: &Path) -> bool {
        let target = (self.target.0, Some(folder.to_owned()));
        let mut downloading = self.downloading.lock().expect("lock");
        let new = downloading.insert(target.clone());
        if new {
            downloading.remove(&self.target);
            self.target = target;
        }
        new
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if let Ok(mut downloading) = self.downloading.lock() {
            downloading.remove(&self.target);
        }
    }
}

/// How to find out where pasted files go.
enum Question {
    /// To the clipboard, without asking: test instances.
    Skip,
    /// L14: into this folder.
    Folder(PathBuf),
    /// Whatever this helper process says.
    Finder(io::Result<Command>),
}

impl Question {
    fn choose(clipboard: &ClipboardTarget, folder: Option<OsString>) -> Self {
        match folder.filter(|dir| !dir.is_empty()) {
            Some(dir) => Self::Folder(dir.into()),
            None if *clipboard == ClipboardTarget::System => {
                Self::Finder(drag::finder_paste_command())
            }
            None => Self::Skip,
        }
    }

    /// Dropping this ends the helper process. `asking` is set as soon as the
    /// system asks the user for permission.
    async fn answer(self, asking: &AtomicBool) -> Answer {
        match self {
            Self::Skip => Answer::Skipped,
            Self::Folder(dir) => Answer::Folder(dir, "test_dir"),
            Self::Finder(command) => {
                let answer = match command {
                    Ok(command) => ask(command, asking).await,
                    Err(e) => Err(e),
                };
                answer.unwrap_or_else(|e| {
                    log::warn!("cannot ask Finder for the folder: {e}");
                    Answer::Clipboard("error")
                })
            }
        }
    }
}

/// With the name for the L11 log.
#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Folder(PathBuf, &'static str),
    /// No folder, for this reason.
    Clipboard(&'static str),
    Skipped,
}

/// Contract 9.2, `--finder-paste`.
async fn ask(mut command: Command, asking: &AtomicBool) -> io::Result<Answer> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let mut output = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("no pipe"))?;
    let mut data = Vec::new();
    while output.read_buf(&mut data).await? > 0 {
        if data.first() == Some(&0) {
            asking.store(true, Ordering::SeqCst);
        }
        if data.len() > MAX_ANSWER_BYTES {
            return Err(io::Error::other("the answer is too long"));
        }
    }
    let code = child.wait().await?.code();
    let path = data.strip_prefix(&[0]).unwrap_or(&data);
    Ok(match code {
        Some(0) => match drag::folder_from(path) {
            Some(dir) => Answer::Folder(dir, "finder"),
            None => Answer::Clipboard("no_folder"),
        },
        Some(1) => Answer::Clipboard("not_finder"),
        Some(2) => Answer::Clipboard("editing"),
        Some(3) => Answer::Clipboard("denied"),
        Some(4) => Answer::Clipboard("no_folder"),
        _ => Answer::Clipboard("error"),
    })
}

/// Where the files go, as far as it is known.
#[derive(Debug, PartialEq, Eq)]
enum Destination {
    Unknown,
    Folder(PathBuf),
    Clipboard,
}

impl Destination {
    fn folder(&self) -> Option<&Path> {
        match self {
            Self::Folder(dir) => Some(dir),
            _ => None,
        }
    }

    /// Of the final `answer`, which is recorded.
    fn settle(answer: Answer, ctx: &Ctx) -> Self {
        let (destination, kind) = match answer {
            Answer::Folder(dir, kind) => (Self::Folder(dir), kind),
            Answer::Clipboard(kind) => (Self::Clipboard, kind),
            Answer::Skipped => return Self::Clipboard,
        };
        log::info!("pasting into: {kind}");
        ctx.out.record(TestRecord::PasteTarget { kind });
        destination
    }
}

impl FileTransfer {
    /// The user pressed ⌘V while an offer is armed: download it. Several
    /// downloads can run at the same time, unless they would do the same.
    pub(crate) fn start_download(&mut self) {
        let Some(armed) = self.armed.clone() else {
            log::debug!("paste requested with no pending offer");
            return;
        };
        let folder = std::env::var_os("ROAMKEY_TEST_PASTE_DIR");
        let paste = Paste {
            armed,
            question: Question::choose(&self.clipboard, folder),
            pressed: Instant::now(),
            root: staging_root(),
        };
        let (ctx, downloading) = (self.ctx.clone(), self.downloading.clone());
        self.rt().spawn(async move {
            if let Some((event, _claim)) = paste.run(&ctx, &downloading).await {
                let _ = ctx.events.send(event);
            }
        });
    }
}

struct Paste {
    armed: ArmedOffer,
    question: Question,
    pressed: Instant,
    root: Option<PathBuf>,
}

/// Why nothing was downloaded.
enum Problem {
    /// The offer can't be fetched. ⌘V should paste normally again.
    Offer(io::Error),
    /// Pasting elsewhere may work.
    Folder(io::Error),
    /// The same files are on their way to the same folder.
    Duplicate,
}

impl Paste {
    /// The event, if there is one, tells the service what to do with the
    /// clipboard. The offer stays armed until then, or for good if the files
    /// went into a folder: they can be pasted again.
    async fn run(
        self,
        ctx: &Arc<Ctx>,
        downloading: &Downloading,
    ) -> Option<(TransferEvent, Claim)> {
        let Self {
            armed:
                ArmedOffer {
                    offer,
                    upstream,
                    peer,
                },
            question,
            pressed,
            root,
        } = self;
        let asking = AtomicBool::new(false);
        let mut answer = std::pin::pin!(question.answer(&asking));
        let mut destination = match tokio::time::timeout(ANSWER_WAIT, &mut answer).await {
            Ok(answer) => Destination::settle(answer, ctx),
            Err(_) => Destination::Unknown,
        };
        let target = (offer.id, destination.folder().map(Path::to_owned));
        let Some(mut claim) = Claim::new(downloading, target) else {
            log::info!("these files are being received already; ignoring the paste");
            return None;
        };
        let notices = ctx.notices(peer).shown_in(&ctx.transfers, pressed);
        notices.set_subject(offer_subject(&offer));
        notices.expect_bytes(offer.total_bytes);
        if offer.total_bytes >= NOTIFY_START_BYTES {
            notices.receiving(None, Some(offer.total_bytes));
        }
        if let Some(Err(e)) = destination.folder().map(place::check) {
            log::warn!("cannot paste into that folder: {e}");
            notices.failed(&e);
            return None;
        }
        let failed = |e: io::Error| {
            log::warn!("failed to receive {offer}: {e}");
            notices.failed(&cache_error(e));
            // Give ⌘V back to the user rather than eating it forever.
            TransferEvent::Failed { offer_id: offer.id }
        };
        let slot = match Slot::reserve(ctx, offer.id, root).await {
            Ok(slot) => slot,
            Err(e) => return Some((failed(e), claim)),
        };
        let work = async {
            let mut progress = notices.counting(LogProgress::receiving(&offer), &slot.dir);
            let mut download = std::pin::pin!(slot.fill(&offer, &upstream, &mut progress));
            let mut unpacked = None;
            loop {
                if unpacked.is_some() && destination != Destination::Unknown {
                    break;
                }
                let answer = tokio::select! {
                    result = &mut download, if unpacked.is_none() => {
                        match result {
                            Ok(files) => unpacked = Some(files),
                            Err(e) => return Ok(Err(Problem::Offer(e))),
                        }
                        continue;
                    }
                    answer = &mut answer, if destination == Destination::Unknown => answer,
                    () = tokio::time::sleep(ANSWER_WAIT),
                        if unpacked.is_some() && !asking.load(Ordering::SeqCst) =>
                    {
                        if pressed.elapsed() < ANSWER_LIMIT || asking.load(Ordering::SeqCst) {
                            continue;
                        }
                        log::warn!("Finder does not answer");
                        Answer::Clipboard("error")
                    }
                };
                destination = Destination::settle(answer, ctx);
                if let Some(dir) = destination.folder() {
                    if let Err(e) = place::check(dir) {
                        return Ok(Err(Problem::Folder(e)));
                    }
                    if !claim.set_folder(dir) {
                        return Ok(Err(Problem::Duplicate));
                    }
                }
            }
            Ok(Ok(unpacked.unwrap_or_default()))
        };
        let unpacked = match notices.control().unless_cancelled(work).await {
            Ok(Ok(unpacked)) => unpacked,
            Ok(Err(problem)) => {
                slot.discard().await;
                return match problem {
                    Problem::Offer(e) => Some((failed(e), claim)),
                    Problem::Folder(e) => {
                        log::warn!("cannot paste into that folder: {e}");
                        notices.failed(&e);
                        None
                    }
                    Problem::Duplicate => {
                        log::info!("these files are being received already; ending this paste");
                        None
                    }
                };
            }
            Err(e) => {
                slot.discard().await;
                notices.failed(&e);
                return None;
            }
        };
        let elapsed = pressed.elapsed();
        log::info!("received {offer} in {:.1}s", elapsed.as_secs_f64());
        if let Destination::Folder(dir) = destination {
            fill_folder(slot, unpacked, dir, &notices).await;
            return None;
        }
        if let Err(e) = notices.commit() {
            slot.discard().await;
            notices.failed(&e);
            return None;
        }
        slot.keep();
        let mut event = conclude_download(offer.id, unpacked, elapsed, notices);
        if let TransferEvent::Staged { files, .. } = &mut event {
            // Something else may have the keyboard after the question.
            files.paste &= !asking.load(Ordering::SeqCst);
        }
        Some((event, claim))
    }
}

/// Put downloaded files into `dir`. Those that don't go there stay in the
/// receive folder for a day.
async fn fill_folder(slot: Slot, unpacked: Unpacked, dir: PathBuf, notices: &Notices) {
    let Unpacked {
        roots,
        renames,
        skipped_links,
    } = unpacked;
    let count = roots.len();
    let result = async {
        if roots.is_empty() {
            return Err(io::Error::other("nothing was sent"));
        }
        // Downloads don't survive the next start; what is there does.
        let staging = drag::move_to_drops(&slot.dir).await.map_err(cache_error)?;
        let roots = roots.iter().filter_map(|root| root.file_name());
        let roots = roots.map(|name| staging.path().join(name)).collect();
        place::put_into(staging, roots, dir, notices).await
    };
    let result = result.await;
    slot.discard().await;
    match result {
        Ok(()) => notices.delivered(count, &renames, skipped_links),
        Err(e) => {
            log::warn!("the pasted files were not put into the folder: {e}");
            if failure::files_kept(&e) {
                notices.differences(count, &renames, skipped_links);
            }
            notices.failed(&e);
        }
    }
}

/// Without a folder, like everywhere else.
#[cfg(test)]
pub(super) async fn run_download(
    ctx: &Arc<Ctx>,
    armed: ArmedOffer,
    root: Option<PathBuf>,
) -> TransferEvent {
    let paste = Paste {
        armed,
        question: Question::Skip,
        pressed: Instant::now(),
        root,
    };
    let result = paste.run(ctx, &Downloading::default()).await;
    result.expect("not in a folder").0
}

#[cfg(test)]
mod tests {
    use super::super::tests::{
        SHORT, authorized, cert, file_offer, fp, node, node_with, share, transfer_with,
    };
    use super::*;

    /// A computer with files, and this one.
    struct Pair {
        source: Arc<Ctx>,
        addr: SocketAddr,
        fingerprint: String,
        ctx: Arc<Ctx>,
        events: UnboundedReceiver<TransferEvent>,
        seen: Arc<Mutex<Captured>>,
        downloading: Downloading,
        dir: tempfile::TempDir,
    }

    async fn pair() -> Pair {
        let (a, b) = (cert(), cert());
        let (source, _, addr) = node(&a, authorized(&[(&b, true)])).await;
        let (out, seen) = Output::captured();
        let (ctx, events, _) = node_with(&b, authorized(&[]), SHORT, out).await;
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("folder")).unwrap();
        Pair {
            source,
            addr,
            fingerprint: fp(&a),
            ctx,
            events,
            seen,
            downloading: Default::default(),
            dir,
        }
    }

    impl Pair {
        fn folder(&self) -> PathBuf {
            self.dir.path().join("folder")
        }

        fn root(&self) -> PathBuf {
            self.dir.path().join("received")
        }

        fn armed(&self, id: u64) -> ArmedOffer {
            ArmedOffer {
                offer: file_offer(id),
                upstream: Upstream::Client {
                    addr: self.addr,
                    fingerprint: self.fingerprint.clone(),
                },
                peer: "mac".into(),
            }
        }

        fn paste(&self, id: u64, question: Question) -> Paste {
            Paste {
                armed: self.armed(id),
                question,
                pressed: Instant::now(),
                root: Some(self.root()),
            }
        }

        async fn run(&self, id: u64, question: Question) -> Option<TransferEvent> {
            let paste = self.paste(id, question);
            let result = paste.run(&self.ctx, &self.downloading).await;
            result.map(|(event, _)| event)
        }

        fn records(&self) -> Vec<TestRecord> {
            std::mem::take(&mut self.seen.lock().unwrap().records)
        }

        fn received(&self) -> usize {
            std::fs::read_dir(self.root()).map_or(0, |dir| dir.count())
        }
    }

    /// `script` stands in for the helper process that asks Finder; `$1` is
    /// `folder`.
    fn finder(script: &str, folder: &Path) -> Question {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script, "sh"]).arg(folder);
        Question::Finder(Ok(command))
    }

    fn target(kind: &'static str) -> TestRecord {
        TestRecord::PasteTarget { kind }
    }

    const DELIVERED: TestRecord = TestRecord::Delivered {
        count: 1,
        renamed: 0,
        skipped_links: 0,
    };

    fn contents(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Whether the files would be pasted by themselves.
    fn staged(event: Option<TransferEvent>) -> bool {
        let Some(TransferEvent::Staged { files, .. }) = event else {
            panic!("{event:?}")
        };
        assert_eq!(std::fs::read(&files.paths[0]).unwrap(), b"content");
        files.paste
    }

    #[test]
    fn finder_is_only_asked_for_the_real_clipboard() {
        let choose = |clipboard, dir: Option<&str>| match Question::choose(
            &clipboard,
            dir.map(Into::into),
        ) {
            Question::Skip => "skip".to_owned(),
            Question::Folder(dir) => dir.display().to_string(),
            Question::Finder(_) => "finder".to_owned(),
        };
        assert_eq!(choose(ClipboardTarget::System, None), "finder");
        assert_eq!(choose(ClipboardTarget::System, Some("")), "finder");
        assert_eq!(choose(ClipboardTarget::Disabled, None), "skip");
        let fake = ClipboardTarget::Fake("/clip".into());
        assert_eq!(choose(fake.clone(), None), "skip");
        assert_eq!(choose(fake, Some("/dir")), "/dir");
    }

    #[tokio::test]
    async fn the_answers_of_the_helper_are_understood() {
        let dir = tempfile::tempdir().unwrap();
        for (script, expected, asked) in [
            (
                "printf %s \"$1\"",
                Answer::Folder(dir.path().into(), "finder"),
                false,
            ),
            (
                "printf '\\0'; sleep 0.1; printf %s \"$1\"",
                Answer::Folder(dir.path().into(), "finder"),
                true,
            ),
            ("printf relative", Answer::Clipboard("no_folder"), false),
            ("exit 1", Answer::Clipboard("not_finder"), false),
            ("exit 2", Answer::Clipboard("editing"), false),
            ("printf '\\0'; exit 3", Answer::Clipboard("denied"), true),
            ("exit 4", Answer::Clipboard("no_folder"), false),
            ("exit 5", Answer::Clipboard("error"), false),
            ("kill -9 $$", Answer::Clipboard("error"), false),
            ("yes", Answer::Clipboard("error"), false),
        ] {
            let asking = AtomicBool::new(false);
            let answer = finder(script, dir.path()).answer(&asking).await;
            assert_eq!(answer, expected, "{script}");
            assert_eq!(asking.into_inner(), asked, "{script}");
        }
        let missing = Question::Finder(Ok(Command::new("/no/such/program")));
        let answer = missing.answer(&AtomicBool::new(false)).await;
        assert_eq!(answer, Answer::Clipboard("error"));
    }

    #[tokio::test]
    async fn files_go_into_the_open_folder_and_can_be_pasted_again() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        for expected in [&["payload.bin"][..], &["payload (1).bin", "payload.bin"]] {
            let question = finder("printf %s \"$1\"", &pair.folder());
            // No event: the clipboard has nothing to do with it.
            assert!(pair.run(id, question).await.is_none());
            assert_eq!(contents(&pair.folder()), expected);
            assert_eq!(pair.records(), [target("finder"), DELIVERED]);
            assert_eq!(pair.received(), 0);
        }
        assert!(pair.ctx.last_staged.lock().unwrap().is_none());
        assert!(pair.ctx.busy_staging.lock().unwrap().is_empty());
        assert!(pair.downloading.lock().unwrap().is_empty());
        assert!(pair.seen.lock().unwrap().texts.is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn without_a_folder_the_files_go_to_the_clipboard() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        for (code, kind) in [
            (1, "not_finder"),
            (2, "editing"),
            (3, "denied"),
            (5, "error"),
        ] {
            let question = finder(&format!("exit {code}"), &pair.folder());
            assert!(staged(pair.run(id, question).await), "{kind}");
            assert_eq!(pair.records(), [target(kind), DELIVERED]);
        }
        // The key must not end up in the question of the system.
        let question = finder("printf '\\0'; exit 3", &pair.folder());
        assert!(!staged(pair.run(id, question).await));
        assert!(contents(&pair.folder()).is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn the_download_does_not_wait_for_the_users_permission() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        // The answer comes long after the files.
        let go = pair.dir.path().join("go");
        let wait = format!(
            "printf '\\0'; while [ ! -e {} ]; do sleep 0.05; done;",
            go.display()
        );
        for (answer, in_folder) in [("printf %s \"$1\"", true), ("exit 3", false)] {
            let question = finder(&format!("{wait} {answer}"), &pair.folder());
            let paste = pair.run(id, question);
            let user = async {
                while pair.received() == 0 {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
                assert!(contents(&pair.folder()).is_empty());
                std::fs::write(&go, b"").unwrap();
            };
            let (event, ()) = tokio::join!(paste, user);
            if in_folder {
                assert!(event.is_none());
                assert_eq!(contents(&pair.folder()), ["payload.bin"]);
                std::fs::remove_file(pair.folder().join("payload.bin")).unwrap();
            } else {
                assert!(!staged(event));
                assert!(contents(&pair.folder()).is_empty());
            }
            std::fs::remove_file(&go).unwrap();
        }
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn a_finder_that_never_answers_is_given_up() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        let pid = pair.dir.path().join("pid");
        let script = format!("echo $$ > {}; exec sleep 60", pid.display());
        let start = Instant::now();
        assert!(staged(pair.run(id, finder(&script, &pair.folder())).await));
        assert!(start.elapsed() >= ANSWER_LIMIT);
        assert_eq!(pair.records()[0], target("error"));
        let pid: i32 = std::fs::read_to_string(pid)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // The helper is gone, too. SAFETY: signal 0 only checks for it.
        while unsafe { libc::kill(pid, 0) } == 0 {
            assert!(start.elapsed() < Duration::from_secs(20));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test]
    async fn the_same_files_go_to_the_same_folder_only_once_at_a_time() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        let running = |folder| Claim::new(&pair.downloading, (id, folder)).unwrap();
        let into_folder = || Question::Folder(pair.folder());

        let first = running(Some(pair.folder()));
        assert!(pair.run(id, into_folder()).await.is_none());
        assert!(contents(&pair.folder()).is_empty());
        // Elsewhere is fine, and so are other files.
        assert!(staged(pair.run(id, Question::Skip).await));
        drop(first);
        let first = running(None);
        assert!(pair.run(id, Question::Skip).await.is_none());
        let (other, other_src) = share(&pair.source, b"content");
        assert!(staged(pair.run(other, Question::Skip).await));
        assert!(pair.run(id, into_folder()).await.is_none());
        assert_eq!(contents(&pair.folder()), ["payload.bin"]);
        drop(first);

        // Finder names the folder when the same is under way already.
        let first = running(Some(pair.folder()));
        let late = finder("sleep 2; printf %s \"$1\"", &pair.folder());
        assert!(pair.run(id, late).await.is_none());
        assert_eq!(contents(&pair.folder()), ["payload.bin"]);
        assert!(pair.ctx.busy_staging.lock().unwrap().is_empty());
        drop(first);
        assert!(pair.downloading.lock().unwrap().is_empty());
        for src in [src, other_src] {
            let _ = std::fs::remove_dir_all(src);
        }
    }

    #[tokio::test]
    async fn a_folder_that_can_not_be_written_to_fails_without_a_download() {
        use std::os::unix::fs::PermissionsExt;
        let pair = pair().await;
        let mode = std::fs::Permissions::from_mode;
        std::fs::set_permissions(pair.folder(), mode(0o500)).unwrap();
        let writable = place::check(&pair.folder()).is_ok();
        // The offer doesn't even exist.
        let event = pair.run(1, Question::Folder(pair.folder())).await;
        std::fs::set_permissions(pair.folder(), mode(0o700)).unwrap();
        // Root may write anyway.
        if !writable {
            assert!(event.is_none());
            assert_eq!(pair.received(), 0);
            let records = pair.records();
            assert_eq!(records[0], target("test_dir"));
            assert_eq!(
                records[1],
                TestRecord::Failed {
                    kind: "not_writable",
                    reason: None
                }
            );
        }
    }

    #[tokio::test]
    async fn an_offer_that_is_gone_gives_the_paste_key_back() {
        let pair = pair().await;
        let event = pair.run(1, Question::Folder(pair.folder())).await;
        assert!(matches!(event, Some(TransferEvent::Failed { offer_id: 1 })));
        assert!(contents(&pair.folder()).is_empty());
        assert_eq!(pair.received(), 0);
    }

    #[tokio::test]
    async fn files_that_arrive_too_late_for_their_folder_are_kept() {
        let pair = pair().await;
        let (id, src) = share(&pair.source, b"content");
        let slot = Slot::reserve(&pair.ctx, id, Some(pair.root()))
            .await
            .unwrap();
        let armed = pair.armed(id);
        let unpacked = slot
            .fill(&armed.offer, &armed.upstream, &mut ())
            .await
            .unwrap();
        std::fs::remove_dir(pair.folder()).unwrap();
        let notices = pair.ctx.notices("mac".into());
        let notices = notices.shown_in(&pair.ctx.transfers, Instant::now());
        fill_folder(slot, unpacked, pair.folder(), &notices).await;
        drop(notices);
        assert!(!pair.folder().exists());
        assert_eq!(pair.received(), 0);
        let texts = std::mem::take(&mut pair.seen.lock().unwrap().texts);
        assert!(texts.len() == 1 && texts[0].contains("no longer exists"));
        let failed = TestRecord::Failed {
            kind: "other",
            reason: Some("folder_gone"),
        };
        assert_eq!(pair.records()[0], failed);
        // The window can show them.
        let kept = pair.ctx.transfers.files_of_last_row();
        assert_eq!(kept.len(), 1);
        assert_eq!(std::fs::read(&kept[0]).unwrap(), b"content");
        let staging = kept[0].parent().unwrap();
        assert!(staging.starts_with(drag::drops_root().unwrap()));
        std::fs::remove_dir_all(staging).unwrap();
        let _ = std::fs::remove_dir_all(src);
    }

    /// Large enough to be interrupted.
    fn share_large(pair: &Pair) -> (u64, PathBuf) {
        let (id, src) = share(&pair.source, b"");
        let file = std::fs::File::create(src.join("payload.bin")).unwrap();
        file.set_len(4 << 30).unwrap();
        (id, src)
    }

    async fn until_arriving(root: &Path) {
        let start = Instant::now();
        let arriving = || {
            let dir = std::fs::read_dir(root).ok()?.flatten().next()?;
            let file = std::fs::metadata(dir.path().join("payload.bin"));
            Some(file.ok()?.len() > 0)
        };
        while arriving() != Some(true) {
            assert!(start.elapsed() < Duration::from_secs(20));
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn cancelling_ends_the_connection_and_deletes_what_has_arrived() {
        let pair = pair().await;
        let (id, src) = share_large(&pair);
        for question in [Question::Folder(pair.folder()), Question::Skip] {
            let paste = pair.run(id, question);
            let cancel = async {
                until_arriving(&pair.root()).await;
                assert!(!pair.ctx.streams.lock().unwrap().streams.is_empty());
                pair.ctx.transfers.cancel_all_rows();
            };
            let (event, ()) = tokio::join!(paste, cancel);
            // ⌘V can start it again.
            assert!(event.is_none());
            assert_eq!(pair.received(), 0);
            assert!(contents(&pair.folder()).is_empty());
            assert!(pair.ctx.streams.lock().unwrap().streams.is_empty());
            assert!(pair.downloading.lock().unwrap().is_empty());
            let records = pair.records();
            assert_eq!(records.last(), Some(&TestRecord::Cancelled));
            assert!(
                !records
                    .iter()
                    .any(|r| matches!(r, TestRecord::Failed { .. } | TestRecord::Delivered { .. }))
            );
        }
        // Not a failure of the source.
        assert!(pair.source.pending_push.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_lost_connection_leaves_nothing_behind() {
        let pair = pair().await;
        let (id, src) = share_large(&pair);
        let paste = pair.run(id, Question::Folder(pair.folder()));
        let cut = async {
            until_arriving(&pair.root()).await;
            pair.ctx.streams.lock().unwrap().abort(&pair.fingerprint);
        };
        let (event, ()) = tokio::join!(paste, cut);
        assert!(matches!(event, Some(TransferEvent::Failed { .. })));
        assert_eq!(pair.received(), 0);
        assert!(contents(&pair.folder()).is_empty());
        let lost = TestRecord::Failed {
            kind: "connection_lost",
            reason: None,
        };
        assert!(pair.records().contains(&lost));
        let _ = std::fs::remove_dir_all(src);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn downloads_run_side_by_side_and_clean_up_only_after_themselves() {
        let pair = pair().await;
        let (large, large_src) = share_large(&pair);
        let (id, src) = share(&pair.source, b"content");
        let slow = pair.run(large, Question::Folder(pair.folder()));
        let quick = async {
            until_arriving(&pair.root()).await;
            // The second cleans up what the first left, but not the large one.
            for _ in 0..3 {
                assert!(staged(pair.run(id, Question::Skip).await));
                assert!(pair.root().join(format!("{large:016x}")).exists());
            }
            assert_eq!(pair.received(), 3);
            pair.ctx.transfers.cancel_all_rows();
        };
        let (event, ()) = tokio::join!(slow, quick);
        assert!(event.is_none());
        assert_eq!(pair.received(), 2);
        for src in [large_src, src] {
            let _ = std::fs::remove_dir_all(src);
        }
    }

    #[test]
    fn the_program_ends_only_after_transfers_are_cleaned_up() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let pair = runtime.block_on(pair());
        let (id, src) = share_large(&pair);
        // Its own directory, see `staging_root`.
        let root = staging_root().unwrap();
        let transfers = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let armed = pair.armed(id);
        let mut transfer = transfer_with(pair.ctx.clone(), pair.events, Some(transfers));
        transfer.armed = Some(armed);
        transfer.start_download();
        let dir = root.join(format!("{id:016x}"));
        let start = Instant::now();
        while !dir.join("payload.bin").exists() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
        let start = Instant::now();
        // In an async context, like the service.
        runtime.block_on(async move {
            transfer.cancel_transfers();
            drop(transfer);
        });
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(!dir.exists());
        assert!(pair.ctx.streams.lock().unwrap().streams.is_empty());
        let _ = std::fs::remove_dir_all(src);
    }
}

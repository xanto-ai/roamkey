//! 文件拖拽只定向发送给松开鼠标时的对端，既不广播，也不占用普通剪贴板。
use super::*;
use input_event::DragPreview;
use roamkey_proto::{CAP_DRAG_PREVIEW_V1, CAP_FILE_DRAG_V1, ProtoEvent};
use std::{ffi::CString, os::unix::ffi::OsStrExt, path::Path};

#[derive(Debug)]
pub(crate) enum Source {
    Local(Vec<PathBuf>),
    Relay { offer_id: u64, upstream: Upstream },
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
                log::warn!("发送拖拽文件失败，{e}");
            }
        });
        true
    }

    pub(crate) fn receive_drop(
        &self,
        id: u64,
        upstream: Upstream,
        expected: Option<String>,
        local_point: Option<(f64, f64)>,
    ) {
        use core_graphics::{
            event::CGEvent,
            event_source::{CGEventSource, CGEventSourceStateID},
        };
        let Some((x, y)) = local_point.or_else(|| {
            let point = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
                .and_then(CGEvent::new)
                .ok()?
                .location();
            Some((point.x, point.y))
        }) else {
            return;
        };
        let input_epoch = unsafe { mh_input_epoch() };
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            let result = receive(&ctx, id, &upstream, expected, x, y, input_epoch).await;
            if let Err(e) = result {
                log::warn!("文件拖放失败，{e}");
                notify(match e.kind() {
                    io::ErrorKind::Interrupted => "传输期间有新操作或目标窗口变化，已取消文件拖放",
                    io::ErrorKind::PermissionDenied => "没有文件读写或设备传输权限",
                    io::ErrorKind::TimedOut => "文件拖放超时，请检查连接和目标应用",
                    io::ErrorKind::InvalidInput => "请在支持附件的区域松开鼠标",
                    _ => "文件拖放未完成，详情请查看 RoamKey 日志",
                });
            }
        });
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
            archive::write_archive(&paths, out, &mut (), archive::LinkMode::Emit).await?;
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

#[derive(Default)]
pub(crate) struct Preview {
    image: Option<DragPreview>,
    child: Option<tokio::process::Child>,
    refreshed: Option<Instant>,
}

impl Preview {
    pub(crate) fn show(&mut self, image: &DragPreview) {
        if self.image.as_ref() != Some(image) {
            self.hide();
        }
        self.refreshed = Some(Instant::now());
        if self.child.is_none() {
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            // 文件名走匿名管道，不出现在进程列表、剪贴板或临时文件里。
            if let Ok(mut child) = tokio::process::Command::new(exe)
                .args(["--roamkey-native-drop", "--preview"])
                .stdin(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
            {
                let Some(mut pipe) = child.stdin.take() else {
                    return;
                };
                let data = format!(
                    "{}\n{}\n{}",
                    image.count,
                    u8::from(image.folder),
                    image.name
                );
                tokio::spawn(async move {
                    let _ = pipe.write_all(data.as_bytes()).await;
                });
                self.image = Some(image.clone());
                self.child = Some(child);
            }
        }
    }
    pub(crate) fn hide(&mut self) {
        self.child = None;
        self.image = None;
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

unsafe extern "C" {
    fn mh_drag_preview(name: *const libc::c_char, folder: bool, count: u32);
    fn mh_input_epoch() -> u32;
    fn mh_drop_target(x: f64, y: f64, pid: *mut i32, window: *mut i64) -> *mut libc::c_char;
    fn mh_native_drop(path: *const libc::c_char, x: f64, y: f64, pid: i32, window: i64) -> i32;
}

pub(super) enum Target {
    Folder(PathBuf),
    App {
        pid: i32,
        window: i64,
        input_epoch: u32,
    },
}

fn target(x: f64, y: f64, input_epoch: u32) -> io::Result<Target> {
    let mut pid = 0;
    let mut window = 0;
    // 两个输出指针仅在调用期间使用，非空路径是 strdup 的结果。
    let path = unsafe { mh_drop_target(x, y, &mut pid, &mut window) };
    if !path.is_null() {
        let raw = path;
        let path = unsafe { std::ffi::CStr::from_ptr(raw) };
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes()));
        unsafe { libc::free(raw.cast()) };
        if path.is_absolute() && path.is_dir() {
            return Ok(Target::Folder(path));
        }
    }
    if pid > 0 && window > 0 {
        return Ok(Target::App {
            pid,
            window,
            input_epoch,
        });
    }
    Err(io::Error::other("无法确定鼠标所在的目标窗口"))
}

async fn receive(
    ctx: &Arc<Ctx>,
    id: u64,
    upstream: &Upstream,
    expected: Option<String>,
    x: f64,
    y: f64,
    input_epoch: u32,
) -> io::Result<()> {
    let target = tokio::task::spawn_blocking(move || target(x, y, input_epoch)).await??;
    receive_into(ctx, id, upstream, expected, target, x, y).await
}

pub(super) async fn receive_into(
    ctx: &Arc<Ctx>,
    id: u64,
    upstream: &Upstream,
    expected: Option<String>,
    target: Target,
    x: f64,
    y: f64,
) -> io::Result<()> {
    let parent = match &target {
        Target::Folder(path) => path.clone(),
        Target::App { .. } => {
            let path = staging_root()
                .ok_or_else(|| io::Error::other("没有缓存目录"))?
                .with_file_name("drops");
            tokio::fs::create_dir_all(&path).await?;
            let root = path.clone();
            tokio::task::spawn_blocking(move || prune_cache(&root)).await?;
            path
        }
    };
    let staging = tempfile::Builder::new()
        .prefix(".roamkey-")
        .tempdir_in(parent)?;
    let mut stream = open_stream(ctx, upstream, id, REQ_DRAG_FETCH_V1, expected).await?;
    let roots = tokio::time::timeout(
        Duration::from_secs(3600),
        archive::read_drag_archive(&mut stream, staging.path(), None, &mut ()),
    )
    .await??
    .roots;
    if roots.is_empty() {
        return Err(io::Error::other("没有可投递的文件"));
    }
    let count = roots.len();
    match target {
        Target::Folder(dir) => {
            tokio::task::spawn_blocking(move || {
                for path in roots {
                    publish(&path, &dir)?;
                }
                io::Result::Ok(())
            })
            .await??;
        }
        Target::App {
            pid,
            window,
            input_epoch,
        } => {
            let status = tokio::process::Command::new(std::env::current_exe()?)
                .arg("--roamkey-native-drop")
                .arg(staging.path())
                .args([
                    x.to_string(),
                    y.to_string(),
                    pid.to_string(),
                    window.to_string(),
                    input_epoch.to_string(),
                ])
                .kill_on_drop(true)
                .status()
                .await?;
            if status.code() == Some(3) {
                // 应用拒收后只展示本机副本。聊天软件可能已经处理了文件，不自动重发。
                let shown = tokio::process::Command::new("/usr/bin/open")
                    .arg("-R")
                    .args(&roots)
                    .status()
                    .await?;
                if !shown.success() {
                    return Err(io::Error::other("应用拒收文件，无法在访达中显示"));
                }
                let _ = staging.keep();
                log::warn!("应用未确认接收，已在访达中显示 {count} 项");
                notify("应用未确认接收，请检查后从访达拖入文件");
                return Ok(());
            }
            if !status.success() {
                let (kind, reason) = match status.code() {
                    Some(2) => (io::ErrorKind::Interrupted, "新的鼠标按压尚未结束"),
                    Some(4) => (io::ErrorKind::Interrupted, "原落点所在的窗口或目录发生变化"),
                    Some(5) => (io::ErrorKind::TimedOut, "等待应用确认拖放超时"),
                    Some(7) => (
                        io::ErrorKind::InvalidInput,
                        "应用未接收文件且光标已离开落点",
                    ),
                    Some(6) => (
                        io::ErrorKind::Interrupted,
                        "传输期间检测到新的点击、按键或滚动",
                    ),
                    _ => (io::ErrorKind::Other, "无法启动原生文件拖放"),
                };
                return Err(io::Error::new(kind, reason));
            }
            // 浏览器和聊天软件可能在拖放结束后才开始读取文件。
            let _ = staging.keep();
        }
    }
    log::info!("跨屏文件拖放完成，共 {count} 项");
    Ok(())
}

// 拖入应用后留出一天给异步上传。只移除本模块创建的临时目录。
fn prune_cache(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(".roamkey-")
            && entry.file_type().is_ok_and(|ty| ty.is_dir())
            && entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > Duration::from_secs(86400))
        {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// 使用原子排他重命名，避免同名文件被覆盖，包括两个同时到达的拖拽。
fn publish(path: &Path, dir: &Path) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("无效文件名"))?;
    let src = CString::new(path.as_os_str().as_bytes())?;
    for index in 0..1000 {
        let dest = if index == 0 {
            dir.join(name)
        } else {
            let mut base = path.file_stem().unwrap_or(name).to_os_string();
            base.push(format!(" ({index})"));
            if let Some(ext) = path.extension() {
                base.push(".");
                base.push(ext);
            }
            dir.join(base)
        };
        let to = CString::new(dest.as_os_str().as_bytes())?;
        // 源目录和落点在同一卷上，两个 C 字符串在系统调用期间有效。
        if unsafe { libc::renamex_np(src.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } == 0 {
            return Ok(());
        }
        let err = io::Error::last_os_error();
        if err.kind() != io::ErrorKind::AlreadyExists {
            return Err(err);
        }
    }
    Err(io::Error::other("同名文件过多"))
}

/// AppKit 拖拽会话需要独立的主线程事件循环，不能占用守护进程的 Tokio 线程。
pub fn native_drop() -> i32 {
    let mut args = std::env::args_os().skip(2);
    let Some(dir) = args.next().map(PathBuf::from) else {
        return 1;
    };
    if dir == Path::new("--preview") {
        use std::io::Read;
        let mut data = String::new();
        if std::io::stdin()
            .take(1050)
            .read_to_string(&mut data)
            .is_err()
        {
            return 1;
        }
        let mut lines = data.splitn(3, '\n');
        let image = DragPreview {
            count: lines.next().and_then(|s| s.parse().ok()).unwrap_or(0),
            folder: lines.next() == Some("1"),
            name: lines.next().unwrap_or_default().into(),
        };
        if !image.valid() {
            return 1;
        }
        let Ok(name) = CString::new(image.name) else {
            return 1;
        };
        unsafe { mh_drag_preview(name.as_ptr(), image.folder, image.count) };
        return 0;
    }
    if staging_root()
        .is_none_or(|root| dir.parent() != Some(root.with_file_name("drops").as_path()))
    {
        return 1;
    }
    let Ok(path) = CString::new(dir.as_os_str().as_bytes()) else {
        return 1;
    };
    let mut value = || args.next().and_then(|a| a.into_string().ok());
    let (Some(x), Some(y), Some(pid), Some(window)) = (
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
        value().and_then(|v| v.parse().ok()),
    ) else {
        return 1;
    };
    if let Some(epoch) = value() {
        if epoch.parse::<u32>().ok() != Some(unsafe { mh_input_epoch() }) {
            return 6;
        }
    }
    unsafe { mh_native_drop(path.as_ptr(), x, y, pid, window) }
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
    #[test]
    fn publish_never_overwrites_existing_files_or_folders() {
        let root = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir_in(root.path()).unwrap();
        let dest = root.path().join("报告.txt");
        std::fs::write(&dest, b"old").unwrap();
        for n in 1..=2 {
            let src = stage.path().join("报告.txt");
            std::fs::write(&src, [n]).unwrap();
            publish(&src, root.path()).unwrap();
            assert_eq!(
                std::fs::read(root.path().join(format!("报告 ({n}).txt"))).unwrap(),
                [n]
            );
        }
        assert_eq!(std::fs::read(dest).unwrap(), b"old");
        std::fs::create_dir(root.path().join("资料")).unwrap();
        let src = stage.path().join("资料");
        std::fs::create_dir(&src).unwrap();
        publish(&src, root.path()).unwrap();
        assert!(root.path().join("资料 (1)").is_dir());
    }
}

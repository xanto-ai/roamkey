//! Keeps a daemon from outliving the login session it belongs to.
//!
//! When WindowServer restarts (the screen turns black and the login window
//! appears, without a reboot) macOS ends the frontend, but not its daemon. The
//! daemon goes on running with a connection to a WindowServer that is gone: it
//! answers the host, yet cannot place the cursor or use the clipboard ever
//! again. A frontend started after the next login found it, took it for a
//! healthy one and used it, so neither quitting RoamKey nor installing a new
//! version replaced it.

use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{env, process, thread};

use crate::update::install::GUI_PID_VARIABLE;

const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// Time to release the keys and close the connections.
const EXIT_TIMEOUT: Duration = Duration::from_secs(5);

/// End this daemon, in the orderly way, once the frontend that started it is
/// gone. Does nothing for a daemon that was started on its own.
pub fn end_with_frontend() {
    let Some(frontend) = env::var(GUI_PID_VARIABLE)
        .ok()
        .and_then(|pid| pid.parse::<u32>().ok())
    else {
        return;
    };
    tokio::spawn(async move {
        while std::os::unix::process::parent_id() == frontend {
            tokio::time::sleep(POLL_INTERVAL).await;
        }
        log::warn!("the RoamKey app that started this daemon is gone; ending as well");
        unsafe { libc::raise(libc::SIGINT) };
        tokio::time::sleep(EXIT_TIMEOUT).await;
        log::error!("the daemon did not end in time; exiting");
        process::exit(1);
    });
}

/// End this daemon because its connection to WindowServer is gone, which only a
/// new process can repair. The status makes a frontend that still runs start
/// another daemon.
pub(crate) fn exit_without_window_server() -> ! {
    log::error!("macOS ended the login session this daemon belongs to; exiting");
    process::exit(1);
}

/// End a daemon whose frontend is gone, before starting a new one. Also covers
/// daemons of versions that do not have [`end_with_frontend`] yet.
pub fn end_abandoned_daemon() {
    let Ok(socket) = roamkey_ipc::default_socket_path() else {
        return;
    };
    let Some(pid) = listening_process(&socket) else {
        return;
    };
    if !is_abandoned(pid) {
        return;
    }
    log::warn!("ending daemon {pid}, whose RoamKey app is gone");
    if !end_process(pid, EXIT_TIMEOUT) {
        log::error!("daemon {pid} is still running");
    }
}

/// The process that accepts connections on `socket`.
fn listening_process(socket: &Path) -> Option<libc::pid_t> {
    let stream = UnixStream::connect(socket).ok()?;
    let mut pid: libc::pid_t = 0;
    let mut size = size_of::<libc::pid_t>() as libc::socklen_t;
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&raw mut pid).cast(),
            &mut size,
        )
    };
    (result == 0 && pid > 0).then_some(pid)
}

/// Whether a frontend started `pid` and is gone. launchd (1) adopts such a
/// process, but it stays in the process group of its frontend. A daemon that
/// launchd or a shell started leads a group of its own and is left alone.
fn is_abandoned(pid: libc::pid_t) -> bool {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    let read =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size) };
    read == size && info.pbi_ppid == 1 && info.pbi_pgid != info.pbi_pid
}

/// Ask `pid` to end, then force it. Returns whether it is gone.
fn end_process(pid: libc::pid_t, timeout: Duration) -> bool {
    for signal in [libc::SIGINT, libc::SIGKILL] {
        if unsafe { libc::kill(pid, signal) } != 0 {
            return !is_running(pid);
        }
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if !is_running(pid) {
                return true;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
    false
}

fn is_running(pid: libc::pid_t) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    /// A process whose parent has ended, as after a WindowServer restart.
    /// `before` runs in the shell that starts it.
    fn orphan(before: &str) -> libc::pid_t {
        let script = format!("{before} sleep 60 >/dev/null 2>&1 & echo $!");
        let output = Command::new("/bin/sh")
            .args(["-c", &script])
            .process_group(0)
            .stderr(Stdio::null())
            .output()
            .unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    }

    #[test]
    fn a_daemon_without_its_frontend_is_ended() {
        let pid = orphan("");
        assert!(is_abandoned(pid));
        // A background job of `sh` ignores SIGINT, so this covers the force.
        assert!(end_process(pid, Duration::from_millis(300)));
        assert!(!is_running(pid));
    }

    #[test]
    fn a_daemon_that_was_started_on_its_own_is_left_alone() {
        // `set -m` gives the job a process group of its own, like launchd.
        let pid = orphan("set -m;");
        assert!(!is_abandoned(pid));
        end_process(pid, Duration::from_millis(300));
    }

    #[test]
    fn a_daemon_with_its_frontend_is_left_alone() {
        let mut child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        assert!(!is_abandoned(child.id() as libc::pid_t));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(!is_abandoned(process::id() as libc::pid_t));
    }

    #[test]
    fn the_listening_process_is_found_by_its_socket() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        assert_eq!(listening_process(&socket), None);
        let listener = UnixListener::bind(&socket).unwrap();
        assert_eq!(
            listening_process(&socket),
            Some(process::id() as libc::pid_t)
        );
        drop(listener);
        assert_eq!(listening_process(&socket), None, "a socket left behind");
    }
}

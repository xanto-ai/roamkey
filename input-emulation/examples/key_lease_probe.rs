//! Manual on-device check of the key lease against the real macOS backend.
//!
//! This injects F20 into the current desktop (press only, never a forwarded
//! release). Build it into a target directory of your own, never the
//! repository's `target/`, then run the binary with one phase per run:
//!
//! ```sh
//! CARGO_TARGET_DIR=<own dir> cargo build -p roamkey-input-emulation --example key_lease_probe
//! <own dir>/debug/examples/key_lease_probe <phase>
//! ```
//!
//! Phases:
//! - `legacy`: lease off; press, wait 2000 ms, destroy (expect 1 down plus
//!   unlimited repeats).
//! - `tap-lost-release`: lease on; press, never renew, run expiry for 2500 ms
//!   (expect 1 down and 1 up at about 1000 ms).
//! - `hold-then-stall`: lease on; press, renew every 50 ms for 2000 ms, stall
//!   1500 ms, renew again for 1000 ms (expect repeat, an up about 1000 ms
//!   after the last renewal, i.e. about 950 ms into the stall, then a fresh
//!   down about 150 ms after renewals resume, once the lease is confirmed
//!   again, and repeat after the system delay).
//!
//! Exit-release subcommands (separate from the phases above; they never use
//! the 300 ms wait described at the end of this comment):
//! - `exit-release [--settle-ms N] [--idle-wait-ms M]`: waits until keyboard
//!   and mouse have been idle for 2000 ms with no modifier held (giving up
//!   without injecting after M ms, default 10000, exit code 4), refuses if
//!   F20 is already down (exit code 5), then presses F20 through the real
//!   backend, holds it 200 ms, calls `terminate` (the emulation releases F20
//!   itself), sleeps N ms (default 0) and calls `std::process::exit(0)` at
//!   once.
//! - `f20-state`: injects nothing; prints whether the system considers F20
//!   down (combined session key state). Exit code 0 = up, 3 = still down.
//! - `f20-release`: posts one F20 release directly, waits 300 ms, exits.
//!
//! Before running: the frontmost app must not be a terminal, remote desktop
//! or virtual machine (they would forward or act on F20), and nobody may be
//! typing or holding a modifier at the time.
//!
//! Requires Accessibility and input-control permission already granted; it
//! only checks them and never triggers a system prompt. Reads and writes no
//! files and uses no network. The clipboard sink is disabled for the run.
//!
//! Ctrl-C, SIGTERM and SIGHUP end the phase early and still go through
//! `destroy` + `terminate`, which release F20 and stop its repeat task.
//! SIGKILL or a panic skips that: the repeat stops with the process, but the
//! system may keep F20 down; a full `tap-lost-release` run releases it again.
//! After `terminate` it waits 300 ms before exiting: an event posted right
//! before the process exits may never reach the system.

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("key_lease_probe only runs on macOS; nothing to do");
}

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    probe::main()
}

#[cfg(target_os = "macos")]
mod probe {
    use std::ffi::c_void;
    use std::process::ExitCode;
    use std::time::Duration;

    use input_event::{Event, KeyboardEvent, scancode::Linux};
    use roamkey_input_emulation::{Backend, EmulationError, EmulationHandle, InputEmulation};
    use tokio::signal::unix::{SignalKind, signal};
    use tokio::time::{Instant, sleep, sleep_until};

    /// evdev code of F20. The macOS backend maps it with
    /// `KeyMap::from_key_mapping(KeyMapping::Evdev(190))` to mac key code
    /// 0x5A (kVK_F20): keycode_macro-1.0.0 `keycode_converter_data.inc`
    /// line 278, `USB_KEYMAP(0x07006f, 0x00be, 0x00c6, 0x006b, 0x005a, "F20",
    /// F20)` with columns (usb, evdev, xkb, win, mac).
    const F20_EVDEV: u32 = 190;
    const _: () = assert!(Linux::KeyF20 as u32 == F20_EVDEV);

    const HANDLE: EmulationHandle = 1;
    const RENEW_EVERY: Duration = Duration::from_millis(50);
    /// Expiry polling interval when `expire_key_leases` reports nothing pending.
    const IDLE_EXPIRY_POLL: Duration = Duration::from_millis(50);
    /// Wait after `terminate` before exiting: an event just posted (the final
    /// F20 release) may be lost when the process exits immediately.
    const EXIT_SETTLE: Duration = Duration::from_millis(300);

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPreflightPostEventAccess() -> bool;
    }

    /// mac key code of F20 (kVK_F20), see [`F20_EVDEV`].
    const F20_MAC: u16 = 0x5A;
    /// `kCGEventSourceStateCombinedSessionState`.
    const STATE_COMBINED_SESSION: i32 = 0;
    /// `kCGEventSourceStateHIDSystemState`: physical input only.
    const STATE_HID_SYSTEM: i32 = 1;
    /// `kCGAnyInputEventType`.
    const ANY_INPUT_EVENT: u32 = !0;
    /// `kCGHIDEventTap`.
    const HID_EVENT_TAP: u32 = 0;
    /// Shift, Control, Option, Command (`kCGEventFlagMask*`); Caps Lock is
    /// a lock, not a held key.
    const HELD_MODIFIER_FLAGS: u64 = 0x0002_0000 | 0x0004_0000 | 0x0008_0000 | 0x0010_0000;
    /// How long keyboard and mouse must have been idle before `exit-release`.
    const IDLE_REQUIRED: Duration = Duration::from_millis(2000);
    const IDLE_POLL: Duration = Duration::from_millis(100);
    const DEFAULT_IDLE_WAIT: Duration = Duration::from_millis(10_000);
    const EXIT_RELEASE_HOLD: Duration = Duration::from_millis(200);
    const F20_RELEASE_SETTLE: Duration = Duration::from_millis(300);

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceKeyState(state_id: i32, key: u16) -> bool;
        fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
        fn CGEventSourceFlagsState(state_id: i32) -> u64;
        fn CGEventCreateKeyboardEvent(
            source: *const c_void,
            key: u16,
            key_down: bool,
        ) -> *mut c_void;
        fn CGEventPost(tap: u32, event: *mut c_void);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const c_void);
    }

    #[derive(Clone, Copy, Debug)]
    enum Phase {
        Legacy,
        TapLostRelease,
        HoldThenStall,
    }

    impl Phase {
        fn parse(arg: &str) -> Option<Self> {
            match arg {
                "legacy" => Some(Self::Legacy),
                "tap-lost-release" => Some(Self::TapLostRelease),
                "hold-then-stall" => Some(Self::HoldThenStall),
                _ => None,
            }
        }
    }

    struct Probe {
        emu: InputEmulation,
        start: std::time::Instant,
    }

    impl Probe {
        fn say(&self, msg: &str) {
            say(self.start, msg);
        }

        async fn settle(&self) {
            self.say(&format!("settle {} ms", EXIT_SETTLE.as_millis()));
            sleep(EXIT_SETTLE).await;
        }

        async fn press_f20(&mut self) -> Result<(), EmulationError> {
            self.say("consume F20 down");
            let event = Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: F20_EVDEV,
                state: 1,
            });
            self.emu.consume(event, HANDLE).await
        }

        async fn expire(&mut self) -> Result<Instant, EmulationError> {
            let next = self.emu.expire_key_leases().await?;
            let now = Instant::now();
            Ok(match next {
                Some(at) => {
                    let at = Instant::from_std(at);
                    self.say(&format!(
                        "expire_key_leases -> next in {} ms",
                        at.saturating_duration_since(now).as_millis()
                    ));
                    at
                }
                None => {
                    self.say("expire_key_leases -> none pending");
                    now + IDLE_EXPIRY_POLL
                }
            })
        }

        /// Run expiry on schedule for `span`, renewing F20 every 50 ms when
        /// `renew` is set.
        async fn run_for(&mut self, span: Duration, renew: bool) -> Result<(), EmulationError> {
            let until = Instant::now() + span;
            let mut next_expire = Instant::now();
            let mut next_renew = renew.then(Instant::now);
            loop {
                let wake = next_renew.map_or(next_expire, |r| r.min(next_expire));
                if wake >= until {
                    sleep_until(until).await;
                    return Ok(());
                }
                sleep_until(wake).await;
                if let Some(at) = next_renew.filter(|at| *at <= Instant::now()) {
                    self.say("renew_key_lease [F20]");
                    self.emu.renew_key_lease(HANDLE, &[F20_EVDEV]).await?;
                    next_renew = Some(at + RENEW_EVERY);
                }
                if next_expire <= Instant::now() {
                    next_expire = self.expire().await?;
                }
            }
        }

        async fn run(&mut self, phase: Phase) -> Result<(), EmulationError> {
            match phase {
                Phase::Legacy => {
                    self.say("lease off");
                    self.press_f20().await?;
                    sleep(Duration::from_millis(2000)).await;
                }
                Phase::TapLostRelease => {
                    self.say("set_key_lease on");
                    self.emu.set_key_lease(HANDLE, true);
                    self.press_f20().await?;
                    self.say("no renewal, no release for 2500 ms");
                    self.run_for(Duration::from_millis(2500), false).await?;
                }
                Phase::HoldThenStall => {
                    self.say("set_key_lease on");
                    self.emu.set_key_lease(HANDLE, true);
                    self.press_f20().await?;
                    self.say("hold: renewing for 2000 ms");
                    self.run_for(Duration::from_millis(2000), true).await?;
                    self.say("stall: no renewal for 1500 ms");
                    self.run_for(Duration::from_millis(1500), false).await?;
                    self.say("resume: renewing for 1000 ms");
                    self.run_for(Duration::from_millis(1000), true).await?;
                }
            }
            Ok(())
        }
    }

    fn say(start: std::time::Instant, msg: &str) {
        println!("{:>6} ms  {msg}", start.elapsed().as_millis());
    }

    fn usage() -> ExitCode {
        eprintln!(
            "usage: <own target dir>/debug/examples/key_lease_probe \
             <legacy|tap-lost-release|hold-then-stall|f20-state|f20-release>\n\
             \x20      <own target dir>/debug/examples/key_lease_probe \
             exit-release [--settle-ms N] [--idle-wait-ms M]"
        );
        ExitCode::from(2)
    }

    /// Read-only checks. Preflighting input control without Accessibility
    /// can queue a prompt, so it is only asked afterwards.
    fn permissions_granted() -> bool {
        if !unsafe { AXIsProcessTrusted() } {
            eprintln!("Accessibility permission not granted for this process; not injecting");
            return false;
        }
        if !unsafe { CGPreflightPostEventAccess() } {
            eprintln!("input-control (post event) permission not granted; not injecting");
            return false;
        }
        true
    }

    fn f20_down() -> bool {
        unsafe { CGEventSourceKeyState(STATE_COMBINED_SESSION, F20_MAC) }
    }

    fn new_runtime() -> Option<tokio::runtime::Runtime> {
        match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => Some(rt),
            Err(e) => {
                eprintln!("cannot start runtime: {e}");
                None
            }
        }
    }

    fn f20_state() -> ExitCode {
        if f20_down() {
            println!("F20 down");
            ExitCode::from(3)
        } else {
            println!("F20 up");
            ExitCode::SUCCESS
        }
    }

    fn f20_release() -> ExitCode {
        if !permissions_granted() {
            return ExitCode::from(3);
        }
        let event = unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), F20_MAC, false) };
        if event.is_null() {
            eprintln!("cannot create F20 release");
            return ExitCode::FAILURE;
        }
        unsafe {
            CGEventPost(HID_EVENT_TAP, event);
            CFRelease(event);
        }
        println!(
            "posted F20 up, waiting {} ms",
            F20_RELEASE_SETTLE.as_millis()
        );
        std::thread::sleep(F20_RELEASE_SETTLE);
        ExitCode::SUCCESS
    }

    /// `(settle, idle_wait)` from `exit-release`'s options.
    fn parse_exit_release(args: &[String]) -> Option<(Duration, Duration)> {
        let mut settle = Duration::ZERO;
        let mut idle_wait = DEFAULT_IDLE_WAIT;
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let ms = Duration::from_millis(args.next()?.parse().ok()?);
            match flag.as_str() {
                "--settle-ms" => settle = ms,
                "--idle-wait-ms" => idle_wait = ms,
                _ => return None,
            }
        }
        Some((settle, idle_wait))
    }

    /// Waits until keyboard and mouse have been idle for [`IDLE_REQUIRED`]
    /// with no modifier held; `false` if that did not happen within `limit`.
    async fn wait_until_idle(start: std::time::Instant, limit: Duration) -> bool {
        let give_up = Instant::now() + limit;
        loop {
            let idle = unsafe {
                CGEventSourceSecondsSinceLastEventType(STATE_HID_SYSTEM, ANY_INPUT_EVENT)
            };
            let modifiers = unsafe { CGEventSourceFlagsState(STATE_HID_SYSTEM) };
            if idle >= IDLE_REQUIRED.as_secs_f64() && modifiers & HELD_MODIFIER_FLAGS == 0 {
                say(
                    start,
                    &format!("input idle for {idle:.1} s, no modifier held"),
                );
                return true;
            }
            if Instant::now() >= give_up {
                say(
                    start,
                    &format!(
                        "input not idle within {} ms (idle {idle:.1} s, modifiers held: {})",
                        limit.as_millis(),
                        modifiers & HELD_MODIFIER_FLAGS != 0
                    ),
                );
                return false;
            }
            sleep(IDLE_POLL).await;
        }
    }

    /// Press F20, hold it, let `terminate` release it, then exit right away
    /// after `settle`. Never returns through [`EXIT_SETTLE`].
    fn exit_release(start: std::time::Instant, settle: Duration, idle_wait: Duration) -> ExitCode {
        if !permissions_granted() {
            return ExitCode::from(3);
        }
        std::env::set_var("ROAMKEY_NO_CLIPBOARD", "1");
        let Some(runtime) = new_runtime() else {
            return ExitCode::FAILURE;
        };
        let local = tokio::task::LocalSet::new();
        local.block_on(&runtime, async move {
            say(
                start,
                &format!(
                    "exit-release: settle {} ms, idle wait up to {} ms",
                    settle.as_millis(),
                    idle_wait.as_millis()
                ),
            );
            if !wait_until_idle(start, idle_wait).await {
                say(start, "not injecting");
                return ExitCode::from(4);
            }
            if f20_down() {
                say(
                    start,
                    "F20 already down before the run; run f20-release first",
                );
                return ExitCode::from(5);
            }
            let mut emu = match InputEmulation::new(Some(Backend::MacOs)).await {
                Ok(emu) => emu,
                Err(e) => {
                    say(start, &format!("cannot create macOS backend: {e}"));
                    return ExitCode::FAILURE;
                }
            };
            emu.create(HANDLE).await;
            say(start, "create");
            say(start, "consume F20 down");
            let event = Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: F20_EVDEV,
                state: 1,
            });
            if let Err(e) = emu.consume(event, HANDLE).await {
                say(start, &format!("press failed: {e}"));
            } else {
                say(start, &format!("hold {} ms", EXIT_RELEASE_HOLD.as_millis()));
                tokio::select! {
                    _ = sleep(EXIT_RELEASE_HOLD) => {}
                    _ = tokio::signal::ctrl_c() => say(start, "interrupted (Ctrl-C)"),
                }
            }
            say(start, "terminate");
            emu.terminate().await;
            say(
                start,
                &format!("terminate returned; sleep {} ms", settle.as_millis()),
            );
            sleep(settle).await;
            say(start, "exit");
            std::process::exit(0)
        })
    }

    pub(super) fn main() -> ExitCode {
        let start = std::time::Instant::now();
        let args: Vec<String> = std::env::args().skip(1).collect();
        match args.first().map(String::as_str) {
            Some("exit-release") => {
                let Some((settle, idle_wait)) = parse_exit_release(&args[1..]) else {
                    return usage();
                };
                return exit_release(start, settle, idle_wait);
            }
            Some("f20-state") if args.len() == 1 => return f20_state(),
            Some("f20-release") if args.len() == 1 => return f20_release(),
            _ => {}
        }
        let [arg] = args.as_slice() else {
            return usage();
        };
        let Some(phase) = Phase::parse(arg) else {
            return usage();
        };

        if !permissions_granted() {
            return ExitCode::from(3);
        }
        // Keep the backend away from the system pasteboard for this run.
        std::env::set_var("ROAMKEY_NO_CLIPBOARD", "1");

        let Some(runtime) = new_runtime() else {
            return ExitCode::FAILURE;
        };
        let local = tokio::task::LocalSet::new();
        local.block_on(&runtime, async move {
            say(start, &format!("phase {phase:?}"));
            let emu = match InputEmulation::new(Some(Backend::MacOs)).await {
                Ok(emu) => emu,
                Err(e) => {
                    say(start, &format!("cannot create macOS backend: {e}"));
                    return ExitCode::FAILURE;
                }
            };
            let mut probe = Probe { emu, start };
            probe.emu.create(HANDLE).await;
            probe.say("create");

            let (mut sigterm, mut sighup) = match (
                signal(SignalKind::terminate()),
                signal(SignalKind::hangup()),
            ) {
                (Ok(term), Ok(hup)) => (term, hup),
                (Err(e), _) | (_, Err(e)) => {
                    probe.say(&format!("cannot watch signals: {e}"));
                    probe.emu.destroy(HANDLE).await;
                    probe.emu.terminate().await;
                    probe.settle().await;
                    return ExitCode::FAILURE;
                }
            };
            let result = tokio::select! {
                r = probe.run(phase) => r.map_err(|e| e.to_string()),
                _ = tokio::signal::ctrl_c() => Err("interrupted (Ctrl-C)".to_string()),
                _ = sigterm.recv() => Err("interrupted (SIGTERM)".to_string()),
                _ = sighup.recv() => Err("interrupted (SIGHUP)".to_string()),
            };

            // Reached on success, on errors and on Ctrl-C/SIGTERM/SIGHUP (not
            // on SIGKILL or a panic): releases F20 and ends its repeat task.
            probe.say("destroy");
            probe.emu.destroy(HANDLE).await;
            probe.say("terminate");
            probe.emu.terminate().await;
            probe.settle().await;
            match result {
                Ok(()) => {
                    probe.say("done");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    probe.say(&format!("failed: {e}"));
                    ExitCode::FAILURE
                }
            }
        })
    }
}

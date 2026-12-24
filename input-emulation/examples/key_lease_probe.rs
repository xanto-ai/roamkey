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
             <legacy|tap-lost-release|hold-then-stall>"
        );
        ExitCode::from(2)
    }

    pub(super) fn main() -> ExitCode {
        let start = std::time::Instant::now();
        let mut args = std::env::args().skip(1);
        let (Some(arg), None) = (args.next(), args.next()) else {
            return usage();
        };
        let Some(phase) = Phase::parse(&arg) else {
            return usage();
        };

        // Read-only checks first. Preflighting input control without
        // Accessibility can queue a prompt, so it is only asked afterwards.
        if !unsafe { AXIsProcessTrusted() } {
            eprintln!("Accessibility permission not granted for this process; not injecting");
            return ExitCode::from(3);
        }
        if !unsafe { CGPreflightPostEventAccess() } {
            eprintln!("input-control (post event) permission not granted; not injecting");
            return ExitCode::from(3);
        }
        // Keep the backend away from the system pasteboard for this run.
        std::env::set_var("ROAMKEY_NO_CLIPBOARD", "1");

        let runtime = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("cannot start runtime: {e}");
                return ExitCode::FAILURE;
            }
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

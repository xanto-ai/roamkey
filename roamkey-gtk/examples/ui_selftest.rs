//! Drives the real widgets of the main and settings windows by code and
//! checks the requests and signals that come out.
//!
//! Nothing is shown and no daemon exists: the windows are built offscreen
//! with fake data (`sample-*`, 192.0.2.x) and the settings window's daemon
//! connection is a Unix socket served by this program inside a private
//! temporary `HOME`. Requests are read back from that socket and compared
//! with the expected ones.
//!
//! Run: `cargo run -p roamkey-gtk --example ui_selftest [-- --only GROUP]`.
//! The groups are `requests` (what the controls send) and `switch` (changing
//! the language while windows are open). Prints one line per check and a
//! final `SUMMARY pass=N fail=M`; the exit code is non-zero when anything
//! failed. Cut off or overlapping texts are the business of
//! `ui_snapshot -- --check-layout`.

#[cfg(not(unix))]
fn main() {
    println!("ui_selftest needs a Unix socket; skipped on this platform");
}

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    selftest::run()
}

#[cfg(unix)]
mod selftest {
    use std::{
        cell::{Cell, RefCell},
        io::{BufRead, BufReader},
        net::{IpAddr, Ipv4Addr},
        os::unix::net::{UnixListener, UnixStream},
        path::PathBuf,
        process::ExitCode,
        rc::Rc,
        time::{Duration, Instant},
    };

    use adw::prelude::*;
    use glib::translate::IntoGlib;
    use gtk::{gdk, gdk_pixbuf, gio, glib, graphene};
    use roamkey_gtk::{
        BuildInfo, dev_snapshot,
        dev_snapshot::{ArrangementCanvas, DeviceTile, MainWindow, PendingCard},
    };
    use roamkey_ipc::arrangement::{Arrangement, Cell as GridCell, DropTarget};
    use roamkey_ipc::picture::Picture;
    use roamkey_ipc::thumb::{THUMB_BYTES, Thumb};
    use roamkey_ipc::update::{
        ComputerStage, UpdateCheck, UpdateComputer, UpdateError, UpdateLead, UpdateOffer,
        UpdatePhase, UpdatePlan, UpdateRun, UpdateSupport, UpdateView,
    };
    use roamkey_ipc::{
        ClientConfig, ClientState, DeviceOs, DeviceStatus, DeviceTile as GroupTile, FrontendEvent,
        FrontendRequest, HostInfo, JoinPrompt, LocalIdentity, OwnerInfo, OwnerStatus, Position,
        Role, TakeOverBlock, TakeOverFailure, TakeOverStatus,
    };
    use serde_json::Value;

    const FP_LOCAL: &str = "sample-fp-local";
    const FP_OFFICE: &str = "sample-fp-office";
    const FP_STRANGER: &str = "sample-fp-stranger";
    const FP_PC: &str = "sample-fp-pc";
    const FP_MAC: &str = "sample-fp-mac";
    const FP_LAPTOP: &str = "sample-fp-laptop";

    fn net(last: u8) -> Option<IpAddr> {
        Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)))
    }

    // ---- Result bookkeeping ----

    struct Report {
        pass: u32,
        fail: u32,
    }

    impl Report {
        fn check(&mut self, name: &str, result: Result<(), String>) {
            match result {
                Ok(()) => {
                    self.pass += 1;
                    println!("PASS {name}");
                }
                Err(detail) => {
                    self.fail += 1;
                    println!("FAIL {name}: {detail}");
                }
            }
        }
    }

    fn expect(what: &str, ok: bool, detail: impl FnOnce() -> String) -> Result<(), String> {
        if ok {
            Ok(())
        } else {
            Err(format!("{what}: {}", detail()))
        }
    }

    // ---- Daemon stand-in ----

    /// The daemon's end of the settings window's connection.
    struct Daemon {
        lines: BufReader<UnixStream>,
    }

    impl Daemon {
        /// The next request line, or `None` if nothing arrives in time.
        fn next_request(&mut self) -> Result<Option<Value>, String> {
            let mut line = String::new();
            match self.lines.read_line(&mut line) {
                Ok(0) => Err("connection closed".into()),
                Ok(_) => serde_json::from_str(&line)
                    .map(Some)
                    .map_err(|e| format!("bad request line {line:?}: {e}")),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    Ok(None)
                }
                Err(e) => Err(format!("read error: {e}")),
            }
        }

        /// Run `action`; exactly `expected` must come out of the window.
        fn requests(
            &mut self,
            action: impl FnOnce(),
            expected: Option<FrontendRequest>,
        ) -> Result<(), String> {
            // Anything left over from an earlier step would be a bug there.
            if let Some(stale) = self.next_request()? {
                return Err(format!("unexpected earlier request {stale}"));
            }
            action();
            let got = self.next_request()?;
            let want = expected.map(|r| serde_json::to_value(r).expect("serialize"));
            match (got, want) {
                (None, None) => Ok(()),
                (Some(got), Some(want)) if got == want => Ok(()),
                (got, want) => Err(format!("sent {got:?}, expected {want:?}")),
            }
        }
    }

    // ---- Widget lookup ----

    fn descendants(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Widget> {
        let mut out = Vec::new();
        let mut stack = vec![root.as_ref().clone()];
        while let Some(widget) = stack.pop() {
            let mut children = Vec::new();
            let mut child = widget.first_child();
            while let Some(c) = child {
                child = c.next_sibling();
                children.push(c);
            }
            out.push(widget);
            stack.extend(children.into_iter().rev());
        }
        out
    }

    fn label_text(widget: &gtk::Widget) -> Option<String> {
        widget
            .downcast_ref::<gtk::Label>()
            .map(|l| l.text().to_string())
    }

    fn buttons_labelled(root: &impl IsA<gtk::Widget>, text: &str) -> Vec<gtk::Button> {
        descendants(root)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .filter(|b| {
                b.label().is_some_and(|l| l == text)
                    || b.child()
                        .and_then(|c| label_text(&c))
                        .is_some_and(|l| l == text)
            })
            .collect()
    }

    fn button_labelled(root: &impl IsA<gtk::Widget>, text: &str) -> Result<gtk::Button, String> {
        let mut found = buttons_labelled(root, text);
        match found.len() {
            1 => Ok(found.remove(0)),
            n => Err(format!("expected one button {text:?}, found {n}")),
        }
    }

    fn settings_button(window: &MainWindow) -> Result<gtk::Button, String> {
        descendants(window)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.tooltip_text().is_some_and(|t| t == "Settings"))
            .ok_or_else(|| "no button with the tooltip \"Settings\"".into())
    }

    /// The device tile that shows `name`.
    fn tile_named(root: &impl IsA<gtk::Widget>, name: &str) -> Result<gtk::Widget, String> {
        descendants(root)
            .into_iter()
            .filter(|w| w.type_().name() == "RoamKeyDeviceTile")
            .find(|tile| {
                descendants(tile)
                    .iter()
                    .any(|w| label_text(w).is_some_and(|t| t == name))
            })
            .ok_or_else(|| format!("no tile showing {name:?}"))
    }

    /// `(label, action, target)` of every item of the tile's popup menu.
    fn menu_items(tile: &gtk::Widget) -> Vec<(String, String, Option<glib::Variant>)> {
        fn walk(model: &gio::MenuModel, out: &mut Vec<(String, String, Option<glib::Variant>)>) {
            for i in 0..model.n_items() {
                if let Some(section) = model.item_link(i, "section") {
                    walk(&section, out);
                    continue;
                }
                let label = model
                    .item_attribute_value(i, "label", None)
                    .and_then(|v| v.str().map(str::to_owned))
                    .unwrap_or_default();
                let action = model
                    .item_attribute_value(i, "action", None)
                    .and_then(|v| v.str().map(str::to_owned))
                    .unwrap_or_default();
                out.push((label, action, model.item_attribute_value(i, "target", None)));
            }
        }
        let mut out = Vec::new();
        for w in descendants(tile) {
            if let Some(menu) = w.downcast_ref::<gtk::PopoverMenu>() {
                if let Some(model) = menu.menu_model() {
                    walk(&model, &mut out);
                }
            }
        }
        out
    }

    fn visible_page(window: &MainWindow) -> Option<String> {
        descendants(window)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Stack>().ok())
            .find(|s| s.child_by_name("home").is_some() && s.child_by_name("host").is_some())
            .and_then(|s| s.visible_child_name().map(|n| n.to_string()))
    }

    // ---- Fake daemon data ----

    fn event_identity() -> FrontendEvent {
        FrontendEvent::LocalIdentity(LocalIdentity {
            name: "sample-this-computer".into(),
            address: net(10),
            fingerprint: FP_LOCAL.into(),
            os: DeviceOs::Macos,
            wallpaper: None,
        })
    }

    fn host_info(fingerprint: &str, name: &str, last: u8) -> HostInfo {
        HostInfo {
            fingerprint: fingerprint.into(),
            name: name.into(),
            address: net(last),
            os: Some(DeviceOs::Macos),
        }
    }

    fn owner() -> OwnerInfo {
        OwnerInfo {
            fingerprint: FP_OFFICE.into(),
            name: "sample-office-imac".into(),
            address: net(21),
            status: OwnerStatus::Connected,
        }
    }

    fn tile(handle: u64, fingerprint: &str, name: &str, cell: (i32, i32)) -> GroupTile {
        GroupTile {
            key: fingerprint.into(),
            handle: Some(handle),
            fingerprint: Some(fingerprint.into()),
            name: name.into(),
            os: Some(DeviceOs::Windows),
            address: net(30 + handle as u8),
            status: DeviceStatus::Connected,
            cell: Some(GridCell::new(cell.0, cell.1)),
            wallpaper: None,
            reachable: true,
            group: true,
        }
    }

    // ---- Windows ----

    /// A main window in `role`, fed through the same dispatch as the app.
    fn main_in(
        settings: &gtk::Window,
        role: Role,
        owner: Option<OwnerInfo>,
        daemon_events: Vec<FrontendEvent>,
    ) -> MainWindow {
        let window = MainWindow::default();
        dev_snapshot::forward_requests(settings, &window);
        dev_snapshot::dispatch_event(&window, settings, event_identity());
        dev_snapshot::dispatch_event(&window, settings, FrontendEvent::Role { role, owner });
        for event in daemon_events {
            dev_snapshot::dispatch_event(&window, settings, event);
        }
        window
    }

    fn settings_window() -> gtk::Window {
        let peer_ip = net(40).expect("ip");
        let peer = (
            0,
            ClientConfig {
                hostname: Some("sample-peer.local".into()),
                pos: Position::Right,
                ..ClientConfig::default()
            },
            ClientState {
                ips: [peer_ip].into_iter().collect(),
                dns_ips: vec![peer_ip],
                ..ClientState::default()
            },
        );
        dev_snapshot::main_window(
            vec![peer],
            Default::default(),
            "sample-this-computer",
            "sample-fingerprint",
        )
    }

    fn private_home() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rkst-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("create private HOME");
        dir
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Group {
        Requests,
        Switch,
    }

    /// `None` means every group.
    fn parse_args() -> Result<Option<Group>, String> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match args.as_slice() {
            [] => Ok(None),
            ["--only", "requests"] => Ok(Some(Group::Requests)),
            ["--only", "switch"] => Ok(Some(Group::Switch)),
            ["--only", "layout"] => {
                Err("measuring needs windows on screen: use ui_snapshot -- --check-layout".into())
            }
            _ => Err("usage: ui_selftest [--only requests|switch]".into()),
        }
    }

    pub fn run() -> ExitCode {
        let only = match parse_args() {
            Ok(only) => only,
            Err(e) => {
                eprintln!("ui_selftest: {e}");
                return ExitCode::from(2);
            }
        };
        // Keep everything the program derives from HOME / XDG_* (the socket
        // path, font staging) inside a private directory.
        let home = private_home();
        // SAFETY: single-threaded here; nothing else reads the environment yet.
        unsafe {
            std::env::set_var("HOME", &home);
            std::env::set_var("XDG_CACHE_HOME", home.join("cache"));
            std::env::set_var("XDG_RUNTIME_DIR", &home);
        }
        let outcome = run_in(&home, only);
        let _ = std::fs::remove_dir_all(&home);
        match outcome {
            Ok(report) => {
                println!("SUMMARY pass={} fail={}", report.pass, report.fail);
                if report.fail == 0 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                println!("FAIL setup: {e}");
                println!("SUMMARY pass=0 fail=1");
                ExitCode::FAILURE
            }
        }
    }

    fn run_in(home: &std::path::Path, only: Option<Group>) -> Result<Report, String> {
        std::fs::create_dir_all(home.join("cache")).map_err(|e| e.to_string())?;
        adw::init().map_err(|e| format!("cannot initialise GTK/libadwaita: {e}"))?;
        dev_snapshot::set_language("en");
        dev_snapshot::init(BuildInfo {
            local_commit: *b"00000000",
            version: env!("CARGO_PKG_VERSION"),
            build_time: "2026-12-21 00:00:00 +00:00",
            rust_version: "rustc 0.0.0",
            source_url: "https://example.invalid/roamkey",
        });

        // Daemon stand-in: a listener where the frontend looks for it.
        let socket = roamkey_ipc::default_socket_path().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(socket.parent().ok_or("socket without a directory")?)
            .map_err(|e| e.to_string())?;
        let listener = UnixListener::bind(&socket).map_err(|e| format!("bind: {e}"))?;
        let mut report = Report { pass: 0, fail: 0 };
        if only != Some(Group::Switch) {
            let settings = settings_window();
            let mut daemon = connect(&listener, &settings)?;
            main_window_checks(&mut report, &mut daemon, &settings);
            pending_checks(&mut report, &mut daemon, &settings);
            settings_checks(&mut report, &mut daemon, &settings);
            update_checks(&mut report, &mut daemon, &settings);
            page_checks(&mut report, &settings);
            picture_checks(&mut report, &settings);
        }
        if only != Some(Group::Requests) {
            let settings = switch::settings();
            let mut daemon = connect(&listener, &settings)?;
            switch::checks(&mut report, &mut daemon, &settings);
        }
        Ok(report)
    }

    /// Connect `settings` to the daemon stand-in.
    fn connect(listener: &UnixListener, settings: &gtk::Window) -> Result<Daemon, String> {
        let (_events, writer) = roamkey_ipc::connect_once().map_err(|e| e.to_string())?;
        let (stream, _) = listener.accept().map_err(|e| format!("accept: {e}"))?;
        stream
            .set_read_timeout(Some(Duration::from_millis(300)))
            .map_err(|e| e.to_string())?;
        dev_snapshot::attach_writer(settings, writer);
        Ok(Daemon {
            lines: BufReader::new(stream),
        })
    }

    // ---- Main window ----

    fn main_window_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        // Standby.
        let standby = main_in(settings, Role::Standby, None, vec![]);
        report.check("standby: \"Make This the Host\" sends BecomeHost", {
            button_labelled(&standby, "Make This the Host").and_then(|b| {
                daemon.requests(|| b.emit_clicked(), Some(FrontendRequest::BecomeHost))
            })
        });

        // Settings entry (also the "add by IP address" tip is a settings entry).
        report.check("settings button emits open-settings", {
            let opened = Rc::new(Cell::new(0u32));
            let seen = opened.clone();
            standby.connect_open_settings(move |_| seen.set(seen.get() + 1));
            settings_button(&standby).and_then(|b| {
                daemon.requests(|| b.emit_clicked(), None)?;
                expect("open-settings emitted once", opened.get() == 1, || {
                    format!("{} times", opened.get())
                })
            })
        });

        // Host.
        let host = main_in(
            settings,
            Role::Host,
            None,
            vec![
                FrontendEvent::NearbyHosts {
                    hosts: Vec::new(),
                    prompt: JoinPrompt::None,
                },
                FrontendEvent::Devices(vec![
                    tile(1, FP_PC, "sample-office-pc", (1, 0)),
                    tile(2, FP_MAC, "sample-mac-mini", (0, 1)),
                ]),
            ],
        );
        report.check("host: \"Discover\" sends Discover", {
            button_labelled(&host, "Discover")
                .and_then(|b| daemon.requests(|| b.emit_clicked(), Some(FrontendRequest::Discover)))
        });
        report.check("host: \"Stop Being the Host\" sends ExitHost", {
            button_labelled(&host, "Stop Being the Host")
                .and_then(|b| daemon.requests(|| b.emit_clicked(), Some(FrontendRequest::ExitHost)))
        });

        canvas_checks(report, daemon, settings, &host);
        insert_checks(report, daemon, settings);

        // Member.
        let member = main_in(settings, Role::Member, Some(owner()), vec![]);
        report.check("member: \"Disconnect\" sends DisconnectFromHost", {
            button_labelled(&member, "Disconnect").and_then(|b| {
                daemon.requests(
                    || b.emit_clicked(),
                    Some(FrontendRequest::DisconnectFromHost),
                )
            })
        });

        takeover_checks(report, daemon, settings, &member);

        // Choosing between several hosts.
        let choose = main_in(
            settings,
            Role::Standby,
            None,
            vec![FrontendEvent::NearbyHosts {
                hosts: vec![
                    host_info(FP_OFFICE, "sample-office-imac", 21),
                    host_info(FP_STRANGER, "sample-gaming-desktop", 22),
                ],
                prompt: JoinPrompt::Choose,
            }],
        );
        let joins = buttons_labelled(&choose, "Join");
        for (idx, fp) in [FP_OFFICE, FP_STRANGER].into_iter().enumerate() {
            report.check(
                &format!("choose: Join on host {} sends JoinHost({fp})", idx + 1),
                {
                    joins
                        .get(idx)
                        .ok_or_else(|| format!("only {} Join buttons", joins.len()))
                        .and_then(|b| {
                            daemon.requests(
                                || b.emit_clicked(),
                                Some(FrontendRequest::JoinHost(fp.into())),
                            )
                        })
                },
            );
        }

        // A stranger host asks while this computer is on standby.
        let stranger = main_in(
            settings,
            Role::Standby,
            None,
            vec![FrontendEvent::NearbyHosts {
                hosts: vec![host_info(FP_STRANGER, "sample-gaming-desktop", 22)],
                prompt: JoinPrompt::Confirm {
                    fingerprint: FP_STRANGER.into(),
                    handed_over: false,
                },
            }],
        );
        report.check("stranger host: \"Join\" sends JoinHost", {
            button_labelled(&stranger, "Join").and_then(|b| {
                daemon.requests(
                    || b.emit_clicked(),
                    Some(FrontendRequest::JoinHost(FP_STRANGER.into())),
                )
            })
        });
        report.check("stranger host: \"Don't Join\" sends DeclineHost", {
            button_labelled(&stranger, "Don't Join").and_then(|b| {
                daemon.requests(
                    || b.emit_clicked(),
                    Some(FrontendRequest::DeclineHost(FP_STRANGER.into())),
                )
            })
        });
    }

    /// The canvas menu, its requests, and the answers that show on the page.
    fn canvas_checks(
        report: &mut Report,
        daemon: &mut Daemon,
        settings: &gtk::Window,
        host: &MainWindow,
    ) {
        let step = |key: &str, dir| {
            Some(FrontendRequest::ArrangeStep {
                key: key.into(),
                dir,
            })
        };
        // Activates the menu item `label` of the tile showing `name`.
        let choose = |name: &str, label: &str| -> Result<(), String> {
            let tile = tile_named(host, name)?;
            let items = menu_items(&tile);
            let (_, action, target) = items
                .iter()
                .find(|(l, _, _)| l == label)
                .ok_or_else(|| format!("no item {label:?}: {items:?}"))?;
            tile.activate_action(action, target.as_ref())
                .map_err(|e| format!("{action}: {e}"))
        };
        let mut sends = |report: &mut Report, what: &str, name: &str, label: &str, expected| {
            let mut chosen = Ok(());
            let sent = daemon.requests(|| chosen = choose(name, label), expected);
            report.check(what, chosen.and(sent));
        };
        for (label, dir) in [
            ("Move Left", Position::Left),
            ("Move Right", Position::Right),
            ("Move Up", Position::Top),
            ("Move Down", Position::Bottom),
        ] {
            sends(
                report,
                &format!("canvas: menu item \"{label}\" sends ArrangeStep({dir:?})"),
                "sample-office-pc",
                label,
                step(FP_PC, dir),
            );
        }
        sends(
            report,
            "canvas: the second tile's menu sends its own key",
            "sample-mac-mini",
            "Move Up",
            step(FP_MAC, Position::Top),
        );
        sends(
            report,
            "canvas: the host's own tile can be moved too",
            "sample-this-computer",
            "Move Left",
            step(FP_LOCAL, Position::Left),
        );
        sends(
            report,
            "canvas: \"Identify\" sends IdentifyDevice",
            "sample-office-pc",
            "Identify",
            Some(FrontendRequest::IdentifyDevice { key: FP_PC.into() }),
        );

        let opened = Rc::new(RefCell::new(Vec::new()));
        let seen = opened.clone();
        host.connect_open_device_settings(move |_, handle| seen.borrow_mut().push(handle));
        for (name, handle) in [("sample-office-pc", 1), ("sample-mac-mini", 2)] {
            sends(
                report,
                &format!("canvas: \"Details…\" of {name} sends nothing"),
                name,
                "Details…",
                None,
            );
            report.check(
                &format!("canvas: \"Details…\" of {name} opens handle {handle}"),
                expect("handles", *opened.borrow() == [handle], || {
                    format!("{:?}", opened.borrow())
                }),
            );
            opened.borrow_mut().clear();
        }

        report.check("canvas: the host's tile has only the four moves", {
            tile_named(host, "sample-this-computer").and_then(|t| {
                let items = menu_items(&t);
                expect(
                    "four steps",
                    items.len() == 4 && items.iter().all(|i| i.1 == "canvas.step"),
                    || format!("{items:?}"),
                )
            })
        });
        report.check("canvas: a drop sends ArrangeDrop with its cell", {
            let canvas = host.arrangement_canvas();
            daemon.requests(
                || canvas.emit_by_name::<()>("arrange-drop", &[&FP_PC, &-1i32, &2i32, &""]),
                Some(FrontendRequest::ArrangeDrop {
                    key: FP_PC.into(),
                    cell: GridCell::new(-1, 2),
                    push: None,
                }),
            )
        });
        report.check(
            "canvas: a drop between two tiles sends ArrangeDrop with push",
            {
                let canvas = host.arrangement_canvas();
                daemon.requests(
                    || canvas.emit_by_name::<()>("arrange-drop", &[&FP_PC, &0i32, &0i32, &"left"]),
                    Some(FrontendRequest::ArrangeDrop {
                        key: FP_PC.into(),
                        cell: GridCell::new(0, 0),
                        push: Some(Position::Left),
                    }),
                )
            },
        );

        // The menu item would open the dialog on screen, so the dialog is
        // built directly here.
        for (button, expected) in [
            ("Cancel", None),
            (
                "Remove",
                Some(FrontendRequest::RemoveDevice { key: FP_PC.into() }),
            ),
        ] {
            let dialog = host.remove_dialog(FP_PC);
            report.check(&format!("canvas: remove dialog, \"{button}\""), {
                button_labelled(&dialog, button)
                    .and_then(|b| daemon.requests(|| b.emit_clicked(), expected))
            });
            dialog.destroy();
        }

        report.check("canvas: ArrangeRejected shows a notice", {
            let text = "There's no room on that side";
            let shown = || {
                descendants(host)
                    .iter()
                    .any(|w| label_text(w).is_some_and(|t| t == text))
            };
            let before = shown();
            dev_snapshot::dispatch_event(
                host,
                settings,
                FrontendEvent::ArrangeRejected { key: FP_PC.into() },
            );
            expect("notice only afterwards", !before && shown(), || {
                format!("before={before} after={}", shown())
            })
        });
    }

    /// Spec US1 scenario 7: three tiles in a row and one below; dragging
    /// the lower one onto the edge between two of the row inserts it there
    /// (contracts 1.3.2), dragging it onto the middle of a tile swaps.
    fn insert_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        // The device list (V04) for the cells of the PC, the Mac and the
        // laptop, in that order.
        let devices = |cells: [(i32, i32); 3]| {
            FrontendEvent::Devices(vec![
                tile(1, FP_PC, "sample-office-pc", cells[0]),
                tile(2, FP_MAC, "sample-mac-mini", cells[1]),
                tile(3, FP_LAPTOP, "sample-laptop", cells[2]),
            ])
        };
        let window_with =
            |cells: [(i32, i32); 3]| main_in(settings, Role::Host, None, vec![devices(cells)]);
        // The host at (0, 0), then (1, 0), (2, 0) and (1, 1).
        let start = [(1, 0), (2, 0), (1, 1)];
        let window = || window_with(start);
        // The window is never shown: lay the canvas out by hand.
        let lay_out = |canvas: &ArrangementCanvas| {
            canvas.measure(gtk::Orientation::Horizontal, -1);
            canvas.measure(gtk::Orientation::Vertical, 900);
            canvas.size_allocate(&gtk::Allocation::new(0, 0, 900, 580), -1);
        };
        let bounds = |canvas: &ArrangementCanvas, widget: &gtk::Widget| {
            widget
                .compute_bounds(canvas)
                .ok_or_else(|| format!("{} has no bounds", widget.type_().name()))
        };
        // Pick up the laptop and move its centre by `cells` grid steps.
        let drag = |canvas: &ArrangementCanvas, cells: (f64, f64)| -> Result<(), String> {
            lay_out(canvas);
            let laptop = canvas.tile(FP_LAPTOP).ok_or("no laptop tile")?;
            let b = bounds(canvas, &laptop)?;
            let center = b.center();
            if !canvas.simulate_press((center.x().into(), center.y().into())) {
                return Err("nothing to drag at the laptop's centre".into());
            }
            // Tile plus gap (184 × 104 plus 16), at the current scale.
            let pitch = (
                f64::from(b.width()) * 200.0 / 184.0,
                f64::from(b.height()) * 120.0 / 104.0,
            );
            canvas.simulate_motion((cells.0 * pitch.0, cells.1 * pitch.1));
            lay_out(canvas);
            Ok(())
        };
        // The tiles in the order the preview shows them, when they form a
        // single row of side-by-side cells: the lifted laptop counts where
        // its dashed drop box is.
        let preview_row = |canvas: &ArrangementCanvas| -> Result<Vec<String>, String> {
            let drop_box = descendants(canvas)
                .into_iter()
                .find(|w| w.has_css_class("arrangement-drop-target"))
                .ok_or("no drop box")?;
            if !drop_box.is_child_visible() {
                return Err("the drop box is hidden".into());
            }
            let mut placed = vec![("laptop".to_owned(), bounds(canvas, &drop_box)?)];
            for (name, key) in [
                ("host", canvas.host_key()),
                ("pc", FP_PC.to_owned()),
                ("mac", FP_MAC.to_owned()),
            ] {
                let tile = canvas.tile(&key).ok_or_else(|| format!("no tile {key}"))?;
                placed.push((name.to_owned(), bounds(canvas, &tile)?));
            }
            placed.sort_by(|a, b| a.1.x().total_cmp(&b.1.x()));
            let (first, width) = (placed[0].1, placed[0].1.width());
            let pitch = f64::from(width) * 200.0 / 184.0;
            for (i, (name, b)) in placed.iter().enumerate() {
                let want_x = f64::from(first.x()) + i as f64 * pitch;
                if (f64::from(b.y()) - f64::from(first.y())).abs() > 1.5
                    || (f64::from(b.x()) - want_x).abs() > 1.5
                {
                    return Err(format!(
                        "not one row: {name} at ({}, {}), expected ({want_x:.1}, {})",
                        b.x(),
                        b.y(),
                        first.y()
                    ));
                }
            }
            Ok(placed.into_iter().map(|(name, _)| name).collect())
        };
        // Every tile (the lifted one included) and the dashed box lie wholly
        // inside the canvas' 900 × 580 allocation, and the box is centred
        // under the dragged tile (contracts 1.3.2 "画布上的预览").
        let inside_and_under = |canvas: &ArrangementCanvas| -> Result<(), String> {
            let drop_box = descendants(canvas)
                .into_iter()
                .find(|w| w.has_css_class("arrangement-drop-target"))
                .ok_or("no drop box")?;
            let mut rects = vec![("drop box".to_owned(), bounds(canvas, &drop_box)?)];
            for key in [
                canvas.host_key(),
                FP_PC.into(),
                FP_MAC.into(),
                FP_LAPTOP.into(),
            ] {
                let tile = canvas.tile(&key).ok_or_else(|| format!("no tile {key}"))?;
                rects.push((key, bounds(canvas, &tile)?));
            }
            for (name, r) in &rects {
                let (x0, y0) = (f64::from(r.x()), f64::from(r.y()));
                let (x1, y1) = (x0 + f64::from(r.width()), y0 + f64::from(r.height()));
                if x0 < 0.0 || y0 < 0.0 || x1 > 900.0 || y1 > 580.0 {
                    return Err(format!(
                        "{name} at {x0:.1}..{x1:.1} × {y0:.1}..{y1:.1}, outside 900 × 580"
                    ));
                }
            }
            let box_x = rects[0].1.center().x();
            let tile_x = rects[4].1.center().x();
            expect(
                "drop box centred under the dragged tile",
                (box_x - tile_x).abs() <= 2.0,
                || format!("box centre x {box_x:.1}, dragged tile centre x {tile_x:.1}"),
            )
        };
        // After the answer to a drop: the four tiles form one row in
        // `order` (after the host) one pitch apart, inside the canvas, the
        // dashed box is gone, and every tile sits where a fresh window with
        // the final `cells` lays it out.
        let settled = |canvas: &ArrangementCanvas,
                       order: &[&str; 3],
                       cells: [(i32, i32); 3]|
         -> Result<(), String> {
            let drop_box = descendants(canvas)
                .into_iter()
                .find(|w| w.has_css_class("arrangement-drop-target"))
                .ok_or("no drop box")?;
            expect("drop box hidden", !drop_box.is_child_visible(), || {
                "still visible".into()
            })?;
            let fresh = window_with(cells);
            let fresh_canvas = fresh.arrangement_canvas();
            lay_out(&fresh_canvas);
            let mut placed = Vec::new();
            let mut result = Ok(());
            for (name, key) in [
                ("host", canvas.host_key()),
                ("pc", FP_PC.to_owned()),
                ("mac", FP_MAC.to_owned()),
                ("laptop", FP_LAPTOP.to_owned()),
            ] {
                let tile = canvas.tile(&key).ok_or_else(|| format!("no tile {key}"))?;
                let b = bounds(canvas, &tile)?;
                let want = fresh_canvas
                    .tile(&key)
                    .ok_or_else(|| format!("no fresh tile {key}"))
                    .and_then(|t| bounds(&fresh_canvas, &t))?;
                let (x0, y0) = (f64::from(b.x()), f64::from(b.y()));
                let (x1, y1) = (x0 + f64::from(b.width()), y0 + f64::from(b.height()));
                if result.is_ok() && (x0 < 0.0 || y0 < 0.0 || x1 > 900.0 || y1 > 580.0) {
                    result = Err(format!("{name} at {x0:.1}..{x1:.1} × {y0:.1}..{y1:.1}"));
                }
                let (dx, dy) = (x0 - f64::from(want.x()), y0 - f64::from(want.y()));
                if result.is_ok() && (dx.abs() > 1.5 || dy.abs() > 1.5) {
                    result = Err(format!(
                        "{name} at ({x0:.1}, {y0:.1}), a fresh window puts it at ({:.1}, {:.1})",
                        want.x(),
                        want.y()
                    ));
                }
                placed.push((name, b));
            }
            fresh.destroy();
            result?;
            placed.sort_by(|a, b| a.1.x().total_cmp(&b.1.x()));
            let names: Vec<&str> = placed.iter().map(|(n, _)| *n).collect();
            let want: Vec<&str> = std::iter::once("host")
                .chain(order.iter().copied())
                .collect();
            expect("order", names == want, || {
                format!("{names:?}, expected {want:?}")
            })?;
            let first = placed[0].1;
            let pitch = f64::from(first.width()) * 200.0 / 184.0;
            for (i, (name, b)) in placed.iter().enumerate() {
                let want_x = f64::from(first.x()) + i as f64 * pitch;
                if (f64::from(b.y()) - f64::from(first.y())).abs() > 1.5
                    || (f64::from(b.x()) - want_x).abs() > 1.5
                {
                    return Err(format!(
                        "not one row a pitch apart: {name} at ({}, {}), expected ({want_x:.1}, {})",
                        b.x(),
                        b.y(),
                        first.y()
                    ));
                }
            }
            Ok(())
        };
        let insert = |cell: (i32, i32), push| {
            Some(FrontendRequest::ArrangeDrop {
                key: FP_LAPTOP.into(),
                cell: GridCell::new(cell.0, cell.1),
                push,
            })
        };
        for (what, cells, order, expected) in [
            (
                "between the 1st and 2nd tile",
                (-0.5, -1.0),
                ["laptop", "pc", "mac"],
                insert((0, 0), Some(Position::Left)),
            ),
            (
                "between the 2nd and 3rd tile",
                (0.5, -1.0),
                ["pc", "laptop", "mac"],
                insert((2, 0), Some(Position::Right)),
            ),
        ] {
            let window = window();
            let canvas = window.arrangement_canvas();
            let dragged = drag(&canvas, cells);
            report.check(
                &format!("canvas: dragged {what}, the preview shows one row in order"),
                dragged.clone().and_then(|()| {
                    let row = preview_row(&canvas)?;
                    let want: Vec<&str> = std::iter::once("host").chain(order).collect();
                    expect("order", row == want, || {
                        format!("{row:?}, expected {want:?}")
                    })
                }),
            );
            report.check(
                &format!(
                    "canvas: dragged {what}, all tiles and the drop box are inside the canvas, \
                     the box under the dragged tile"
                ),
                dragged.clone().and_then(|()| inside_and_under(&canvas)),
            );
            let released = dragged
                .and_then(|()| daemon.requests(|| canvas.simulate_release(true), expected.clone()));
            report.check(
                &format!("canvas: dropped {what}, ArrangeDrop inserts with push"),
                released.clone(),
            );
            // The daemon's answer (V04): the request applied with the same
            // pure function, host back at the origin.
            report.check(
                &format!(
                    "canvas: dropped {what}, after the new device list the tiles sit in \
                     one row without any half-cell offset, as in a fresh window"
                ),
                released.and_then(|()| {
                    let Some(FrontendRequest::ArrangeDrop { key, cell, push }) = expected else {
                        return Err("no expected request".into());
                    };
                    let host = canvas.host_key();
                    let before: Arrangement = [
                        (host.clone(), GridCell::new(0, 0)),
                        (FP_PC.to_owned(), GridCell::new(1, 0)),
                        (FP_MAC.to_owned(), GridCell::new(2, 0)),
                        (FP_LAPTOP.to_owned(), GridCell::new(1, 1)),
                    ]
                    .into_iter()
                    .collect();
                    let (after, _) = before.apply_target(&host, &key, DropTarget { cell, push });
                    let at = |k: &str| after.get(k).map(|c| (c.x, c.y)).ok_or(format!("no {k}"));
                    expect("host at the origin", at(&host)? == (0, 0), || {
                        format!("{after:?}")
                    })?;
                    let cells = [at(FP_PC)?, at(FP_MAC)?, at(FP_LAPTOP)?];
                    dev_snapshot::dispatch_event(&window, settings, devices(cells));
                    lay_out(&canvas);
                    settled(&canvas, &order, cells)
                }),
            );
            window.destroy();
        }
        let window = window();
        let canvas = window.arrangement_canvas();
        report.check(
            "canvas: dropped on the middle of the 2nd tile, ArrangeDrop swaps without push",
            drag(&canvas, (0.0, -1.0)).and_then(|()| {
                daemon.requests(|| canvas.simulate_release(true), insert((1, 0), None))
            }),
        );
        window.destroy();
    }

    fn takeover_checks(
        report: &mut Report,
        daemon: &mut Daemon,
        settings: &gtk::Window,
        member: &MainWindow,
    ) {
        use TakeOverStatus::*;
        let button = || button_labelled(member, "Make This the Host Instead");
        for (status, clickable) in [
            (InProgress, false),
            (Unavailable(TakeOverBlock::HostOffline), false),
            (Failed(TakeOverFailure::NoAnswer), true),
            (Available, true),
        ] {
            dev_snapshot::dispatch_event(member, settings, FrontendEvent::TakeOver(status));
            report.check(
                &format!("member: take-over button for {status:?}"),
                button().and_then(|b| {
                    expect("clickable", b.is_sensitive() == clickable, || {
                        format!("{}", b.is_sensitive())
                    })
                }),
            );
        }
        report.check("member: the take-over button sends TakeOverHost", {
            button().and_then(|b| {
                daemon.requests(|| b.emit_clicked(), Some(FrontendRequest::TakeOverHost))
            })
        });
    }

    // ---- Computers waiting to be added (feature 013) ----

    const PENDING_TITLE: &str = "Computers waiting to be added";
    const HINT_IDLE: &str = "Drag the computers to match how they sit on your desk";
    const HINT_DRAG: &str =
        "Drop it on the arrangement above to add it; drop it anywhere else to cancel";
    const HINT_DROP: &str = "Release to add it where the dashed outline is";

    fn waiting(fingerprint: &str, name: &str, last: u8) -> GroupTile {
        GroupTile {
            key: fingerprint.into(),
            handle: None,
            fingerprint: Some(fingerprint.into()),
            name: name.into(),
            os: Some(DeviceOs::Macos),
            address: net(last),
            status: DeviceStatus::WaitingApproval,
            cell: None,
            wallpaper: None,
            reachable: false,
            group: false,
        }
    }

    /// The window is never shown: lay the host screen out by hand, so that
    /// points can be converted between the cards, the canvas and the layer
    /// above them.
    fn lay_out_host(window: &MainWindow) {
        let screen = window.host_screen();
        screen.measure(gtk::Orientation::Horizontal, -1);
        screen.measure(gtk::Orientation::Vertical, 900);
        screen.size_allocate(&gtk::Allocation::new(0, 0, 900, 532), -1);
    }

    fn point(p: (f64, f64)) -> graphene::Point {
        graphene::Point::new(p.0 as f32, p.1 as f32)
    }

    /// Centre of the cell `cell` steps away from the host's, in the canvas'
    /// coordinates (the host is at the origin).
    fn cell_centre(canvas: &ArrangementCanvas, cell: (f64, f64)) -> Result<(f64, f64), String> {
        let host = canvas.tile(&canvas.host_key()).ok_or("no host tile")?;
        let b = host
            .compute_bounds(canvas)
            .ok_or("the host tile has no bounds")?;
        // Tile plus gap (184 × 104 plus 16), at the current scale.
        let pitch = (
            f64::from(b.width()) * 200.0 / 184.0,
            f64::from(b.height()) * 120.0 / 104.0,
        );
        let c = b.center();
        Ok((
            f64::from(c.x()) + cell.0 * pitch.0,
            f64::from(c.y()) + cell.1 * pitch.1,
        ))
    }

    /// The canvas' dashed box, when it is shown.
    fn dashed_box(canvas: &ArrangementCanvas) -> Option<graphene::Rect> {
        descendants(canvas)
            .into_iter()
            .find(|w| w.has_css_class("arrangement-drop-target"))
            .filter(|w| w.is_child_visible())
            .and_then(|w| w.compute_bounds(canvas))
    }

    fn near(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() <= 1.5 && (a.1 - b.1).abs() <= 1.5
    }

    fn centre_of(rect: &graphene::Rect) -> (f64, f64) {
        let c = rect.center();
        (f64::from(c.x()), f64::from(c.y()))
    }

    fn middle(card: &PendingCard) -> (f64, f64) {
        (
            f64::from(card.width()) / 2.0,
            f64::from(card.height()) / 2.0,
        )
    }

    /// With the card pressed in its middle: move the pointer to `to`, a
    /// point in the canvas' coordinates (it need not be on the canvas).
    fn move_card_to(
        window: &MainWindow,
        card: &PendingCard,
        to: (f64, f64),
    ) -> Result<bool, String> {
        let canvas = window.arrangement_canvas();
        let to = canvas
            .compute_point(card, &point(to))
            .ok_or("the card and the canvas are not laid out together")?;
        let press = middle(card);
        let dragging =
            card.simulate_motion((f64::from(to.x()) - press.0, f64::from(to.y()) - press.1));
        lay_out_host(window);
        Ok(dragging)
    }

    /// Press `card` in its middle and drag it to `to` (canvas coordinates).
    fn drag_card(window: &MainWindow, card: &PendingCard, to: (f64, f64)) -> Result<(), String> {
        lay_out_host(window);
        if !card.simulate_press(middle(card)) {
            return Err("the card cannot be pressed".into());
        }
        match move_card_to(window, card, to)? {
            true => Ok(()),
            false => Err("the press did not become a drag".into()),
        }
    }

    fn controllers<C: IsA<glib::Object>>(widget: &impl IsA<gtk::Widget>) -> Vec<C> {
        let list = widget.observe_controllers();
        list.iter::<glib::Object>()
            .flatten()
            .filter_map(|c| c.downcast::<C>().ok())
            .collect()
    }

    /// The pointer comes onto `widget` or leaves it, as its own motion
    /// controllers are told.
    fn hover(widget: &impl IsA<gtk::Widget>, enters: bool) {
        for motion in controllers::<gtk::EventControllerMotion>(widget) {
            if enters {
                motion.emit_by_name::<()>("enter", &[&5.0f64, &5.0f64]);
            } else {
                motion.emit_by_name::<()>("leave", &[]);
            }
        }
    }

    /// The keyboard focus comes into `widget` or leaves it.
    fn focus_within(widget: &impl IsA<gtk::Widget>, enters: bool) {
        for focus in controllers::<gtk::EventControllerFocus>(widget) {
            focus.emit_by_name::<()>(if enters { "enter" } else { "leave" }, &[]);
        }
    }

    /// A key pressed, as the key controllers of `widget` are told. Returns
    /// whether one of them took it.
    fn press_key(widget: &impl IsA<gtk::Widget>, key: gdk::Key) -> bool {
        let mut taken = false;
        for keys in controllers::<gtk::EventControllerKey>(widget) {
            taken |= keys.emit_by_name::<bool>(
                "key-pressed",
                &[&key.into_glib(), &0u32, &gdk::ModifierType::empty()],
            );
        }
        taken
    }

    fn card_menu(card: &PendingCard) -> Option<gtk::PopoverMenu> {
        descendants(card)
            .into_iter()
            .find_map(|w| w.downcast::<gtk::PopoverMenu>().ok())
    }

    /// Cards below the canvas: dragging one onto the canvas sends Q17, "Add"
    /// in its menu Q14, the round button and "Don't Add" Q15. Nothing is
    /// added or removed here; the cards stay until the daemon's next list.
    fn pending_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        let connected = tile(1, FP_PC, "sample-office-pc", (1, 0));
        let mut imac = waiting(FP_STRANGER, "sample-new-imac", 61);
        imac.wallpaper = Some(Thumb::new([96; THUMB_BYTES]));
        let mini = waiting(FP_MAC, "sample-new-mini", 62);
        let mut not_yet = waiting(FP_LAPTOP, "sample-not-yet", 63);
        not_yet.status = DeviceStatus::WaitingConfirm;
        let all = vec![
            connected.clone(),
            imac.clone(),
            mini.clone(),
            not_yet.clone(),
        ];
        let host_with = |devices: Vec<GroupTile>| {
            main_in(
                settings,
                Role::Host,
                None,
                vec![
                    FrontendEvent::NearbyHosts {
                        hosts: Vec::new(),
                        prompt: JoinPrompt::None,
                    },
                    FrontendEvent::Devices(devices),
                ],
            )
        };
        let card = |window: &MainWindow, fingerprint: &str| {
            window
                .pending_card(fingerprint)
                .ok_or_else(|| format!("no card for {fingerprint}"))
        };
        let shown_cards = |window: &MainWindow| -> Vec<String> {
            window
                .pending_cards()
                .iter()
                .map(|c| c.fingerprint())
                .collect()
        };
        let accepting = |window: &MainWindow| {
            descendants(window)
                .iter()
                .any(|w| w.has_css_class("host-canvas") && w.has_css_class("accepting"))
        };
        let send_devices = |window: &MainWindow, devices: Vec<GroupTile>| {
            dev_snapshot::dispatch_event(window, settings, FrontendEvent::Devices(devices));
        };

        let host = host_with(all.clone());
        let canvas = host.arrangement_canvas();

        // ---- What is shown ----

        report.check("pending: one card per computer waiting to be added", {
            let shown = shown_cards(&host);
            expect(
                "cards in the list's order",
                shown == [FP_STRANGER, FP_MAC],
                || format!("{shown:?}"),
            )
        });
        report.check(
            "pending: a computer that has not accepted yet is shown nowhere",
            {
                let traces: Vec<String> = descendants(&host)
                    .iter()
                    .flat_map(|w| [label_text(w), w.tooltip_text().map(Into::into)])
                    .flatten()
                    .filter(|t| t.contains("sample-not-yet") || t == "Waiting for them to accept")
                    .collect();
                expect(
                    "no text, no card, no tile",
                    traces.is_empty()
                        && host.pending_card(FP_LAPTOP).is_none()
                        && canvas.tile(FP_LAPTOP).is_none(),
                    || format!("{traces:?}"),
                )
            },
        );
        report.check("pending: waiting computers have no tile on the canvas", {
            expect(
                "only the host and the connected computer",
                canvas.tile(FP_STRANGER).is_none()
                    && canvas.tile(FP_MAC).is_none()
                    && canvas.tile(FP_PC).is_some(),
                || "a waiting computer is drawn on the canvas".into(),
            )
        });
        report.check("pending: no Allow or Ignore buttons any more", {
            let (allow, ignore) = (
                buttons_labelled(&host, "Allow"),
                buttons_labelled(&host, "Ignore"),
            );
            expect("none", allow.is_empty() && ignore.is_empty(), || {
                format!("{} Allow, {} Ignore", allow.len(), ignore.len())
            })
        });
        report.check(
            "pending: the cards follow the title, with no text in between",
            (|| {
                let title = descendants(&host)
                    .into_iter()
                    .find(|w| label_text(w).is_some_and(|t| t == PENDING_TITLE))
                    .ok_or("no title")?;
                let section = title.parent().ok_or("the title has no parent")?;
                let cards = title.next_sibling();
                expect(
                    "title, then the cards, nothing else",
                    title.prev_sibling().is_none()
                        && cards.as_ref().is_some_and(|w| w.is::<gtk::FlowBox>())
                        && cards.and_then(|w| w.next_sibling()).is_none(),
                    || "other widgets in the section".into(),
                )?;
                // Every other text of the section belongs to a card.
                let in_card = |w: &gtk::Widget| {
                    std::iter::successors(Some(w.clone()), |w| w.parent())
                        .any(|w| w.type_().name() == "RoamKeyPendingCard")
                };
                let stray: Vec<String> = descendants(&section)
                    .iter()
                    .filter(|w| **w != title && !in_card(w))
                    .filter_map(label_text)
                    .collect();
                expect("no explanation", stray.is_empty(), || format!("{stray:?}"))
            })(),
        );
        report.check(
            "pending: a card is a tile like those on the canvas, with the wallpaper",
            (|| {
                lay_out_host(&host);
                let c = card(&host, FP_STRANGER)?;
                let inner = c.tile();
                let on_canvas = canvas.tile(FP_PC).ok_or("no tile on the canvas")?;
                let size = |w: &gtk::Widget| (w.width(), w.height());
                expect(
                    "same size as a canvas tile",
                    size(inner.upcast_ref()) == (184, 104) && size(&on_canvas) == (184, 104),
                    || {
                        format!(
                            "card {:?}, canvas {:?}",
                            size(inner.upcast_ref()),
                            size(&on_canvas)
                        )
                    },
                )?;
                expect(
                    "same kind of tile",
                    on_canvas.type_() == inner.type_()
                        && ["device-tile", "grid"].iter().all(|class| {
                            inner.has_css_class(class) && on_canvas.has_css_class(class)
                        }),
                    || format!("{:?}", inner.css_classes()),
                )?;
                let texts: Vec<String> = descendants(&inner)
                    .iter()
                    .filter(|w| w.property::<bool>("visible"))
                    .filter_map(label_text)
                    .collect();
                expect(
                    "name, system and address, status",
                    texts.iter().any(|t| t == "sample-new-imac")
                        && texts
                            .iter()
                            .any(|t| t.contains("macOS") && t.contains("192.0.2.61"))
                        && texts.iter().any(|t| t == "Waiting to be added"),
                    || format!("{texts:?}"),
                )?;
                // The blurred wallpaper the computer announces, never a real
                // picture; the gradient when it announces none.
                let plain = card(&host, FP_MAC)?;
                expect(
                    "wallpaper",
                    c.info().wallpaper == imac.wallpaper
                        && c.info().wallpaper.is_some()
                        && !inner.shows_picture()
                        && plain.info().wallpaper.is_none()
                        && !plain.tile().shows_picture(),
                    || "wrong wallpaper".into(),
                )
            })(),
        );
        report.check(
            "pending: the round button shows only under the pointer or with the keyboard",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                let close = c.close_button();
                let shown = || close.opacity() == 1.0 && close.can_target();
                let hidden = || close.opacity() == 0.0 && !close.can_target();
                expect(
                    "says what it does",
                    close.tooltip_text().as_deref() == Some("Don’t Add"),
                    || format!("{:?}", close.tooltip_text()),
                )?;
                expect("hidden at first", hidden(), || "shown".into())?;
                hover(&c, true);
                expect("shown under the pointer", shown(), || "hidden".into())?;
                hover(&c, false);
                expect("hidden when the pointer left", hidden(), || "shown".into())?;
                focus_within(&c, true);
                expect("shown with the keyboard on the card", shown(), || {
                    "hidden".into()
                })?;
                focus_within(&c, false);
                expect("hidden when the keyboard left", hidden(), || "shown".into())
            })(),
        );
        report.check(
            "pending: a press on the round button does not drag the card",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                hover(&c, true);
                let b = c
                    .close_button()
                    .compute_bounds(&c)
                    .ok_or("the button has no bounds")?;
                let at = centre_of(&b);
                let refused = !c.simulate_press(at);
                hover(&c, false);
                expect(
                    "no press tracked",
                    refused && c.grab_point().is_none(),
                    || "the card was pressed".into(),
                )
            })(),
        );

        // ---- Dragging in ----

        report.check(
            "pending: a move below the threshold is not a drag",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                expect("pressed", c.simulate_press(middle(&c)), || "refused".into())?;
                let dragging = c.simulate_motion((3.0, 2.0));
                expect(
                    "still a press",
                    !dragging && !c.is_dragging() && host.arrange_hint_text() == HINT_IDLE,
                    || host.arrange_hint_text(),
                )?;
                daemon.requests(|| c.simulate_release(true), None)
            })(),
        );
        report.check(
            "pending: a dragged card says where to let go",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                expect("pressed", c.simulate_press(middle(&c)), || "refused".into())?;
                // Sideways: still below the canvas.
                let dragging = c.simulate_motion((24.0, 0.0));
                lay_out_host(&host);
                expect(
                    "dragging outside the canvas",
                    dragging
                        && c.is_dragging()
                        && c.has_css_class("dragging")
                        && host.arrange_hint_text() == HINT_DRAG
                        && accepting(&host)
                        && host.drag_picture().get_visible()
                        && dashed_box(&canvas).is_none(),
                    || host.arrange_hint_text(),
                )?;
                let to = cell_centre(&canvas, (-1.0, 0.0))?;
                move_card_to(&host, &c, to)?;
                let dashed = dashed_box(&canvas).ok_or("no dashed box over the canvas")?;
                expect(
                    "over the canvas",
                    host.arrange_hint_text() == HINT_DROP && near(centre_of(&dashed), to),
                    || {
                        format!(
                            "{:?}, box at {:?}",
                            host.arrange_hint_text(),
                            centre_of(&dashed)
                        )
                    },
                )
            })(),
        );
        report.check(
            "pending: letting go on a free cell sends AllowDeviceAt for that cell",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                daemon.requests(
                    || c.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_STRANGER.into(),
                        cell: GridCell::new(-1, 0),
                        push: None,
                    }),
                )?;
                // Nothing is added here: the card greys out and waits for
                // the daemon's list, the dashed box keeps the place.
                expect(
                    "greyed, not added",
                    c.is_busy()
                        && !c.is_sensitive()
                        && !c.is_dragging()
                        && shown_cards(&host) == [FP_STRANGER, FP_MAC]
                        && canvas.tile(FP_STRANGER).is_none()
                        && !host.drag_picture().get_visible()
                        && !accepting(&host)
                        && host.arrange_hint_text() == HINT_IDLE
                        && host.guide_taught(),
                    || format!("busy {}, hint {:?}", c.is_busy(), host.arrange_hint_text()),
                )?;
                // The other card was not touched by any of this.
                let other = card(&host, FP_MAC)?;
                expect(
                    "the other card stays as it was",
                    !other.is_busy() && other.is_sensitive() && !other.is_dragging(),
                    || "changed".into(),
                )
            })(),
        );
        report.check(
            "pending: the daemon's list puts the computer where it was dropped",
            (|| {
                let mut added = tile(2, FP_STRANGER, "sample-new-imac", (-1, 0));
                added.os = Some(DeviceOs::Macos);
                send_devices(
                    &host,
                    vec![connected.clone(), added, mini.clone(), not_yet.clone()],
                );
                lay_out_host(&host);
                let placed = canvas
                    .tile(FP_STRANGER)
                    .ok_or("no tile for the new computer")?;
                let b = placed.compute_bounds(&canvas).ok_or("no bounds")?;
                let want = cell_centre(&canvas, (-1.0, 0.0))?;
                expect(
                    "tile there, card gone",
                    shown_cards(&host) == [FP_MAC]
                        && near(centre_of(&b), want)
                        && dashed_box(&canvas).is_none(),
                    || {
                        format!(
                            "cards {:?}, tile at {:?}",
                            shown_cards(&host),
                            centre_of(&b)
                        )
                    },
                )
            })(),
        );
        report.check(
            "pending: letting go outside the canvas sends nothing",
            (|| {
                let c = card(&host, FP_MAC)?;
                // Onto the canvas, and back out of it.
                drag_card(&host, &c, cell_centre(&canvas, (0.0, 1.0))?)?;
                expect("over the canvas", dashed_box(&canvas).is_some(), || {
                    "no dashed box".into()
                })?;
                c.simulate_motion((24.0, 0.0));
                lay_out_host(&host);
                expect(
                    "outside again",
                    dashed_box(&canvas).is_none() && host.arrange_hint_text() == HINT_DRAG,
                    || host.arrange_hint_text(),
                )?;
                daemon.requests(|| c.simulate_release(true), None)?;
                expect(
                    "as before",
                    !c.is_busy()
                        && c.is_sensitive()
                        && shown_cards(&host) == [FP_MAC]
                        && host.arrange_hint_text() == HINT_IDLE
                        && !accepting(&host)
                        && !host.drag_picture().get_visible(),
                    || host.arrange_hint_text(),
                )
            })(),
        );
        report.check(
            "pending: Esc while dragging sends nothing and takes the preview back",
            (|| {
                let c = card(&host, FP_MAC)?;
                drag_card(&host, &c, cell_centre(&canvas, (0.0, 1.0))?)?;
                expect("over the canvas", dashed_box(&canvas).is_some(), || {
                    "no dashed box".into()
                })?;
                let taken = Cell::new(false);
                daemon.requests(
                    || {
                        taken.set(press_key(&host, gdk::Key::Escape));
                        // The pointer is let go afterwards.
                        c.simulate_release(true);
                    },
                    None,
                )?;
                lay_out_host(&host);
                expect(
                    "drag over, nothing changed",
                    taken.get()
                        && !c.is_dragging()
                        && !c.is_busy()
                        && dashed_box(&canvas).is_none()
                        && host.arrange_hint_text() == HINT_IDLE
                        && !accepting(&host)
                        && !host.drag_picture().get_visible()
                        && shown_cards(&host) == [FP_MAC],
                    || {
                        format!(
                            "Esc taken {}, hint {:?}",
                            taken.get(),
                            host.arrange_hint_text()
                        )
                    },
                )?;
                expect(
                    "Esc is left alone otherwise",
                    !press_key(&host, gdk::Key::Escape),
                    || "taken".into(),
                )
            })(),
        );
        report.check(
            "pending: dropping between two computers sends the side that makes room",
            (|| {
                let c = card(&host, FP_MAC)?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let before = pc.compute_bounds(&canvas).ok_or("no bounds")?;
                // The seam between the host and the PC on its right.
                drag_card(&host, &c, cell_centre(&canvas, (0.5, 0.0))?)?;
                let during = pc.compute_bounds(&canvas).ok_or("no bounds")?;
                expect(
                    "the preview makes room",
                    dashed_box(&canvas).is_some() && during.x() != before.x(),
                    || format!("PC at {} before, {} during", before.x(), during.x()),
                )?;
                daemon.requests(
                    || c.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_MAC.into(),
                        cell: GridCell::new(1, 0),
                        push: Some(Position::Right),
                    }),
                )
            })(),
        );

        // ---- Without dragging ----

        let host = host_with(all.clone());
        let canvas = host.arrangement_canvas();
        report.check("pending: the menu offers Add and Don't Add", {
            card(&host, FP_STRANGER).and_then(|c| {
                let items: Vec<(String, String)> = menu_items(c.upcast_ref())
                    .into_iter()
                    .map(|(label, action, _)| (label, action))
                    .collect();
                let want = [("Add", "card.admit"), ("Don’t Add", "card.dismiss")];
                expect(
                    "two items",
                    items.len() == 2
                        && items
                            .iter()
                            .zip(want)
                            .all(|((l, a), (wl, wa))| l == wl && a == wa),
                    || format!("{items:?}"),
                )
            })
        });
        let asked = Cell::new(None::<Instant>);
        report.check(
            "pending: Add in the menu sends AllowDevice",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                daemon.requests(
                    || {
                        asked.set(Some(Instant::now()));
                        let _ = c.activate_action("card.admit", None);
                    },
                    Some(FrontendRequest::AllowDevice(FP_STRANGER.into())),
                )?;
                expect(
                    "greyed, not added",
                    c.is_busy() && canvas.tile(FP_STRANGER).is_none(),
                    || "not greyed".into(),
                )
            })(),
        );
        report.check(
            "pending: the round button sends IgnoreDevice",
            (|| {
                let c = card(&host, FP_MAC)?;
                daemon.requests(
                    || c.close_button().emit_clicked(),
                    Some(FrontendRequest::IgnoreDevice(FP_MAC.into())),
                )?;
                expect(
                    "both cards stay, greyed, until the next list",
                    c.is_busy() && shown_cards(&host) == [FP_STRANGER, FP_MAC],
                    || format!("{:?}", shown_cards(&host)),
                )
            })(),
        );
        report.check(
            "pending: a greyed card can be neither dragged nor asked again",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                let pressed = c.simulate_press(middle(&c));
                expect("press refused", !pressed && !c.is_sensitive(), || {
                    "pressed".into()
                })
            })(),
        );
        report.check(
            "pending: a list that still has the computers keeps their cards grey",
            {
                send_devices(&host, all.clone());
                let cards = host.pending_cards();
                expect(
                    "two grey cards",
                    cards.len() == 2 && cards.iter().all(|c| c.is_busy()),
                    || format!("{} cards", cards.len()),
                )
            },
        );
        report.check(
            "pending: a card that got no answer can be used again after 5 seconds",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                let asked = asked.get().ok_or("Add was not sent")?;
                expect("still grey", c.is_busy(), || "usable too early".into())?;
                let recovered = Cell::new(false);
                let all_usable = || host.pending_cards().iter().all(|c| !c.is_busy());
                // Nothing is sent while waiting.
                daemon.requests(|| recovered.set(wait_until(all_usable)), None)?;
                let waited = asked.elapsed();
                expect(
                    "usable again, not before 5 s",
                    recovered.get() && c.is_sensitive() && waited >= Duration::from_secs(5),
                    || format!("recovered {} after {waited:?}", recovered.get()),
                )?;
                lay_out_host(&host);
                let pressed = c.simulate_press(middle(&c));
                c.simulate_release(false);
                expect("can be pressed again", pressed, || "refused".into())
            })(),
        );
        report.check(
            "pending: Don't Add in the menu sends IgnoreDevice",
            (|| {
                let c = card(&host, FP_MAC)?;
                daemon.requests(
                    || {
                        let _ = c.activate_action("card.dismiss", None);
                    },
                    Some(FrontendRequest::IgnoreDevice(FP_MAC.into())),
                )
            })(),
        );
        report.check(
            "pending: with the keyboard alone, Enter opens the menu and Add adds",
            (|| {
                let c = card(&host, FP_STRANGER)?;
                expect(
                    "the card takes the keyboard focus",
                    c.is_focusable(),
                    || "not focusable".into(),
                )?;
                for key in [gdk::Key::a, gdk::Key::Tab, gdk::Key::Escape] {
                    c.grab_focus();
                    expect(
                        "other keys are left alone",
                        !press_key(&c, key) && !c.is_menu_open(),
                        || format!("{key:?}"),
                    )?;
                }
                // Space and the Menu key do the same (`opens_menu`, unit
                // tested); a menu is opened only once here, since showing
                // one again in a window that is never on screen upsets GDK.
                let menu = card_menu(&c).ok_or("the card has no menu")?;
                c.grab_focus();
                expect("focused", c.is_focus(), || "the card is not focused".into())?;
                expect(
                    "Enter opens the menu",
                    press_key(&c, gdk::Key::Return) && c.is_menu_open(),
                    || "the menu is closed".into(),
                )?;
                // What the focused first menu item does on Enter.
                let sent = daemon.requests(
                    || {
                        let _ = c.activate_action("card.admit", None);
                    },
                    Some(FrontendRequest::AllowDevice(FP_STRANGER.into())),
                );
                menu.set_visible(false);
                sent
            })(),
        );
        report.check("pending: a list without a computer removes its card", {
            send_devices(&host, vec![connected.clone(), mini.clone()]);
            let shown = shown_cards(&host);
            expect("one card left", shown == [FP_MAC], || format!("{shown:?}"))
        });
        report.check(
            "pending: a computer that comes back gets a usable card",
            (|| {
                send_devices(&host, all.clone());
                let shown = shown_cards(&host);
                expect("both again", shown == [FP_STRANGER, FP_MAC], || {
                    format!("{shown:?}")
                })?;
                let c = card(&host, FP_STRANGER)?;
                expect("not grey", !c.is_busy() && c.is_sensitive(), || {
                    "grey".into()
                })
            })(),
        );
        let none_new_shown = |window: &MainWindow| {
            descendants(window).iter().any(|w| {
                w.property::<bool>("visible")
                    && label_text(w).is_some_and(|t| t == "No new computers nearby")
            })
        };
        report.check("pending: no \"nothing new\" line next to waiting cards", {
            dev_snapshot::dispatch_event(
                &host,
                settings,
                FrontendEvent::DiscoveryFinished {
                    new_devices: 0,
                    awaiting_approval: 0,
                },
            );
            expect("line hidden", !none_new_shown(&host), || {
                "still shown".into()
            })
        });
        report.check("pending: the line comes back once nobody is waiting", {
            send_devices(&host, vec![connected.clone()]);
            expect(
                "line shown, no cards",
                none_new_shown(&host) && shown_cards(&host).is_empty(),
                || "still hidden".into(),
            )
        });

        report.check(
            "pending: dropping on a computer lands on the nearest free cell, nobody moves",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let before = pc.compute_bounds(&canvas).ok_or("no bounds")?;
                // The middle of the PC's tile, right of the host.
                drag_card(&host, &c, cell_centre(&canvas, (1.0, 0.0))?)?;
                let during = pc.compute_bounds(&canvas).ok_or("no bounds")?;
                let dashed = dashed_box(&canvas).ok_or("no dashed box")?;
                // The free cells around it are equally near; the one above
                // comes first (`Arrangement::pick_entry`).
                expect(
                    "the PC stays, the box is on the free cell above it",
                    near(centre_of(&during), centre_of(&before))
                        && near(centre_of(&dashed), cell_centre(&canvas, (1.0, -1.0))?),
                    || format!("box at {:?}", centre_of(&dashed)),
                )?;
                daemon.requests(
                    || c.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_STRANGER.into(),
                        cell: GridCell::new(1, -1),
                        push: None,
                    }),
                )
            })(),
        );
        report.check(
            "pending: a computer gets its card once it has accepted",
            (|| {
                let host = host_with(all.clone());
                expect(
                    "no card before",
                    host.pending_card(FP_LAPTOP).is_none(),
                    || "a card".into(),
                )?;
                let mut accepted = not_yet.clone();
                accepted.status = DeviceStatus::WaitingApproval;
                send_devices(
                    &host,
                    vec![connected.clone(), imac.clone(), mini.clone(), accepted],
                );
                let shown = shown_cards(&host);
                expect(
                    "a third card",
                    shown == [FP_STRANGER, FP_MAC, FP_LAPTOP],
                    || format!("{shown:?}"),
                )
            })(),
        );

        // ---- What ends a drag ----

        report.check(
            "pending: a computer that leaves while its card is dragged ends the drag",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_STRANGER)?;
                drag_card(&host, &c, cell_centre(&canvas, (-1.0, 0.0))?)?;
                expect("over the canvas", dashed_box(&canvas).is_some(), || {
                    "no dashed box".into()
                })?;
                daemon.requests(
                    || {
                        send_devices(&host, vec![connected.clone(), mini.clone()]);
                        c.simulate_release(true);
                    },
                    None,
                )?;
                lay_out_host(&host);
                expect(
                    "drag over, card gone",
                    !c.is_dragging()
                        && shown_cards(&host) == [FP_MAC]
                        && dashed_box(&canvas).is_none()
                        && host.arrange_hint_text() == HINT_IDLE
                        && !accepting(&host)
                        && !host.drag_picture().get_visible(),
                    || format!("{:?}, {:?}", shown_cards(&host), host.arrange_hint_text()),
                )
            })(),
        );
        report.check(
            "pending: stopping to be the host while a card is dragged ends the drag",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_MAC)?;
                drag_card(&host, &c, cell_centre(&canvas, (0.0, 1.0))?)?;
                daemon.requests(
                    || {
                        dev_snapshot::dispatch_event(
                            &host,
                            settings,
                            FrontendEvent::Role {
                                role: Role::Standby,
                                owner: None,
                            },
                        );
                        c.simulate_release(true);
                    },
                    None,
                )?;
                expect(
                    "no cards, no drag",
                    !c.is_dragging()
                        && shown_cards(&host).is_empty()
                        && !accepting(&host)
                        && !host.drag_picture().get_visible()
                        && visible_page(&host).as_deref() == Some("home"),
                    || format!("{:?}", shown_cards(&host)),
                )
            })(),
        );
        report.check(
            "pending: a card's drag and the canvas' own drag exclude each other",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let on_pc = centre_of(&pc.compute_bounds(&canvas).ok_or("no bounds")?);
                drag_card(&host, &c, cell_centre(&canvas, (-1.0, 0.0))?)?;
                expect(
                    "the canvas ignores presses while a card is dragged",
                    !canvas.simulate_press(on_pc),
                    || "pressed".into(),
                )?;
                // Nor does it zoom: the dashed box stays where it is.
                let before = dashed_box(&canvas).map(|b| centre_of(&b));
                canvas.simulate_zoom(1.5, on_pc);
                lay_out_host(&host);
                expect(
                    "the view stays",
                    before.is_some() && dashed_box(&canvas).map(|b| centre_of(&b)) == before,
                    || "the dashed box moved".into(),
                )?;
                c.simulate_release(false);
                lay_out_host(&host);

                expect(
                    "the canvas' own press",
                    canvas.simulate_press(on_pc),
                    || "refused".into(),
                )?;
                canvas.simulate_motion((0.0, 130.0));
                drag_card(&host, &c, cell_centre(&canvas, (-1.0, 0.0))?)?;
                expect(
                    "no landing place while a tile is dragged",
                    host.arrange_hint_text() == HINT_DRAG,
                    || host.arrange_hint_text(),
                )?;
                let sent = daemon.requests(|| c.simulate_release(true), None);
                canvas.simulate_release(false);
                sent
            })(),
        );
        report.check(
            "pending: a press on the canvas before the daemon answers takes the preview back",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let on_pc = centre_of(&pc.compute_bounds(&canvas).ok_or("no bounds")?);
                drag_card(&host, &c, cell_centre(&canvas, (-1.0, 0.0))?)?;
                daemon.requests(
                    || c.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_STRANGER.into(),
                        cell: GridCell::new(-1, 0),
                        push: None,
                    }),
                )?;
                lay_out_host(&host);
                expect(
                    "the dashed box keeps the place",
                    dashed_box(&canvas).is_some(),
                    || "no dashed box".into(),
                )?;
                // No list from the daemon yet, and the user presses a tile:
                // the canvas is theirs again, and nothing more is asked.
                let pressed = Cell::new(false);
                daemon.requests(
                    || {
                        pressed.set(canvas.simulate_press(on_pc));
                        canvas.simulate_release(false);
                    },
                    None,
                )?;
                lay_out_host(&host);
                let b = pc.compute_bounds(&canvas).ok_or("no bounds")?;
                expect(
                    "pressed, preview gone, the card still waits for its answer",
                    pressed.get()
                        && dashed_box(&canvas).is_none()
                        && near(centre_of(&b), on_pc)
                        && canvas.tile(FP_STRANGER).is_none()
                        && c.is_busy()
                        && shown_cards(&host) == [FP_STRANGER, FP_MAC],
                    || {
                        format!(
                            "pressed {}, box {:?}, cards {:?}",
                            pressed.get(),
                            dashed_box(&canvas).map(|b| centre_of(&b)),
                            shown_cards(&host)
                        )
                    },
                )
            })(),
        );
        report.check(
            "pending: a drop without an answer leaves the next card's preview alone",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let first = card(&host, FP_STRANGER)?;
                let second = card(&host, FP_MAC)?;
                drag_card(&host, &first, cell_centre(&canvas, (-1.0, 0.0))?)?;
                daemon.requests(
                    || first.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_STRANGER.into(),
                        cell: GridCell::new(-1, 0),
                        push: None,
                    }),
                )?;
                // The daemon stays silent and the next card is already
                // dragged when the first drop's 2 seconds are over.
                let below = cell_centre(&canvas, (0.0, 1.0))?;
                drag_card(&host, &second, below)?;
                let start = Instant::now();
                daemon.requests(
                    || {
                        wait_until(|| start.elapsed() > Duration::from_millis(2300));
                    },
                    None,
                )?;
                lay_out_host(&host);
                let dashed = dashed_box(&canvas).map(|b| centre_of(&b));
                expect(
                    "still dragged, the dashed box where it was",
                    second.is_dragging()
                        && dashed.is_some_and(|d| near(d, below))
                        && host.arrange_hint_text() == HINT_DROP,
                    || format!("box {dashed:?}, wanted {below:?}"),
                )?;
                daemon.requests(
                    || second.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_MAC.into(),
                        cell: GridCell::new(0, 1),
                        push: None,
                    }),
                )?;
                // Its own drop gets no answer either: the place is given
                // back after its 2 seconds.
                lay_out_host(&host);
                expect(
                    "keeps the place first",
                    dashed_box(&canvas).is_some(),
                    || "no dashed box".into(),
                )?;
                let start = Instant::now();
                daemon.requests(
                    || {
                        wait_until(|| start.elapsed() > Duration::from_millis(2300));
                    },
                    None,
                )?;
                lay_out_host(&host);
                expect(
                    "the place is given back",
                    dashed_box(&canvas).is_none(),
                    || "the dashed box is still there".into(),
                )
            })(),
        );
        report.check(
            "pending: a card picked up after an unanswered drop on the canvas sees the last arrangement",
            (|| {
                let host = host_with(all.clone());
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_MAC)?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let at = |tile: &gtk::Widget| {
                    lay_out_host(&host);
                    tile.compute_bounds(&canvas)
                        .map(|b| centre_of(&b))
                        .ok_or("no bounds")
                };
                let from = cell_centre(&canvas, (1.0, 0.0))?;
                let to = cell_centre(&canvas, (0.0, 1.0))?;
                // The canvas' own drag: the computer goes below the host,
                // and the daemon does not answer.
                expect("pressed", canvas.simulate_press(from), || "refused".into())?;
                canvas.simulate_motion((to.0 - from.0, to.1 - from.1));
                daemon.requests(
                    || canvas.simulate_release(true),
                    Some(FrontendRequest::ArrangeDrop {
                        key: FP_PC.into(),
                        cell: GridCell::new(0, 1),
                        push: None,
                    }),
                )?;
                expect("the preview keeps it there", near(at(&pc)?, to), || {
                    "not on the new cell".into()
                })?;
                // A card is picked up, not over the canvas yet.
                expect("pressed", c.simulate_press(middle(&c)), || "refused".into())?;
                c.simulate_motion((24.0, 0.0));
                let back = at(&pc)?;
                // The first drop's 2 seconds pass under the dragged card.
                let start = Instant::now();
                let waited = daemon.requests(
                    || {
                        wait_until(|| start.elapsed() > Duration::from_millis(2300));
                    },
                    None,
                );
                let still = c.is_dragging() && near(at(&pc)?, from);
                c.simulate_release(false);
                waited?;
                expect(
                    "where the daemon last said, and the card is still dragged",
                    near(back, from) && still,
                    || format!("at {back:?}, wanted {from:?}, still dragged {still}"),
                )
            })(),
        );
        report.check(
            "pending: the dragged picture is as big as a canvas tile over the canvas",
            (|| {
                // A row too long for the canvas: its tiles are scaled down.
                let mut devices: Vec<GroupTile> = (1..=6)
                    .map(|n| {
                        tile(
                            n,
                            &format!("sample-fp-row-{n}"),
                            &format!("sample-row-{n}"),
                            (n as i32, 0),
                        )
                    })
                    .collect();
                devices.push(imac.clone());
                let host = host_with(devices);
                let canvas = host.arrangement_canvas();
                let c = card(&host, FP_STRANGER)?;
                lay_out_host(&host);
                let scale = canvas.view_scale();
                expect("a scaled-down canvas", scale < 0.9, || format!("{scale}"))?;
                let picture = host.drag_picture();
                let screen = host.host_screen();
                let bounds = || {
                    picture
                        .compute_bounds(&screen)
                        .ok_or("the picture has no bounds")
                };

                expect("pressed", c.simulate_press(middle(&c)), || "refused".into())?;
                c.simulate_motion((24.0, 0.0));
                lay_out_host(&host);
                let outside = bounds()?;
                expect(
                    "natural size outside the canvas",
                    (f64::from(outside.width()) - 184.0).abs() < 0.5,
                    || format!("{}", outside.width()),
                )?;
                let to = cell_centre(&canvas, (0.0, 1.0))?;
                move_card_to(&host, &c, to)?;
                let over = bounds()?;
                let pointer = canvas
                    .compute_point(&screen, &point(to))
                    .ok_or("no common ancestor")?;
                // Pressed in its middle: the middle stays under the pointer.
                let result = expect(
                    "canvas size, under the pointer",
                    (f64::from(over.width()) - 184.0 * scale).abs() < 0.5
                        && (f64::from(over.height()) - 104.0 * scale).abs() < 0.5
                        && near(
                            centre_of(&over),
                            (f64::from(pointer.x()), f64::from(pointer.y())),
                        ),
                    || {
                        format!(
                            "{} × {} at {:?}, pointer {:?}, scale {scale}",
                            over.width(),
                            over.height(),
                            centre_of(&over),
                            (pointer.x(), pointer.y())
                        )
                    },
                );
                c.simulate_release(false);
                result
            })(),
        );

        // A menu was opened in it: without this GDK goes on waiting for a
        // frame of a window that is never on screen, and warns.
        host.destroy();

        guide_checks(report, daemon, settings);
    }

    /// The guide animation: a copy of the first card travels to the cell
    /// "Add" would use. Driven by hand here (`set_guide_manual`): the
    /// delays are fired and the progress is set by this program.
    fn guide_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        let connected = tile(1, FP_PC, "sample-office-pc", (1, 0));
        let imac = waiting(FP_STRANGER, "sample-new-imac", 61);
        let mini = waiting(FP_MAC, "sample-new-mini", 62);
        let send_devices = |window: &MainWindow, devices: Vec<GroupTile>| {
            dev_snapshot::dispatch_event(window, settings, FrontendEvent::Devices(devices));
        };
        // A host with one connected computer and nobody waiting yet.
        let fresh = |manual: bool| {
            let window = main_in(
                settings,
                Role::Host,
                None,
                vec![FrontendEvent::Devices(vec![connected.clone()])],
            );
            window.set_guide_manual(manual);
            window
        };
        let picture_shown = |window: &MainWindow| {
            let (copy, pointer) = window.guide_picture();
            copy.get_visible() || pointer.get_visible()
        };
        // Nothing of the guide is left.
        let gone = |window: &MainWindow| {
            window.guide_rounds().is_none()
                && !picture_shown(window)
                && window.arrangement_canvas().hint_cell().is_none()
                && dashed_box(&window.arrangement_canvas()).is_none()
        };
        // The pointer rests on the card until the guide plays again.
        let rest_on = |window: &MainWindow, card: &PendingCard| {
            hover(card, false);
            hover(card, true);
            window.guide_fire()
        };
        let auto_place = |window: &MainWindow| {
            let canvas = window.arrangement_canvas();
            let model: Arrangement = canvas
                .items()
                .iter()
                .map(|item| (item.key.clone(), item.cell))
                .collect();
            model.auto_place()
        };

        let host = fresh(true);
        let canvas = host.arrangement_canvas();
        let card = |fingerprint: &str| {
            host.pending_card(fingerprint)
                .ok_or_else(|| format!("no card for {fingerprint}"))
        };
        report.check("guide: nothing plays without a card", {
            expect(
                "idle",
                host.guide_waiting().is_none() && !host.guide_fire() && gone(&host),
                || "something plays".into(),
            )
        });
        report.check(
            "guide: a new card plays it three times, after a delay",
            (|| {
                send_devices(&host, vec![connected.clone(), imac.clone(), mini.clone()]);
                expect(
                    "waits first",
                    host.guide_waiting().is_some() && host.guide_rounds().is_none(),
                    || "plays at once".into(),
                )?;
                expect("the delay passes", host.guide_fire(), || {
                    "nothing waited".into()
                })?;
                expect("three rounds", host.guide_rounds() == Some(3), || {
                    format!("{:?}", host.guide_rounds())
                })
            })(),
        );
        report.check(
            "guide: the copy of the first card travels to the cell Add would use",
            (|| {
                lay_out_host(&host);
                let first = card(FP_STRANGER)?;
                let screen = host.host_screen();
                let (copy, pointer) = host.guide_picture();
                let cell = auto_place(&host);
                expect(
                    "the canvas marks that cell",
                    canvas.hint_cell() == Some(cell),
                    || format!("{:?}, wanted {cell:?}", canvas.hint_cell()),
                )?;
                let target = cell_centre(&canvas, (f64::from(cell.x), f64::from(cell.y)))?;
                host.guide_seek(0.0);
                lay_out_host(&host);
                let dashed = dashed_box(&canvas).ok_or("no dashed box")?;
                expect(
                    "dashed box on the cell",
                    near(centre_of(&dashed), target),
                    || format!("{:?}", centre_of(&dashed)),
                )?;
                let in_screen = |widget: &gtk::Widget| {
                    widget
                        .compute_bounds(&screen)
                        .map(|b| (centre_of(&b), f64::from(b.width())))
                        .ok_or("no bounds")
                };
                let start = in_screen(first.tile().upcast_ref())?.0;
                let end = canvas
                    .compute_point(&screen, &point(target))
                    .map(|p| (f64::from(p.x()), f64::from(p.y())))
                    .ok_or("no common ancestor")?;
                // On the card at first, still invisible.
                let (at, _) = in_screen(copy.upcast_ref())?;
                expect(
                    "starts on the first card",
                    near(at, start) && copy.opacity() == 0.0,
                    || format!("{at:?}, card {start:?}, opacity {}", copy.opacity()),
                )?;
                // Half-way of the journey.
                host.guide_seek(0.42);
                lay_out_host(&host);
                let (at, _) = in_screen(copy.upcast_ref())?;
                // Half the lift (8 px up) is still left there.
                let half = ((start.0 + end.0) / 2.0, (start.1 + end.1) / 2.0 - 4.0);
                expect(
                    "half-way, see-through, with the pointer on it",
                    near(at, half)
                        && copy.get_visible()
                        && pointer.get_visible()
                        && copy.opacity() > 0.5
                        && copy.opacity() < 1.0
                        && copy.name() == "sample-new-imac",
                    || format!("{at:?}, wanted {half:?}, opacity {}", copy.opacity()),
                )?;
                // Resting on the dashed box, as big as the tile it becomes.
                host.guide_seek(1.77);
                lay_out_host(&host);
                let (at, width) = in_screen(copy.upcast_ref())?;
                expect(
                    "arrives in every round",
                    near(at, end) && (width - 184.0 * canvas.view_scale()).abs() < 0.5,
                    || format!("{at:?}, wanted {end:?}, width {width}"),
                )?;
                // Above everything, but never in the pointer's way.
                let layer = copy.parent().ok_or("the copy has no parent")?;
                expect("takes no pointer", !layer.can_target(), || {
                    "the layer can be clicked".into()
                })
            })(),
        );
        report.check(
            "guide: it asks nothing of the daemon and moves nothing",
            (|| {
                lay_out_host(&host);
                let state = |window: &MainWindow| -> Result<String, String> {
                    let canvas = window.arrangement_canvas();
                    let mut out = String::new();
                    for item in canvas.items() {
                        let tile = canvas.tile(&item.key).ok_or("no tile")?;
                        let b = tile.compute_bounds(&canvas).ok_or("no bounds")?;
                        out += &format!("{} {:?} {:?}; ", item.key, item.cell, (b.x(), b.y()));
                    }
                    let cards: Vec<String> = window
                        .pending_cards()
                        .iter()
                        .map(|c| format!("{} busy={}", c.fingerprint(), c.is_busy()))
                        .collect();
                    Ok(format!("{out}{cards:?}"))
                };
                let before = state(&host)?;
                daemon.requests(
                    || {
                        for step in 0..30 {
                            host.guide_seek(f64::from(step) / 10.0);
                            lay_out_host(&host);
                        }
                    },
                    None,
                )?;
                let after = state(&host)?;
                expect("same computers, same places", before == after, || {
                    format!("{before} / {after}")
                })?;
                expect("still playing", host.guide_rounds() == Some(3), || {
                    "stopped".into()
                })
            })(),
        );
        report.check(
            "guide: it ends after its rounds and takes the dashed box away",
            {
                host.guide_seek(3.0);
                lay_out_host(&host);
                expect(
                    "gone",
                    gone(&host) && host.guide_waiting().is_none(),
                    || "something is left".into(),
                )
            },
        );
        report.check(
            "guide: a pointer resting on a card plays it once more",
            (|| {
                let c = card(FP_MAC)?;
                hover(&c, true);
                expect("waits first", host.guide_rounds().is_none(), || {
                    "plays at once".into()
                })?;
                // Leaving before the delay passed: nothing.
                hover(&c, false);
                expect("left in time", !host.guide_fire() && gone(&host), || {
                    "played".into()
                })?;
                expect("rested", rest_on(&host, &c), || "nothing waited".into())?;
                expect(
                    "one round, from the first card",
                    host.guide_rounds() == Some(1)
                        && host.guide_picture().0.name() == "sample-new-imac",
                    || format!("{:?}", host.guide_rounds()),
                )?;
                host.guide_seek(1.0);
                expect("over after one round", gone(&host), || "still there".into())
            })(),
        );
        report.check(
            "guide: pressing a card stops it at once",
            (|| {
                let c = card(FP_MAC)?;
                expect(
                    "plays",
                    rest_on(&host, &c) && host.guide_rounds().is_some(),
                    || "does not play".into(),
                )?;
                host.guide_seek(0.4);
                lay_out_host(&host);
                expect("shown", picture_shown(&host), || "no picture".into())?;
                let pressed = c.simulate_press(middle(&c));
                let stopped = gone(&host);
                // Nor does it start while the card is held or dragged.
                hover(&c, false);
                hover(&c, true);
                let waited = host.guide_fire();
                let held = gone(&host);
                c.simulate_motion((24.0, 0.0));
                let dragged = gone(&host);
                c.simulate_release(false);
                expect(
                    "gone with the press, and stays away",
                    pressed && stopped && waited && held && dragged,
                    || {
                        format!(
                            "pressed {pressed}, stopped {stopped}, held {held}, dragged {dragged}"
                        )
                    },
                )
            })(),
        );
        report.check(
            "guide: pressing a tile on the canvas stops it at once",
            (|| {
                let c = card(FP_MAC)?;
                expect(
                    "plays",
                    rest_on(&host, &c) && host.guide_rounds().is_some(),
                    || "does not play".into(),
                )?;
                lay_out_host(&host);
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                let on_pc = centre_of(&pc.compute_bounds(&canvas).ok_or("no bounds")?);
                let pressed = canvas.simulate_press(on_pc);
                let stopped = gone(&host);
                canvas.simulate_release(false);
                expect("gone", pressed && stopped, || {
                    format!("pressed {pressed}, stopped {stopped}")
                })
            })(),
        );
        report.check(
            "guide: an open menu stops it, and keeps it from starting",
            (|| {
                let c = card(FP_MAC)?;
                expect(
                    "plays",
                    rest_on(&host, &c) && host.guide_rounds().is_some(),
                    || "does not play".into(),
                )?;
                c.popup_menu();
                let stopped = c.is_menu_open() && gone(&host);
                let waited = rest_on(&host, &c);
                let quiet = gone(&host);
                if let Some(menu) = card_menu(&c) {
                    menu.set_visible(false);
                }
                expect(
                    "gone while the menu is open",
                    stopped && waited && quiet,
                    || format!("stopped {stopped}, quiet {quiet}"),
                )
            })(),
        );
        report.check(
            "guide: a change of the cards stops it",
            (|| {
                let c = card(FP_MAC)?;
                expect(
                    "plays",
                    rest_on(&host, &c) && host.guide_rounds().is_some(),
                    || "does not play".into(),
                )?;
                send_devices(&host, vec![connected.clone(), mini.clone()]);
                expect("gone", gone(&host), || "still there".into())?;
                // No card is new: nothing is about to play either.
                expect("nothing waits", host.guide_waiting().is_none(), || {
                    "a guide waits".into()
                })
            })(),
        );
        report.check(
            "guide: a window that is not on screen plays nothing",
            (|| {
                let hidden = fresh(false);
                send_devices(&hidden, vec![connected.clone(), imac.clone()]);
                expect("the delay passes", hidden.guide_fire(), || {
                    "nothing waited".into()
                })?;
                expect("nothing plays", gone(&hidden), || "plays".into())
            })(),
        );
        report.check(
            "guide: with animations off nothing moves; a resting pointer shows the dashed box",
            {
                let still = fresh(true);
                let settings_object = still.settings();
                settings_object.set_gtk_enable_animations(false);
                let result = (|| {
                    send_devices(&still, vec![connected.clone(), imac.clone()]);
                    expect("the delay passes", still.guide_fire(), || {
                        "nothing waited".into()
                    })?;
                    expect("a new card plays nothing", gone(&still), || "plays".into())?;
                    let c = still.pending_card(FP_STRANGER).ok_or("no card")?;
                    expect("rested", rest_on(&still, &c), || "nothing waited".into())?;
                    lay_out_host(&still);
                    let canvas = still.arrangement_canvas();
                    expect(
                        "only the dashed box",
                        still.guide_static_hint()
                            && still.guide_rounds().is_none()
                            && !picture_shown(&still)
                            && canvas.hint_cell() == Some(auto_place(&still))
                            && dashed_box(&canvas).is_some(),
                        || format!("hint {:?}", canvas.hint_cell()),
                    )?;
                    hover(&c, false);
                    expect("gone when the pointer leaves", gone(&still), || {
                        "still there".into()
                    })?;
                    // A press takes it away as well.
                    expect("rested", rest_on(&still, &c), || "nothing waited".into())?;
                    lay_out_host(&still);
                    let pressed = c.simulate_press(middle(&c));
                    let cleared = gone(&still) && !still.guide_static_hint();
                    c.simulate_release(false);
                    expect("gone with a press", pressed && cleared, || {
                        "still there".into()
                    })
                })();
                settings_object.set_gtk_enable_animations(true);
                result
            },
        );
        report.check(
            "guide: a tile held on the canvas keeps it waiting; it plays once the tile is let go",
            (|| {
                let busy = fresh(true);
                let canvas = busy.arrangement_canvas();
                let pc = canvas.tile(FP_PC).ok_or("no tile")?;
                // Looked up before each press: the cards take room from
                // the canvas.
                let on_pc = || {
                    lay_out_host(&busy);
                    pc.compute_bounds(&canvas)
                        .map(|b| centre_of(&b))
                        .ok_or("no bounds")
                };
                // Held, not moved yet, when the new card turns up.
                expect("pressed", canvas.simulate_press(on_pc()?), || {
                    "refused".into()
                })?;
                send_devices(&busy, vec![connected.clone(), imac.clone()]);
                expect("the delay passes", busy.guide_fire(), || {
                    "nothing waited".into()
                })?;
                expect("nothing plays while the tile is held", gone(&busy), || {
                    format!("rounds {:?}", busy.guide_rounds())
                })?;
                // A plain click ends: the guide is still owed.
                canvas.simulate_release(true);
                expect(
                    "waits again",
                    busy.guide_waiting().is_some() && gone(&busy),
                    || "nothing waits".into(),
                )?;
                // Dragged this time, before the delay passed.
                expect("pressed again", canvas.simulate_press(on_pc()?), || {
                    "refused".into()
                })?;
                canvas.simulate_motion((0.0, 130.0));
                let waited = busy.guide_fire();
                let c = busy.pending_card(FP_STRANGER).ok_or("no card")?;
                let rested = rest_on(&busy, &c);
                // The dashed box on the canvas is the dragged tile's own.
                let quiet = busy.guide_rounds().is_none()
                    && !picture_shown(&busy)
                    && canvas.hint_cell().is_none();
                expect(
                    "nothing plays while the tile is dragged",
                    waited && rested && quiet,
                    || format!("waited {waited}, rested {rested}, quiet {quiet}"),
                )?;
                hover(&c, false);
                canvas.simulate_release(false);
                expect("the delay passes", busy.guide_fire(), || {
                    "nothing waited after the drag".into()
                })?;
                lay_out_host(&busy);
                expect(
                    "three rounds, with the dashed box",
                    busy.guide_rounds() == Some(3) && canvas.hint_cell().is_some(),
                    || format!("rounds {:?}", busy.guide_rounds()),
                )?;
                busy.guide_seek(3.0);
                // Played: a later press on the canvas owes nothing.
                let pressed = canvas.simulate_press(on_pc()?);
                canvas.simulate_release(false);
                expect("pressed once more", pressed, || "refused".into())?;
                expect(
                    "nothing waits after it played",
                    busy.guide_waiting().is_none() && gone(&busy),
                    || "a guide waits".into(),
                )
            })(),
        );
        report.check(
            "guide: it does not play any more once a computer was dragged in",
            (|| {
                let taught = fresh(true);
                send_devices(&taught, vec![connected.clone(), imac.clone()]);
                let canvas = taught.arrangement_canvas();
                let c = taught.pending_card(FP_STRANGER).ok_or("no card")?;
                drag_card(&taught, &c, cell_centre(&canvas, (-1.0, 0.0))?)?;
                daemon.requests(
                    || c.simulate_release(true),
                    Some(FrontendRequest::AllowDeviceAt {
                        fingerprint: FP_STRANGER.into(),
                        cell: GridCell::new(-1, 0),
                        push: None,
                    }),
                )?;
                // The daemon adds it; later another computer turns up.
                let added = tile(2, FP_STRANGER, "sample-new-imac", (-1, 0));
                send_devices(&taught, vec![connected.clone(), added.clone()]);
                send_devices(&taught, vec![connected.clone(), added, mini.clone()]);
                let waited = taught.guide_fire();
                expect("a new card plays nothing", waited && gone(&taught), || {
                    format!("waited {waited}, rounds {:?}", taught.guide_rounds())
                })?;
                let c = taught.pending_card(FP_MAC).ok_or("no card")?;
                expect(
                    "nor does a resting pointer",
                    rest_on(&taught, &c) && gone(&taught),
                    || format!("rounds {:?}", taught.guide_rounds()),
                )
            })(),
        );
        // A menu was opened in it, see `pending_checks`.
        host.destroy();
    }

    // ---- Settings window ----

    fn ask_switch(settings: &gtk::Window) -> Result<gtk::Switch, String> {
        let row = descendants(settings)
            .into_iter()
            .filter_map(|w| w.downcast::<adw::ActionRow>().ok())
            .find(|r| r.title() == "Ask before joining a host")
            .ok_or("no row \"Ask before joining a host\"")?;
        descendants(&row)
            .into_iter()
            .find_map(|w| w.downcast::<gtk::Switch>().ok())
            .ok_or_else(|| "the row has no switch".into())
    }

    fn settings_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        let main = MainWindow::default();
        dev_snapshot::forward_requests(settings, &main);

        let switch = match ask_switch(settings) {
            Ok(s) => s,
            Err(e) => {
                report.check("settings: ask-before-join switch exists", Err(e));
                return;
            }
        };
        report.check("settings: switch starts off", {
            expect("off", !switch.is_active(), || "on".into())
        });
        for on in [true, false] {
            report.check(
                &format!("settings: toggling the switch to {on} sends SetRequireJoinConfirm({on})"),
                daemon.requests(
                    || switch.set_active(on),
                    Some(FrontendRequest::SetRequireJoinConfirm(on)),
                ),
            );
        }
        for on in [true, false] {
            report.check(
                &format!("settings: RequireJoinConfirm({on}) event updates the switch silently"),
                daemon
                    .requests(
                        || {
                            dev_snapshot::dispatch_event(
                                &main,
                                settings,
                                FrontendEvent::RequireJoinConfirm(on),
                            )
                        },
                        None,
                    )
                    .and_then(|()| {
                        expect(
                            "switch shows the event's value",
                            switch.is_active() == on,
                            || format!("active={}", switch.is_active()),
                        )
                    })
                    .and_then(|()| {
                        expect(
                            "main window knows it too",
                            main.require_join_confirm() == on,
                            || format!("{}", main.require_join_confirm()),
                        )
                    }),
            );
        }

        let client_row = || {
            descendants(settings)
                .into_iter()
                .find(|w| w.type_().name() == "ClientRow")
                .and_then(|w| w.downcast::<adw::ExpanderRow>().ok())
        };
        report.check("settings: expand_client expands that row", {
            match client_row() {
                None => Err("no connection row".into()),
                Some(row) => {
                    let before = row.is_expanded();
                    let found = dev_snapshot::expand_client(settings, 0);
                    expect(
                        "row collapsed before, expanded after",
                        !before && found && row.is_expanded(),
                        || format!("before={before} found={found} after={}", row.is_expanded()),
                    )
                }
            }
        });
        report.check(
            "settings: expand_client on an unknown handle does nothing",
            {
                expect(
                    "returns false",
                    !dev_snapshot::expand_client(settings, 99),
                    || "returned true".into(),
                )
            },
        );
    }

    // ---- Events to screens ----

    // ---- New versions ----

    const NEW_VERSION: &str = "0.21.0";

    /// A version that is offered to this computer and `others`.
    fn update_view(others: &[(&str, UpdatePlan)]) -> UpdateView {
        let computer = |name: &str, plan| UpdateComputer {
            key: name.into(),
            name: name.into(),
            this: false,
            version: Some("0.20.0".into()),
            plan,
            in_run: false,
            stage: ComputerStage::Idle,
            percent: 0,
            error: None,
            needs_permission: false,
        };
        let mut computers = vec![UpdateComputer {
            this: true,
            ..computer("sample-this-computer", UpdatePlan::Update)
        }];
        computers.extend(others.iter().map(|(name, plan)| computer(name, *plan)));
        UpdateView {
            current: "0.20.0".into(),
            auto_check: true,
            support: UpdateSupport::Yes,
            check: UpdateCheck::Available,
            offer: Some(UpdateOffer {
                version: NEW_VERSION.into(),
                published: "2026-12-25".into(),
                notes: [("en".to_owned(), "sample-notes".to_owned())].into(),
                page: "https://example.invalid/roamkey".into(),
                skipped: false,
            }),
            lead: UpdateLead::Here,
            computers,
            run: None,
        }
    }

    /// This computer and two others in the middle of an update; `failed` of
    /// them, counted from the last, have a problem.
    fn update_run(phase: UpdatePhase, stage: ComputerStage, failed: usize) -> UpdateView {
        let others = [
            ("sample-office-pc", UpdatePlan::Update),
            ("sample-mac-mini", UpdatePlan::Update),
        ];
        let mut view = update_view(&others);
        for (i, computer) in view.computers.iter_mut().rev().enumerate() {
            computer.in_run = true;
            computer.stage = stage;
            if i < failed {
                computer.stage = ComputerStage::Failed;
                computer.error = Some(UpdateError::NoSpace);
            }
        }
        view.run = Some(UpdateRun {
            version: NEW_VERSION.into(),
            started_by: None,
            phase,
        });
        view
    }

    fn update_event(view: &UpdateView) -> FrontendEvent {
        FrontendEvent::Update(Box::new(view.clone()))
    }

    /// The buttons of the update card the user can see, in their order.
    fn update_buttons(window: &MainWindow) -> Vec<String> {
        let card = window.update_card();
        if !card.get_visible() {
            return Vec::new();
        }
        descendants(&card)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .filter(|b| b.get_visible() && b.parent().is_some_and(|p| p.get_visible()))
            .filter_map(|b| b.label().map(Into::into))
            .collect()
    }

    fn update_button(window: &MainWindow, text: &str) -> Result<gtk::Button, String> {
        let shown = update_buttons(window);
        expect("button is shown", shown.iter().any(|b| b == text), || {
            format!("{text:?} is not in {shown:?}")
        })?;
        buttons_labelled(&window.update_card(), text)
            .into_iter()
            .find(|b| b.get_visible())
            .ok_or_else(|| format!("no button {text:?}"))
    }

    fn update_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        let start = || FrontendRequest::StartUpdate {
            version: NEW_VERSION.into(),
        };
        let skip = || FrontendRequest::SkipUpdate {
            version: NEW_VERSION.into(),
        };
        let ready = ComputerStage::Ready;
        let blocked = |failed| update_run(UpdatePhase::Blocked, ready, failed);
        let group = [
            ("sample-office-pc", UpdatePlan::Update),
            ("sample-mac-mini", UpdatePlan::Offline),
        ];
        // What the card offers for a view, and what each button sends.
        type Buttons = Vec<(&'static str, Option<FrontendRequest>)>;
        let cases: Vec<(&str, UpdateView, Buttons)> = vec![
            (
                "one computer",
                update_view(&[]),
                vec![
                    ("What's New", None),
                    ("Skip This Version", Some(skip())),
                    ("Update", Some(start())),
                ],
            ),
            (
                "a group",
                update_view(&group),
                vec![
                    ("Skip This Version", Some(skip())),
                    ("Update All", Some(start())),
                ],
            ),
            (
                "preparing",
                update_run(UpdatePhase::Preparing, ComputerStage::Downloading, 0),
                vec![("Cancel", Some(FrontendRequest::CancelUpdate))],
            ),
            (
                "waiting for files",
                update_run(UpdatePhase::WaitingForFiles, ready, 0),
                vec![("Cancel", Some(FrontendRequest::CancelUpdate))],
            ),
            (
                "one computer not ready",
                blocked(1),
                vec![
                    ("Download Page", None),
                    ("Cancel", Some(FrontendRequest::CancelUpdate)),
                    (
                        "Update the Others First",
                        Some(FrontendRequest::UpdateWithoutFailed),
                    ),
                    ("Try Again", Some(FrontendRequest::RetryUpdate)),
                ],
            ),
            (
                "no computer ready",
                blocked(3),
                vec![
                    ("Download Page", None),
                    ("Cancel", Some(FrontendRequest::CancelUpdate)),
                    ("Try Again", Some(FrontendRequest::RetryUpdate)),
                ],
            ),
            (
                "countdown",
                update_run(UpdatePhase::Countdown { secs: 5 }, ready, 0),
                vec![("Cancel", Some(FrontendRequest::CancelUpdate))],
            ),
            (
                "installing",
                update_run(UpdatePhase::Installing, ComputerStage::Installing, 0),
                vec![],
            ),
            (
                "all updated",
                update_run(UpdatePhase::Finished, ComputerStage::Done, 0),
                vec![("Got It", Some(FrontendRequest::DismissUpdateResult))],
            ),
            (
                "one not updated",
                update_run(UpdatePhase::Finished, ComputerStage::Done, 1),
                vec![
                    ("Download Page", None),
                    ("Got It", Some(FrontendRequest::DismissUpdateResult)),
                    ("Try Again", Some(start())),
                ],
            ),
        ];
        for role in [Role::Standby, Role::Host, Role::Member] {
            let owner = (role == Role::Member).then(owner);
            let window = main_in(settings, role, owner, vec![]);
            for (name, view, buttons) in &cases {
                let show = || {
                    dev_snapshot::dispatch_event(&window, settings, update_event(view));
                };
                let mut result = daemon.requests(show, None);
                // The page would really open.
                for (text, request) in buttons.iter().filter(|(t, _)| *t != "Download Page") {
                    result = result.and_then(|()| {
                        let button = update_button(&window, text)?;
                        daemon
                            .requests(|| button.emit_clicked(), request.clone())
                            .map_err(|e| format!("{text:?} {e}"))
                    });
                }
                result = result.and_then(|()| {
                    let wanted: Vec<&str> = buttons.iter().map(|(text, _)| *text).collect();
                    let mut shown = update_buttons(&window);
                    // "What's New" was clicked above, or is not in `buttons`.
                    shown.retain(|b| b != "What's New" && b != "Show Less");
                    let same = shown
                        .iter()
                        .eq(wanted.iter().filter(|b| **b != "What's New"));
                    expect("buttons", same, || format!("{shown:?}, not {wanted:?}"))
                });
                report.check(&format!("update, {role:?}: {name}"), result);
            }
            window.destroy();
        }

        let window = main_in(settings, Role::Standby, None, vec![]);
        let dispatch = |event| dev_snapshot::dispatch_event(&window, settings, event);

        report.check(
            "update: the text takes the place of the screen and gives it back",
            {
                dispatch(update_event(&update_view(&[])));
                let screen = descendants(&window)
                    .into_iter()
                    .find(|w| w.is::<gtk::Stack>())
                    .ok_or("no stack".to_owned());
                let state = |shown: bool, screen: &gtk::Widget| {
                    expect("screen", screen.get_visible() == shown, || {
                        format!("visible is {}", !shown)
                    })
                };
                screen.and_then(|screen| {
                    state(true, &screen)?;
                    update_button(&window, "What's New")?.emit_clicked();
                    state(false, &screen)?;
                    update_button(&window, "Show Less")?.emit_clicked();
                    state(true, &screen)
                })
            },
        );

        report.check(
            "update: a button stays the same widget while the view changes",
            {
                let countdown = |secs| {
                    let phase = UpdatePhase::Countdown { secs };
                    dispatch(update_event(&update_run(phase, ready, 0)));
                    update_button(&window, "Cancel")
                };
                countdown(9).and_then(|before| {
                    let after = countdown(8)?;
                    expect("same button", before == after, || "another one".into())
                })
            },
        );

        // Seen: once per version, and again when it comes back into view.
        let seen = |version: &str| FrontendRequest::UpdateSeen {
            version: version.into(),
        };
        let mut view = update_view(&[]);
        dispatch(update_event(&view));
        window.set_guide_manual(true);
        report.check("update: a version on screen is reported as seen once", {
            daemon
                .requests(|| dispatch(update_event(&view)), Some(seen(NEW_VERSION)))
                .and_then(|()| daemon.requests(|| dispatch(update_event(&view)), None))
        });
        view.offer.as_mut().expect("an offer").version = "0.22.0".into();
        report.check("update: the next version is reported again", {
            daemon.requests(|| dispatch(update_event(&view)), Some(seen("0.22.0")))
        });
        report.check("update: a running update is not reported", {
            let run = update_run(UpdatePhase::Preparing, ready, 0);
            daemon.requests(|| dispatch(update_event(&run)), None)
        });
        window.set_guide_manual(false);

        // A version the user does not want to be reminded of.
        view.offer.as_mut().expect("an offer").skipped = true;
        report.check("update: a skipped version does not show", {
            dispatch(update_event(&view));
            let shown = window.update_card().get_visible();
            expect("card", !shown, || "is shown".into())
        });
        settings_update_checks(report, daemon, settings, &window, &mut view);
        dispatch(FrontendEvent::QuitForUpdate);
        report.check("update: QuitForUpdate asks the daemon for nothing", {
            daemon.requests(|| dispatch(FrontendEvent::QuitForUpdate), None)
        });
        window.destroy();
    }

    /// The rows in the "About" group. `window` belongs to `settings`, and
    /// `view` has a version that was skipped.
    fn settings_update_checks(
        report: &mut Report,
        daemon: &mut Daemon,
        settings: &gtk::Window,
        window: &MainWindow,
        view: &mut UpdateView,
    ) {
        let row = |title: &str| {
            descendants(settings)
                .into_iter()
                .filter_map(|w| w.downcast::<adw::ActionRow>().ok())
                .find(|r| r.title() == title)
                .ok_or_else(|| format!("no row {title:?}"))
        };
        let subtitle_is = |wanted: &str| {
            // The row parses markup.
            let subtitle = row("New Version")?.subtitle().unwrap_or_default();
            let subtitle = subtitle.replace("&apos;", "'");
            expect("result", subtitle == wanted, || format!("{subtitle:?}"))
        };
        report.check("settings: a skipped version is still found", {
            subtitle_is("RoamKey 0.22.0 is available")
        });
        report.check(
            "settings: \"Check Now\" sends CheckForUpdate and shows it",
            {
                button_labelled(settings, "Check Now").and_then(|b| {
                    daemon.requests(|| b.emit_clicked(), Some(FrontendRequest::CheckForUpdate))?;
                    let shown = window.update_card().get_visible();
                    expect("card", shown, || "is not shown".into())?;
                    // Skipped again: nothing changes for the daemon.
                    let skip = update_button(window, "Skip This Version")?;
                    let version = "0.22.0".to_owned();
                    let request = FrontendRequest::SkipUpdate { version };
                    daemon.requests(|| skip.emit_clicked(), Some(request))?;
                    let shown = window.update_card().get_visible();
                    expect("card", !shown, || "is still shown".into())
                })
            },
        );
        for (check, wanted) in [
            (UpdateCheck::Checking, "Checking…"),
            (UpdateCheck::UpToDate, "You have the newest version"),
            (
                UpdateCheck::Failed(UpdateError::NoInfo),
                "Couldn't check for a new version\nNo answer from GitHub, Gitee or roamkey.ai. Check the internet connection",
            ),
        ] {
            view.check = check;
            dev_snapshot::dispatch_event(window, settings, update_event(view));
            report.check(&format!("settings: {check:?} is told"), subtitle_is(wanted));
        }

        let switch = row("Check for new versions automatically").and_then(|row| {
            descendants(&row)
                .into_iter()
                .find_map(|w| w.downcast::<gtk::Switch>().ok())
                .ok_or_else(|| "the row has no switch".into())
        });
        for on in [false, true] {
            report.check(
                &format!("settings: turning checks to {on} asks the daemon"),
                {
                    switch.clone().and_then(|s| {
                        daemon.requests(
                            || s.set_active(on),
                            Some(FrontendRequest::SetUpdateCheck(on)),
                        )
                    })
                },
            );
        }
        report.check("settings: the daemon's value is shown silently", {
            view.auto_check = false;
            switch.and_then(|s| {
                let show = || dev_snapshot::dispatch_event(window, settings, update_event(view));
                daemon.requests(show, None)?;
                expect("off", !s.is_active(), || "on".into())
            })
        });
        report.check("settings: no rows without release keys", {
            view.support = UpdateSupport::NoKeys;
            dev_snapshot::dispatch_event(window, settings, update_event(view));
            row("New Version").and_then(|r| expect("row", !r.get_visible(), || "is shown".into()))
        });
    }

    fn page_checks(report: &mut Report, settings: &gtk::Window) {
        let window = MainWindow::default();
        dev_snapshot::forward_requests(settings, &window);
        dev_snapshot::dispatch_event(&window, settings, event_identity());
        for (name, role, owner, page, size) in [
            ("standby", Role::Standby, None, "home", (400, 500)),
            ("host", Role::Host, None, "host", (900, 580)),
            ("member", Role::Member, Some(owner()), "member", (400, 500)),
        ] {
            dev_snapshot::dispatch_event(&window, settings, FrontendEvent::Role { role, owner });
            report.check(
                &format!("role {name}: page {page}, window {}x{}", size.0, size.1),
                {
                    let got = (visible_page(&window), window.default_size());
                    expect(
                        "page and size",
                        got.0.as_deref() == Some(page) && got.1 == size,
                        || format!("{got:?}"),
                    )
                    .and_then(|()| {
                        expect("role is remembered", window.role() == role, || {
                            format!("{:?}", window.role())
                        })
                    })
                },
            );
        }
    }

    // ---- Real wallpapers (V13) and frosted glass ----

    fn sample_picture(shade: u8) -> Picture {
        let rgb: Vec<u8> = (0..64 * 40 * 3).map(|i| (i % 200) as u8 ^ shade).collect();
        let jpeg = gdk_pixbuf::Pixbuf::from_bytes(
            &glib::Bytes::from_owned(rgb),
            gdk_pixbuf::Colorspace::Rgb,
            false,
            8,
            64,
            40,
            64 * 3,
        )
        .save_to_bufferv("jpeg", &[])
        .expect("encode a sample picture");
        Picture::new(jpeg).expect("a small JPEG")
    }

    /// Let pictures that are being prepared finish: until `done`, or for a
    /// while when that never comes.
    fn wait_until(done: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        // Wakes the loop up even when nothing else happens.
        let tick =
            glib::timeout_add_local(Duration::from_millis(20), || glib::ControlFlow::Continue);
        while !done() && Instant::now() < deadline {
            glib::MainContext::default().iteration(true);
        }
        tick.remove();
        done()
    }

    /// Long enough for a sample picture, for checking that none appears.
    fn wait_a_moment() {
        let start = Instant::now();
        wait_until(|| start.elapsed() > Duration::from_millis(700));
    }

    fn pointer(tile: &DeviceTile, enters: bool) {
        let controllers = tile.observe_controllers();
        for controller in controllers.iter::<glib::Object>().flatten() {
            if let Ok(motion) = controller.downcast::<gtk::EventControllerMotion>() {
                if enters {
                    motion.emit_by_name::<()>("enter", &[&5.0f64, &5.0f64]);
                } else {
                    motion.emit_by_name::<()>("leave", &[]);
                }
            }
        }
    }

    fn picture_checks(report: &mut Report, settings: &gtk::Window) {
        let main = main_in(settings, Role::Standby, None, vec![]);
        let send = |event| dev_snapshot::dispatch_event(&main, settings, event);
        let picture = |fingerprint: &str, picture: Option<Picture>| {
            send(FrontendEvent::WallpaperPicture {
                fingerprint: fingerprint.into(),
                picture,
            })
        };
        let canvas = main.arrangement_canvas();
        let on_canvas = |key: &str| canvas.tile(key).and_downcast::<DeviceTile>();
        let shown = |key: &str| on_canvas(key).is_some_and(|t| t.shows_picture());
        let big: Vec<DeviceTile> = descendants(&main)
            .into_iter()
            .filter(|w| w.has_css_class("hero"))
            .filter_map(|w| w.downcast().ok())
            .collect();
        let state = |tile: &DeviceTile| (tile.shows_picture(), tile.frost());
        let expect_state = |what: &str, tile: &DeviceTile, want: (bool, f64)| {
            expect(what, state(tile) == want, || {
                format!("(picture, frost) is {:?}, expected {want:?}", state(tile))
            })
        };

        // The home and member screens' own tiles.
        let own = expect("big tiles", big.len() == 2, || big.len().to_string())
            .and_then(|()| {
                pointer(&big[0], true);
                expect_state("hover without a picture", &big[0], (false, 0.0))
            })
            .and_then(|()| {
                pointer(&big[0], false);
                picture(FP_LOCAL, Some(sample_picture(0)));
                expect(
                    "own picture on both",
                    wait_until(|| big.iter().all(DeviceTile::shows_picture)),
                    || "not shown".into(),
                )
            });
        report.check(
            "pictures: V13 of this computer reaches home and member",
            own,
        );
        if big.len() != 2 {
            return;
        }
        let hover = expect_state("before", &big[0], (true, 0.0))
            .and_then(|()| {
                pointer(&big[0], true);
                expect_state("pointer on it", &big[0], (true, 1.0))
            })
            .and_then(|()| expect_state("the other tile", &big[1], (true, 0.0)))
            .and_then(|()| {
                pointer(&big[0], false);
                expect_state("pointer gone", &big[0], (true, 0.0))
            });
        report.check(
            "pictures: the pointer turns a tile into frosted glass",
            hover,
        );

        // The picture comes first, the computer after it.
        send(FrontendEvent::Role {
            role: Role::Host,
            owner: None,
        });
        picture(FP_PC, Some(sample_picture(1)));
        let devices = || {
            FrontendEvent::Devices(vec![
                tile(1, FP_PC, "sample-pc", (1, 0)),
                tile(2, FP_MAC, "sample-mac", (-1, 0)),
            ])
        };
        send(devices());
        let early = expect("picture", wait_until(|| shown(FP_PC)), || "missing".into())
            .and_then(|()| expect("host", wait_until(|| shown(FP_LOCAL)), || "missing".into()))
            .and_then(|()| expect("other tile", !shown(FP_MAC), || "has a picture".into()));
        report.check(
            "pictures: one that comes before the device list is kept",
            early,
        );
        let Some(pc) = on_canvas(FP_PC) else { return };

        // Dragging: the canvas marks the tile it holds.
        let drag = {
            pointer(&pc, true);
            expect_state("hover", &pc, (true, 1.0))
                .and_then(|()| {
                    pc.add_css_class("lifted");
                    expect_state("while dragged", &pc, (true, 0.0))
                })
                .and_then(|()| {
                    pc.remove_css_class("lifted");
                    expect_state("dropped", &pc, (true, 1.0))
                })
        };
        report.check("pictures: a dragged tile stays clear", drag);

        // The pointer is still on the tile here.
        send(devices());
        let repeated = expect_state("same list", &pc, (true, 1.0));
        report.check("pictures: a new device list changes nothing", repeated);

        picture(FP_PC, None);
        let none = expect_state("after None", &pc, (false, 0.0));
        report.check(
            "pictures: V13 without a picture brings the colours back",
            none,
        );
        pointer(&pc, false);

        // Gone again before it was ready, and one that cannot be decoded.
        picture(FP_PC, Some(sample_picture(2)));
        picture(FP_PC, None);
        let broken = Picture::new(vec![0xff, 0xd8, 0xff, 0, 1, 2]).expect("looks like a JPEG");
        picture(FP_MAC, Some(broken));
        wait_a_moment();
        let late = expect("withdrawn", !shown(FP_PC), || "still appeared".into())
            .and_then(|()| expect("damaged", !shown(FP_MAC), || "appeared".into()));
        report.check("pictures: withdrawn and damaged ones never appear", late);

        // The daemon says when a picture is gone and does not repeat one it
        // still has: a gap in the list or in the role must not lose any.
        picture(FP_PC, Some(sample_picture(3)));
        let arrived = wait_until(|| shown(FP_PC));
        send(FrontendEvent::Devices(vec![]));
        send(devices());
        let listed = expect("before", arrived, || "missing".into()).and_then(|()| {
            expect("back in the list", wait_until(|| shown(FP_PC)), || {
                "lost".into()
            })
        });
        for role in [Role::Standby, Role::Host] {
            send(FrontendEvent::Role { role, owner: None });
        }
        let kept = listed.and_then(|()| {
            let back = wait_until(|| shown(FP_PC) && shown(FP_LOCAL));
            expect("host again", back, || "lost".into())
        });
        report.check("pictures: a gap in the list or role loses none", kept);
        send(FrontendEvent::Devices(vec![]));
        picture(FP_PC, None);
        send(devices());
        wait_a_moment();
        let gone = expect("removed", !shown(FP_PC), || "still there".into());
        report.check("pictures: a removed computer leaves none behind", gone);

        dev_snapshot::forget_pictures(&main);
        let restarted = expect(
            "after a restart",
            !shown(FP_LOCAL) && !big.iter().any(DeviceTile::shows_picture),
            || "still there".into(),
        )
        .and_then(|()| {
            picture(FP_LOCAL, Some(sample_picture(0)));
            expect("sent again", wait_until(|| shown(FP_LOCAL)), || {
                "missing".into()
            })
        });
        report.check("pictures: a restarted daemon starts over", restarted);
        main.destroy();
    }

    // ---- Changing the language ----

    /// Changing the language while windows are open.
    ///
    /// Nothing here lists translations: a message that a language does not
    /// have yet shows in English, and the checks expect it to be translated
    /// as soon as it is in that language's files.
    mod switch {
        use std::{
            collections::HashMap,
            net::SocketAddr,
            time::{Duration, Instant},
        };

        use adw::prelude::*;
        use gtk::glib;
        use roamkey_i18n::{
            Choice, FluentArgs, Language, current_language, translate, translate_in,
        };
        use roamkey_ipc::{IncomingPeerConfig, RemoteHostState, RunningApp};

        use super::*;

        /// SC-004.
        const LIMIT: Duration = Duration::from_secs(1);

        type Build = fn() -> gtk::Window;

        const SCREENS: &[(&str, Build)] = &[
            ("home", || home(vec![], JoinPrompt::None)),
            ("home, no network", || {
                let window = MainWindow::default();
                window.upcast()
            }),
            ("home, choose a host", || {
                let hosts = vec![
                    host_info(FP_OFFICE, "sample-office-imac", 21),
                    host_info(FP_STRANGER, "sample-office-imac", 22),
                ];
                home(hosts, JoinPrompt::Choose)
            }),
            ("home, stranger host", || {
                home(
                    vec![host_info(FP_STRANGER, "sample-gaming-desktop", 22)],
                    JoinPrompt::Confirm {
                        fingerprint: FP_STRANGER.into(),
                        handed_over: false,
                    },
                )
            }),
            ("home, reconnect", || {
                home(
                    vec![host_info(FP_OFFICE, "sample-office-imac", 21)],
                    JoinPrompt::Reconnect {
                        fingerprint: FP_OFFICE.into(),
                    },
                )
            }),
            ("host, discovering", || {
                host(vec![], vec![FrontendEvent::DiscoveryStarted])
            }),
            ("host, nothing found", || host(vec![], vec![finished(0, 0)])),
            ("host, computers", || {
                host(devices(), vec![finished(2, 1)]).upcast()
            }),
            ("host, notice", || {
                let rejected = FrontendEvent::ArrangeRejected { key: FP_PC.into() };
                host(devices(), vec![finished(0, 0), rejected])
            }),
            ("remove dialog", || {
                let host = host_window(devices(), vec![]);
                host.remove_dialog(FP_PC).upcast()
            }),
            ("member, connected", || {
                member(OwnerStatus::Connected, TakeOverStatus::Available)
            }),
            ("member, waiting", || {
                member(OwnerStatus::Online, TakeOverStatus::InProgress)
            }),
            ("member, host offline", || {
                let blocked = TakeOverStatus::Unavailable(TakeOverBlock::HostOffline);
                member(OwnerStatus::Offline, blocked)
            }),
            ("member, take-over failed", || {
                let failed = TakeOverStatus::Failed(TakeOverFailure::NoAnswer);
                member(OwnerStatus::Connected, failed)
            }),
            ("update, one computer", || {
                updating(Role::Standby, update_view(&[]), true)
            }),
            ("update, group", || {
                let manual = UpdatePlan::Manual;
                let mut view = update_view(&[
                    ("sample-1", UpdatePlan::Update),
                    ("sample-2", UpdatePlan::Offline),
                    ("sample-3", UpdatePlan::TooOld),
                    ("sample-4", manual(UpdateSupport::Platform)),
                    ("sample-5", manual(UpdateSupport::DiskImage)),
                    ("sample-6", manual(UpdateSupport::NotWritable)),
                    ("sample-7", manual(UpdateSupport::NotInstalled)),
                ]);
                view.computers[0].plan = UpdatePlan::Current;
                updating(Role::Host, view, false)
            }),
            ("update, on the host", || {
                let lead = UpdateLead::Host {
                    name: "sample-office-imac".into(),
                };
                let view = UpdateView {
                    lead,
                    ..update_view(&[])
                };
                updating(Role::Member, view, false)
            }),
            ("update, preparing", || {
                let mut view = update_run(UpdatePhase::Preparing, ComputerStage::Checking, 0);
                view.computers[1].stage = ComputerStage::Downloading;
                view.computers[1].percent = 4;
                view.computers[2].stage = ComputerStage::Idle;
                updating(Role::Host, view, false)
            }),
            ("update, waiting", || {
                let phase = UpdatePhase::WaitingForFiles;
                updating(
                    Role::Host,
                    update_run(phase, ComputerStage::Ready, 0),
                    false,
                )
            }),
            ("update, blocked", || {
                let phase = UpdatePhase::Blocked;
                updating(
                    Role::Host,
                    update_run(phase, ComputerStage::Ready, 1),
                    false,
                )
            }),
            ("update, countdown", || {
                let phase = UpdatePhase::Countdown { secs: 3 };
                updating(
                    Role::Host,
                    update_run(phase, ComputerStage::Ready, 0),
                    false,
                )
            }),
            ("update, installing", || {
                let phase = UpdatePhase::Installing;
                let mut view = update_run(phase, ComputerStage::Installing, 0);
                if let Some(run) = &mut view.run {
                    run.started_by = Some("sample-office-imac".into());
                }
                updating(Role::Member, view, false)
            }),
            ("update, done", || {
                let phase = UpdatePhase::Finished;
                updating(Role::Host, update_run(phase, ComputerStage::Done, 0), false)
            }),
            ("update, results", || {
                let phase = UpdatePhase::Finished;
                let mut view = update_run(phase, ComputerStage::Done, 1);
                view.computers[1].needs_permission = true;
                updating(Role::Host, view, false)
            }),
            ("settings, new version", || settings_with(update_view(&[]))),
            ("settings, check failed", || {
                settings_with(UpdateView {
                    check: UpdateCheck::Failed(UpdateError::BadInfo),
                    ..update_view(&[])
                })
            }),
            ("settings, empty", || {
                dev_snapshot::main_window(vec![], HashMap::new(), "sample-this-computer", FP_LOCAL)
            }),
            ("lock recovery, locked", || lock(RemoteHostState::Locked)),
            ("lock recovery, unavailable", || {
                lock(RemoteHostState::Unavailable)
            }),
            ("lock recovery, unlocked", || {
                lock(RemoteHostState::Unlocked)
            }),
            ("fingerprint", || dev_snapshot::fingerprint_window(None)),
            ("authorization", || {
                dev_snapshot::authorization_window(FP_STRANGER)
            }),
            ("clipboard privacy", || {
                let app = RunningApp {
                    display_name: "sample-notes".into(),
                    identifier: "com.example.sample-notes".into(),
                    icon_png: None,
                };
                dev_snapshot::clipboard_privacy_window(vec![app.identifier.clone()], vec![app])
            }),
            ("clipboard privacy, empty", || {
                dev_snapshot::clipboard_privacy_window(vec![], vec![])
            }),
            #[cfg(target_os = "macos")]
            ("permissions, missing", || {
                permissions(dev_snapshot::PermissionsScreen::Waiting {
                    accessibility: false,
                    input_monitoring: true,
                })
            }),
            #[cfg(target_os = "macos")]
            ("permissions, restarting", || {
                permissions(dev_snapshot::PermissionsScreen::Relaunching)
            }),
            #[cfg(target_os = "macos")]
            ("permissions, reopen", || {
                permissions(dev_snapshot::PermissionsScreen::ReopenManually)
            }),
            #[cfg(target_os = "macos")]
            ("permissions, restart offered", || {
                permissions(dev_snapshot::PermissionsScreen::RestartOffered)
            }),
        ];

        fn main_window(events: Vec<FrontendEvent>) -> MainWindow {
            let window = MainWindow::default();
            window.handle_event(&event_identity());
            for event in &events {
                window.handle_event(event);
            }
            window
        }

        fn home(hosts: Vec<HostInfo>, prompt: JoinPrompt) -> gtk::Window {
            main_window(vec![FrontendEvent::NearbyHosts { hosts, prompt }]).upcast()
        }

        fn finished(new_devices: u32, awaiting_approval: u32) -> FrontendEvent {
            FrontendEvent::DiscoveryFinished {
                new_devices,
                awaiting_approval,
            }
        }

        /// One tile per status, two of them with the same name, and one
        /// that cannot be reached.
        fn devices() -> Vec<GroupTile> {
            use DeviceStatus::*;
            let mut unreachable = tile(4, "sample-fp-far", "sample-far", (2, 0));
            unreachable.reachable = false;
            let mut devices = vec![
                tile(1, FP_PC, "sample-office-pc", (1, 0)),
                tile(2, FP_MAC, "sample-mac-mini", (0, 1)),
                tile(3, "sample-fp-twin", "sample-mac-mini", (-1, 0)),
                unreachable,
            ];
            devices[0].status = Offline;
            devices[1].status = Connecting;
            devices[2].status = Disconnected;
            for (n, status) in [(5, WaitingConfirm), (6, WaitingApproval)] {
                let key = format!("sample-fp-new-{n}");
                let mut waiting = tile(n, &key, &format!("sample-new-{n}"), (0, 0));
                waiting.cell = None;
                waiting.status = status;
                devices.push(waiting);
            }
            devices
        }

        fn host_window(devices: Vec<GroupTile>, events: Vec<FrontendEvent>) -> MainWindow {
            let role = FrontendEvent::Role {
                role: Role::Host,
                owner: None,
            };
            let first = vec![role, FrontendEvent::Devices(devices)];
            main_window(first.into_iter().chain(events).collect())
        }

        fn host(devices: Vec<GroupTile>, events: Vec<FrontendEvent>) -> gtk::Window {
            host_window(devices, events).upcast()
        }

        fn member(status: OwnerStatus, takeover: TakeOverStatus) -> gtk::Window {
            let owner = Some(OwnerInfo { status, ..owner() });
            let role = Role::Member;
            main_window(vec![
                FrontendEvent::Role { role, owner },
                FrontendEvent::TakeOver(takeover),
            ])
            .upcast()
        }

        fn updating(role: Role, view: UpdateView, expanded: bool) -> gtk::Window {
            let owner = (role == Role::Member).then(owner);
            let window = main_window(vec![
                FrontendEvent::Role { role, owner },
                update_event(&view),
            ]);
            if expanded {
                window.update_card().expand();
            }
            window.upcast()
        }

        fn settings_with(view: UpdateView) -> gtk::Window {
            let window =
                dev_snapshot::main_window(vec![], HashMap::new(), "sample-this-computer", FP_LOCAL);
            dev_snapshot::dispatch_event(&MainWindow::default(), &window, update_event(&view));
            window
        }

        fn lock(state: RemoteHostState) -> gtk::Window {
            let addr = SocketAddr::from(([192, 0, 2, 21], 4252));
            dev_snapshot::lock_recovery_window(addr, state)
        }

        #[cfg(target_os = "macos")]
        fn permissions(screen: dev_snapshot::PermissionsScreen) -> gtk::Window {
            dev_snapshot::permissions_window(screen)
        }

        /// The settings window with one computer in each direction.
        pub fn settings() -> gtk::Window {
            let ip = net(40).expect("ip");
            let config = ClientConfig {
                hostname: Some("sample-peer.local".into()),
                pos: Position::Right,
                ..ClientConfig::default()
            };
            let state = ClientState {
                ips: [ip].into_iter().collect(),
                dns_ips: vec![ip],
                latencies: [(ip, Some(1_800))].into_iter().collect(),
                peer_commit: Some(*b"00000000"),
                file_transfer_supported: Some(false),
                ..ClientState::default()
            };
            let incoming = IncomingPeerConfig {
                description: "sample-laptop".into(),
                last_addr: Some("192.0.2.41".into()),
                last_hostname: Some("sample-laptop.local".into()),
                clipboard_send: true,
                ..IncomingPeerConfig::default()
            };
            dev_snapshot::main_window(
                vec![(0, config, state)],
                HashMap::from([(FP_STRANGER.to_owned(), incoming)]),
                "sample-this-computer",
                FP_LOCAL,
            )
        }

        // ---- What a window shows ----

        /// A text of a window: which widget, what of it, and the text.
        type Shown = (String, &'static str, String);

        /// Everything the program puts into `window`, and which entry of a
        /// list is selected.
        fn shown(window: &gtk::Window) -> Vec<Shown> {
            let mut out = Vec::new();
            for widget in descendants(window) {
                let place = describe(&widget);
                let mut add = |what, text: String| {
                    if !text.is_empty() {
                        out.push((place.clone(), what, text));
                    }
                };
                if let Some(text) = label_text(&widget) {
                    add("text", text);
                }
                if let Some(text) = widget.tooltip_text() {
                    add("tooltip", text.into());
                }
                if let Some(title) = widget.downcast_ref::<gtk::Window>().and_then(|w| w.title()) {
                    add("window title", title.into());
                }
                if let Some(row) = widget.downcast_ref::<adw::ComboRow>() {
                    add("selected", row.selected().to_string());
                    let list = row.model().and_downcast::<gtk::StringList>();
                    let items = list
                        .iter()
                        .flat_map(|l| (0..l.n_items()).map(|i| l.string(i)));
                    for item in items.flatten() {
                        add("list entry", item.into());
                    }
                }
                // The menus of the tiles and of the cards waiting below.
                let name = widget.type_().name();
                if name == "RoamKeyDeviceTile" || name == "RoamKeyPendingCard" {
                    for (label, ..) in menu_items(&widget) {
                        add("menu item", label);
                    }
                }
            }
            out
        }

        /// The widget's type, with the closest `id` of the `.ui` files.
        fn describe(widget: &gtk::Widget) -> String {
            let name = std::iter::successors(Some(widget.clone()), |w| w.parent()).find_map(|w| {
                let id = w.dynamic_cast_ref::<gtk::Buildable>()?.buildable_id()?;
                (!id.is_empty() && !id.starts_with("___")).then_some(id)
            });
            format!("{}#{}", widget.type_().name(), name.unwrap_or_default())
        }

        // ---- Messages ----

        /// The literal parts of a message around its variables.
        struct Pattern(Vec<String>);

        impl Pattern {
            fn new(text: &str) -> Self {
                let mut parts = Vec::new();
                let mut rest = text;
                while let Some((before, after)) = rest.split_once("{$") {
                    parts.push(before.to_owned());
                    rest = after.split_once('}').map_or("", |(_, after)| after);
                }
                parts.push(rest.to_owned());
                Pattern(parts)
            }

            /// Messages that are little more than variables fit anything. A
            /// Chinese, Japanese or Korean character says as much as two
            /// letters.
            fn is_telling(&self) -> bool {
                let letters = self.0.iter().flat_map(|p| p.chars());
                let weight = |c: char| match c {
                    '\u{2e80}'.. if c.is_alphabetic() => 2,
                    c if c.is_alphabetic() => 1,
                    _ => 0,
                };
                self.0.len() == 1 || letters.map(weight).sum::<u32>() >= 4
            }

            fn matches(&self, text: &str) -> bool {
                let [first, middle @ .., last] = self.0.as_slice() else {
                    return self.0[0] == text;
                };
                let Some(mut rest) = text
                    .strip_prefix(first.as_str())
                    .and_then(|t| t.strip_suffix(last.as_str()))
                else {
                    return false;
                };
                for part in middle {
                    match rest.split_once(part.as_str()) {
                        Some((_, after)) => rest = after,
                        None => return false,
                    }
                }
                true
            }
        }

        /// Without the marks around variables in right-to-left languages.
        fn plain(text: &str) -> String {
            text.replace(['\u{2068}', '\u{2069}'], "")
        }

        /// All messages of the windows. Notifications (`notify.ftl`) and
        /// native menus (`shell.ftl`) never show up in one.
        fn message_keys() -> Vec<String> {
            let dir =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roamkey-i18n/locales/en");
            let mut keys = Vec::new();
            for area in ["main", "settings", "peers", "dialogs", "update"] {
                let path = dir.join(format!("{area}.ftl"));
                let source = std::fs::read_to_string(&path)
                    .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
                let ids = source
                    .lines()
                    .filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase()))
                    .filter_map(|l| l.split_once('='));
                keys.extend(ids.map(|(id, _)| id.trim().to_owned()));
            }
            keys
        }

        /// What the messages look like in one language.
        struct Messages {
            lang: Language,
            patterns: Vec<(String, Pattern)>,
        }

        impl Messages {
            fn new(lang: Language, keys: &[String]) -> Self {
                let mut patterns = Vec::new();
                for key in keys {
                    // Numbers are called `n` and `m`, and the text may
                    // depend on them; the windows here only count to 4.
                    // Without a value Fluent leaves "{$name}" in the text.
                    let mut texts = vec![translate_in(lang, key, None)];
                    if texts[0].contains("{$n}") || texts[0].contains("{$m}") {
                        for (n, m) in (0..=4).flat_map(|n| (0..=4).map(move |m| (n, m))) {
                            let mut args = FluentArgs::new();
                            args.set("n", n);
                            args.set("m", m);
                            texts.push(translate_in(lang, key, Some(&args)));
                        }
                        texts.sort();
                        texts.dedup();
                    }
                    patterns.extend(
                        texts
                            .iter()
                            .map(|text| (key.clone(), Pattern::new(&plain(text)))),
                    );
                }
                Messages { lang, patterns }
            }

            /// The message `text` is made from.
            fn find(&self, text: &str) -> Option<&str> {
                self.patterns
                    .iter()
                    .find(|(_, p)| p.is_telling() && p.matches(text))
                    .map(|(key, _)| key.as_str())
            }
        }

        /// The texts in one property: lines of a tooltip, items of a list.
        fn lines(text: &str) -> Vec<String> {
            plain(text)
                .lines()
                .map(|line| line.trim_start_matches("•  ").to_owned())
                .collect()
        }

        /// Data that is not translated. All sample names, addresses and the
        /// build information can be told by these parts.
        fn is_data(text: &str) -> bool {
            const DATA: [&str; 4] = ["sample-", "192.0.2.", "rustc", "example.invalid"];
            DATA.iter().any(|part| text.contains(part))
                || !text.chars().any(char::is_alphabetic)
                || Language::ALL.iter().any(|l| l.autonym() == text)
        }

        /// Texts of `shown` in a language shown `before`, or that do not come
        /// from the language files at all.
        fn wrong_language(shown: &[Shown], before: &[Messages], now: &Messages) -> Vec<String> {
            // GTK's own texts, in the language GTK picked at the start: the
            // search field in lists and the button that closes a notice.
            const GTK_PARTS: [&str; 2] = ["#search_entry", "#close_button"];
            let mut wrong = Vec::new();
            for (place, what, text) in shown {
                if GTK_PARTS.iter().any(|id| place.ends_with(id)) {
                    continue;
                }
                for text in lines(text) {
                    if now.find(&text).is_some() {
                        continue;
                    }
                    let old = before
                        .iter()
                        .filter(|m| m.lang != now.lang)
                        .find_map(|m| Some((m.lang.tag(), m.find(&text)?)));
                    if let Some((lang, key)) = old {
                        wrong.push(format!("{place} {what} {text:?} is {key} in {lang}"));
                    } else if !is_data(&text) {
                        wrong.push(format!("{place} {what} {text:?} is not a message"));
                    }
                }
            }
            wrong
        }

        fn first_difference(open: &[Shown], new: &[Shown]) -> Result<(), String> {
            let differs = open.iter().zip(new).find(|(a, b)| a != b);
            match differs {
                Some((a, b)) => Err(format!("open {a:?}, new {b:?}")),
                None => expect("number of texts", open.len() == new.len(), || {
                    let longer = if open.len() > new.len() { open } else { new };
                    let extra = &longer[open.len().min(new.len())];
                    format!("open {}, new {}: {extra:?}", open.len(), new.len())
                }),
            }
        }

        /// The canvas stands for the desk and is never mirrored; everything
        /// around it follows the language.
        fn check_direction(window: &gtk::Window, lang: Language) -> Result<(), String> {
            let expected = if lang.is_rtl() {
                gtk::TextDirection::Rtl
            } else {
                gtk::TextDirection::Ltr
            };
            expect("window direction", window.direction() == expected, || {
                format!("{:?}", window.direction())
            })?;
            for canvas in descendants(window)
                .iter()
                .filter(|w| w.type_().name() == "RoamKeyArrangementCanvas")
            {
                expect(
                    "canvas is not mirrored",
                    canvas.direction() == gtk::TextDirection::Ltr,
                    || format!("{:?}", canvas.direction()),
                )?;
            }
            Ok(())
        }

        fn destroy(window: gtk::Window) {
            if let Some(parent) = window.transient_for() {
                parent.destroy();
            }
            window.destroy();
        }

        /// Run whatever became due.
        fn drain() {
            let main_context = glib::MainContext::default();
            while main_context.iteration(false) {}
        }

        // ---- Checks ----

        pub fn checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
            dev_snapshot::set_language("en");
            // The settings window is the one that can send requests.
            let mut open: Vec<(&str, gtk::Window, Build)> =
                vec![("settings", settings.clone(), self::settings)];
            for (name, build) in SCREENS {
                let window = build();
                if let Some(main) = window.downcast_ref::<MainWindow>() {
                    dev_snapshot::forward_requests(settings, main);
                }
                open.push((name, window, *build));
            }

            let keys = message_keys();
            let mut before = vec![Messages::new(Language::En, &keys)];
            for lang in [Language::ZhHans, Language::Ar, Language::En] {
                let tag = lang.tag();
                // A notice goes away by itself after some seconds, which can
                // be before its turn comes; switch with a fresh one.
                for (name, window, build) in &mut open {
                    if *name == "host, notice" {
                        destroy(std::mem::replace(window, build()));
                    }
                }
                let mut took = Duration::ZERO;
                let sent = daemon.requests(
                    || {
                        let began = Instant::now();
                        dev_snapshot::set_language(tag);
                        drain();
                        took = began.elapsed();
                    },
                    None,
                );
                report.check(&format!("switch S03 {tag}: refreshing sends nothing"), sent);
                report.check(
                    &format!(
                        "switch S02 {tag}: {} windows in {} ms",
                        open.len(),
                        took.as_millis()
                    ),
                    expect("at most one second", took <= LIMIT, || format!("{took:?}")),
                );
                let messages = Messages::new(lang, &keys);
                for (name, window, build) in &open {
                    let texts = shown(window);
                    let new = build();
                    let same = first_difference(&texts, &shown(&new));
                    destroy(new);
                    let wrong = wrong_language(&texts, &before, &messages);
                    let result = same
                        .and_then(|()| {
                            expect("language of every text", wrong.is_empty(), || {
                                wrong.join("; ")
                            })
                        })
                        .and_then(|()| check_direction(window, lang));
                    report.check(&format!("switch S01 {tag}: {name}"), result);
                }
                before.push(messages);
            }

            language_row_checks(report, daemon, settings);
            for (_, window, _) in open {
                destroy(window);
            }
            dev_snapshot::set_language("en");
        }

        fn language_row(settings: &gtk::Window) -> Result<adw::ComboRow, String> {
            let title = translate("language-title", None);
            descendants(settings)
                .into_iter()
                .filter_map(|w| w.downcast::<adw::ComboRow>().ok())
                .find(|r| r.title() == title)
                .ok_or_else(|| format!("no row {title:?}"))
        }

        /// Entry of the language list for `choice`.
        fn entry(choice: Choice) -> String {
            match choice {
                Choice::System => translate("language-follow-system", None),
                Choice::Fixed(lang) => lang.autonym().to_owned(),
            }
        }

        fn selected_entry(row: &adw::ComboRow) -> String {
            row.selected_item()
                .and_downcast::<gtk::StringObject>()
                .map(|s| s.string().into())
                .unwrap_or_default()
        }

        /// Picking a language, and one that comes from the daemon.
        fn language_row_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
            let main = MainWindow::default();
            let row = match language_row(settings) {
                Ok(row) => row,
                Err(e) => return report.check("switch S03: language list", Err(e)),
            };
            let stored = |choice: Choice, answer: bool| {
                let language = choice.to_config().map(str::to_owned);
                let event = FrontendEvent::UiLanguage { language, answer };
                dev_snapshot::dispatch_event(&main, settings, event);
                drain();
            };
            let is_shown = |choice: Choice| {
                expect(
                    "language in use and selected entry",
                    roamkey_i18n::choice() == choice && selected_entry(&row) == entry(choice),
                    || {
                        format!(
                            "{:?} ({}), {:?}",
                            roamkey_i18n::choice(),
                            current_language().tag(),
                            selected_entry(&row)
                        )
                    },
                )
            };
            for choice in [
                Choice::Fixed(Language::Ja),
                Choice::Fixed(Language::Ar),
                Choice::System,
            ] {
                let wanted = entry(choice);
                let list = row.model().and_downcast::<gtk::StringList>();
                let position = list.and_then(|l| {
                    (0..l.n_items()).find(|i| l.string(*i).is_some_and(|s| s == wanted))
                });
                let Some(position) = position else {
                    report.check(
                        &format!("switch S03: pick {wanted}"),
                        Err("not in the list".into()),
                    );
                    continue;
                };
                let value = choice.to_config().map(str::to_owned);
                let previous = roamkey_i18n::choice();
                let picked = daemon
                    .requests(
                        || {
                            row.set_selected(position);
                            drain();
                        },
                        Some(FrontendRequest::SetUiLanguage(value.clone())),
                    )
                    // A Sync with the old value may come before the answer.
                    .and_then(|()| daemon.requests(|| stored(previous, false), None))
                    .and_then(|()| is_shown(choice))
                    // Nothing more comes, neither now nor after the answer.
                    .and_then(|()| daemon.requests(|| stored(choice, true), None))
                    .and_then(|()| is_shown(choice));
                report.check(
                    &format!("switch S03: picking {wanted} sends SetUiLanguage({value:?}) once"),
                    picked,
                );
            }
            for choice in [Choice::Fixed(Language::De), Choice::System] {
                let received = daemon
                    .requests(|| stored(choice, false), None)
                    .and_then(|()| is_shown(choice));
                report.check(
                    &format!("switch S04: a stored {choice:?} shows up and sends nothing"),
                    received,
                );
            }
        }
    }
}

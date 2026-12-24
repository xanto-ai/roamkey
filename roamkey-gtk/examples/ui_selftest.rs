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
    use gtk::{gdk_pixbuf, gio, glib};
    use roamkey_gtk::{
        BuildInfo, dev_snapshot,
        dev_snapshot::{ArrangementCanvas, DeviceTile, MainWindow},
    };
    use roamkey_ipc::arrangement::{Arrangement, Cell as GridCell, DropTarget};
    use roamkey_ipc::picture::Picture;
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
            approval_checks(&mut report, &mut daemon, &settings);
            settings_checks(&mut report, &mut daemon, &settings);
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

    /// "New computers found": Allow sends Q14, Ignore sends Q15, and the
    /// rows stay until the daemon sends a new list.
    fn approval_checks(report: &mut Report, daemon: &mut Daemon, settings: &gtk::Window) {
        let waiting = |fingerprint: &str, name: &str, last: u8| GroupTile {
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
        };
        let connected = tile(1, FP_PC, "sample-office-pc", (1, 0));
        let devices = vec![
            connected.clone(),
            waiting(FP_STRANGER, "sample-new-imac", 61),
            waiting(FP_MAC, "sample-new-mini", 62),
        ];
        let host = main_in(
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
        );
        report.check("approval: two rows, each with Allow and Ignore", {
            let (allow, ignore) = (
                buttons_labelled(&host, "Allow"),
                buttons_labelled(&host, "Ignore"),
            );
            expect("two of each", allow.len() == 2 && ignore.len() == 2, || {
                format!("{} Allow, {} Ignore", allow.len(), ignore.len())
            })
            .and_then(|()| {
                expect(
                    "Allow is the suggested action",
                    allow.iter().all(|b| b.has_css_class("suggested-action"))
                        && ignore.iter().all(|b| !b.has_css_class("suggested-action")),
                    || "css classes".into(),
                )
            })
        });
        report.check("approval: waiting computers have no tile in the grid", {
            expect(
                "no named tile",
                tile_named(&host, "sample-new-imac").is_err()
                    && tile_named(&host, "sample-new-mini").is_err()
                    && tile_named(&host, "sample-office-pc").is_ok(),
                || "a waiting computer is drawn as a tile".into(),
            )
        });
        report.check("approval: first row's Allow sends AllowDevice", {
            let allow = buttons_labelled(&host, "Allow");
            allow
                .first()
                .ok_or_else(|| "no Allow button".to_string())
                .and_then(|b| {
                    daemon.requests(
                        || b.emit_clicked(),
                        Some(FrontendRequest::AllowDevice(FP_STRANGER.into())),
                    )
                })
        });
        report.check("approval: second row's Ignore sends IgnoreDevice", {
            let ignore = buttons_labelled(&host, "Ignore");
            ignore
                .get(1)
                .ok_or_else(|| "no second Ignore button".to_string())
                .and_then(|b| {
                    daemon.requests(
                        || b.emit_clicked(),
                        Some(FrontendRequest::IgnoreDevice(FP_MAC.into())),
                    )
                })
        });
        report.check("approval: both rows stay until the next device list", {
            let (allow, ignore) = (
                buttons_labelled(&host, "Allow"),
                buttons_labelled(&host, "Ignore"),
            );
            expect(
                "rows and greyed buttons",
                allow.len() == 2
                    && ignore.len() == 2
                    && allow.iter().chain(&ignore).all(|b| !b.is_sensitive()),
                || format!("{} Allow, {} Ignore", allow.len(), ignore.len()),
            )
        });
        let none_new_shown = |window: &MainWindow| {
            descendants(window).iter().any(|w| {
                w.property::<bool>("visible")
                    && label_text(w).is_some_and(|t| t == "No new computers nearby")
            })
        };
        report.check("approval: no \"nothing new\" line next to waiting rows", {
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
        report.check("approval: the line comes back once nobody is waiting", {
            dev_snapshot::dispatch_event(
                &host,
                settings,
                FrontendEvent::Devices(vec![connected.clone()]),
            );
            expect("line shown", none_new_shown(&host), || {
                "still hidden".into()
            })
        });
        // The previous list dropped the rows, so the click marks are gone.
        let both = vec![
            connected.clone(),
            waiting(FP_STRANGER, "sample-new-imac", 61),
            waiting(FP_MAC, "sample-new-mini", 62),
        ];
        let count = |window: &MainWindow| buttons_labelled(window, "Allow").len();
        report.check(
            "approval: a list with both computers brings both rows back",
            {
                dev_snapshot::dispatch_event(&host, settings, FrontendEvent::Devices(both.clone()));
                let allow = buttons_labelled(&host, "Allow");
                expect(
                    "two clickable rows",
                    allow.len() == 2 && allow.iter().all(|b| b.is_sensitive()),
                    || format!("{} Allow", allow.len()),
                )
            },
        );
        report.check("approval: a clicked row greys out", {
            let allow = buttons_labelled(&host, "Allow");
            allow
                .first()
                .ok_or_else(|| "no Allow button".to_string())
                .and_then(|b| {
                    daemon.requests(
                        || b.emit_clicked(),
                        Some(FrontendRequest::AllowDevice(FP_STRANGER.into())),
                    )
                })
                .and_then(|()| {
                    let (allow, ignore) = (
                        buttons_labelled(&host, "Allow"),
                        buttons_labelled(&host, "Ignore"),
                    );
                    expect(
                        "first row grey, second still clickable",
                        !allow[0].is_sensitive()
                            && !ignore[0].is_sensitive()
                            && allow[1].is_sensitive(),
                        || "sensitivity".into(),
                    )
                })
        });
        // The 5 s recovery is not waited for here; its rule is the pure
        // function `approval_clickable`, covered by unit tests.
        report.check(
            "approval: a list that still waits for it keeps the row grey",
            {
                dev_snapshot::dispatch_event(&host, settings, FrontendEvent::Devices(both.clone()));
                let allow = buttons_labelled(&host, "Allow");
                expect(
                    "two rows, first grey",
                    allow.len() == 2 && !allow[0].is_sensitive() && allow[1].is_sensitive(),
                    || format!("{} Allow", count(&host)),
                )
            },
        );
        report.check("approval: a list without the computer removes its row", {
            dev_snapshot::dispatch_event(
                &host,
                settings,
                FrontendEvent::Devices(vec![
                    connected.clone(),
                    waiting(FP_MAC, "sample-new-mini", 62),
                ]),
            );
            expect("one row left", count(&host) == 1, || {
                format!("{} Allow", count(&host))
            })
        });
        report.check(
            "approval: a list without any waiting computer removes all rows",
            {
                dev_snapshot::dispatch_event(
                    &host,
                    settings,
                    FrontendEvent::Devices(vec![connected.clone()]),
                );
                expect(
                    "rows gone",
                    count(&host) == 0 && buttons_labelled(&host, "Ignore").is_empty(),
                    || "rows still there".into(),
                )
            },
        );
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
                if widget.type_().name() == "RoamKeyDeviceTile" {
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
            for area in ["main", "settings", "peers", "dialogs"] {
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

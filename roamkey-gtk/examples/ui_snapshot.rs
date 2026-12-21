//! Development tool: render a RoamKey screen with fake data to a PNG
//! without showing anything on screen.
//!
//! ```sh
//! cargo run -p roamkey-gtk --example ui_snapshot -- list
//! cargo run -p roamkey-gtk --example ui_snapshot -- <screen> <out.png> [width height] [--dark] [--scale N] [--lang en|zh-CN]
//! ```
//!
//! Nothing here starts the daemon, opens the IPC socket, takes the GUI
//! single-instance lock, reads or writes the user's config, or creates a
//! menu bar / status item. The bundled glyph fonts are staged into a
//! private temporary cache directory that is removed on exit.
//!
//! How it stays invisible: GTK only produces render nodes for mapped
//! widgets, so the window really is presented. On macOS the process is
//! switched to the "prohibited" activation policy (no Dock icon, can never
//! become the active app, so it cannot take keyboard focus) and the native
//! window is made fully transparent and click-through before it is
//! ordered in. The rendered frame is then re-rendered offscreen with the
//! window's own GSK renderer and saved with `gdk::Texture::save_to_png`.
//!
//! Adding a screen: write a `fn my_screen() -> gtk::Window` that builds the
//! UI with fake data (use `roamkey_gtk::dev_snapshot` for crate-private
//! widgets), then add one line to [`SCREENS`].

use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use adw::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use roamkey_gtk::{BuildInfo, dev_snapshot, dev_snapshot::MainWindow};
use roamkey_ipc::{
    ClientConfig, ClientState, DeviceOs, DeviceStatus, DeviceTile as GroupTile, FrontendEvent,
    HostInfo, IncomingPeerConfig, JoinPrompt, LocalIdentity, OwnerInfo, OwnerStatus, Position,
    Role,
};

/// One renderable screen.
struct Screen {
    name: &'static str,
    about: &'static str,
    /// Size used when the command line does not give one.
    size: (i32, i32),
    build: fn() -> gtk::Window,
}

/// Screen registry: name → builder. Add new screens here.
const SCREENS: &[Screen] = &[
    Screen {
        name: "main-window",
        about: "Main window: two outgoing computers (first expanded), one incoming authorization",
        size: (600, 2600),
        build: main_window,
    },
    Screen {
        name: "launch-at-login-on",
        about: "Main window after a LaunchAtLogin(true) event (General group shows the switch on)",
        size: (600, 1100),
        build: launch_at_login_on,
    },
    Screen {
        name: "launch-at-login-off",
        about: "Main window after a LaunchAtLogin(false) event",
        size: (600, 1100),
        build: launch_at_login_off,
    },
    Screen {
        name: "settings-ask-before-join-on",
        about: "Settings window after RequireJoinConfirm(true): the \"ask before joining\" switch is on",
        size: (600, 2600),
        build: settings_ask_before_join_on,
    },
    Screen {
        name: "settings-ask-before-join-off",
        about: "Settings window after RequireJoinConfirm(false): the \"ask before joining\" switch is off",
        size: (600, 2600),
        build: settings_ask_before_join_off,
    },
    Screen {
        name: "file-gates",
        about: "File switches: outgoing and incoming rows expanded, peers support file transfer",
        size: (600, 2300),
        build: file_gates,
    },
    Screen {
        name: "file-gates-peer-unsupported",
        about: "File switches when the peer doesn't support file transfer (outgoing and incoming)",
        size: (600, 2300),
        build: file_gates_peer_unsupported,
    },
    Screen {
        name: "file-gates-local-unsupported",
        about: "File switches when this computer doesn't support file transfer",
        size: (600, 2300),
        build: file_gates_local_unsupported,
    },
    Screen {
        name: "home",
        about: "Main window, home screen (standby): name, address, Make This the Host",
        size: (400, 500),
        build: home,
    },
    Screen {
        name: "home-no-network",
        about: "Home screen without a LAN address",
        size: (400, 500),
        build: home_no_network,
    },
    Screen {
        name: "home-choose-host",
        about: "Home screen with the card: several hosts nearby, choose one",
        size: (400, 500),
        build: home_choose_host,
    },
    Screen {
        name: "home-stranger-host",
        about: "Home screen with the card: join an unknown host instead?",
        size: (400, 500),
        build: home_stranger_host,
    },
    Screen {
        name: "home-reconnect",
        about: "Home screen with the card: reconnect to the host after Disconnect",
        size: (400, 500),
        build: home_reconnect,
    },
    Screen {
        name: "host-discovering",
        about: "Host screen while discovering (rings pinned to one frame), one computer found so far",
        size: (900, 580),
        build: host_discovering,
    },
    Screen {
        name: "host-four-devices",
        about: "Host screen after a round: four computers right, left, bottom, top",
        size: (900, 580),
        build: host_four_devices,
    },
    Screen {
        name: "host-no-devices",
        about: "Host screen after the first round found nothing: three troubleshooting tips",
        size: (900, 580),
        build: host_no_devices,
    },
    Screen {
        name: "host-none-new",
        about: "Host screen after a later round found nothing new",
        size: (900, 580),
        build: host_none_new,
    },
    Screen {
        name: "host-waiting-arrangement",
        about: "Host screen: four sides taken, one computer waiting to be arranged, one waiting to accept",
        size: (900, 580),
        build: host_waiting_arrangement,
    },
    Screen {
        name: "host-approval-one",
        about: "Host screen: one computer waiting to be allowed (New computers found section)",
        size: (900, 580),
        build: host_approval_one,
    },
    Screen {
        name: "host-approval-two",
        about: "Host screen: one connected computer, two waiting to be allowed",
        size: (900, 580),
        build: host_approval_two,
    },
    Screen {
        name: "host-approval-same-name",
        about: "Host screen: one connected computer, two waiting to be allowed with the same name",
        size: (900, 580),
        build: host_approval_same_name,
    },
    Screen {
        name: "host-found-awaiting",
        about: "Host screen: round found 2 new computers, both waiting to be allowed",
        size: (900, 580),
        build: host_found_awaiting,
    },
    Screen {
        name: "host-found-some-awaiting",
        about: "Host screen: round found 2 new computers, 1 waiting to be allowed",
        size: (900, 580),
        build: host_found_some_awaiting,
    },
    Screen {
        name: "member-waiting-for-host",
        about: "Member screen: the host is online but has not connected (waiting, allow hint)",
        size: (400, 500),
        build: member_waiting_for_host,
    },
    Screen {
        name: "host-offline-device",
        about: "Host screen: one computer offline, one disconnected, one connecting",
        size: (900, 580),
        build: host_offline_device,
    },
    Screen {
        name: "host-same-name",
        about: "Host screen: two computers with the same name get the address suffix",
        size: (900, 580),
        build: host_same_name,
    },
    Screen {
        name: "host-tile-menu",
        about: "Host screen with the menu of the right-hand computer open",
        size: (900, 580),
        build: host_tile_menu,
    },
    Screen {
        name: "member-connected",
        about: "Member screen: connected to the host, Disconnect",
        size: (400, 500),
        build: member_connected,
    },
    Screen {
        name: "member-host-offline",
        about: "Member screen: the host is offline",
        size: (400, 500),
        build: member_host_offline,
    },
    Screen {
        name: "member-stranger-host",
        about: "Member screen with the card: join an unknown host instead?",
        size: (400, 500),
        build: member_stranger_host,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-none",
        about: "macOS permissions guide: nothing granted yet",
        size: (560, 380),
        build: permissions_none,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-accessibility-only",
        about: "macOS permissions guide: Accessibility granted, Input Monitoring missing",
        size: (560, 380),
        build: permissions_accessibility_only,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-input-monitoring-only",
        about: "macOS permissions guide: Input Monitoring granted, Accessibility missing",
        size: (560, 380),
        build: permissions_input_monitoring_only,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-all",
        about: "macOS permissions guide: everything granted, restarting by itself",
        size: (560, 380),
        build: permissions_all,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-all-reopen",
        about: "macOS permissions guide: everything granted, development build must be reopened",
        size: (560, 380),
        build: permissions_all_reopen,
    },
    #[cfg(target_os = "macos")]
    Screen {
        name: "permissions-restart-offered",
        about: "macOS permissions guide: Accessibility granted, Input Monitoring still off, manual restart offered",
        size: (560, 380),
        build: permissions_restart_offered,
    },
];

/// Fake commit used for both the local build and the matching peer, so
/// the version indicator renders in its "matched" state.
const FAKE_COMMIT: &[u8; 8] = b"33c9312a";

fn main_window() -> gtk::Window {
    let lan = |last: u8| IpAddr::V4(Ipv4Addr::new(192, 168, 1, last));

    let studio_ip = lan(20);
    let studio = (
        0,
        ClientConfig {
            hostname: Some("studio-mac.local".into()),
            pos: Position::Right,
            clipboard_send: true,
            clipboard_receive: true,
            ..ClientConfig::default()
        },
        ClientState {
            active: true,
            alive: true,
            dns_ips: vec![studio_ip],
            ips: HashSet::from([studio_ip]),
            latencies: HashMap::from([(studio_ip, Some(1_800))]),
            peer_commit: Some(*FAKE_COMMIT),
            ..ClientState::default()
        },
    );

    let office_ip = lan(42);
    let office = (
        1,
        ClientConfig {
            hostname: Some("office-pc".into()),
            pos: Position::Left,
            ..ClientConfig::default()
        },
        ClientState {
            dns_ips: vec![office_ip],
            ips: HashSet::from([office_ip]),
            ..ClientState::default()
        },
    );

    let authorized = HashMap::from([(
        "3f:9a:c2:71:0b:5e:d4:88:16:ae:27:c9:40:f3:6b:12:8d:e5:a0:39:74:c6:1f:b2:5d:08:e7:93:2a:6c:b1:4f"
            .to_string(),
        IncomingPeerConfig {
            description: "MacBook Air".into(),
            last_addr: Some("192.0.2.31".into()),
            last_hostname: Some("macbook-air.local".into()),
            clipboard_receive: true,
            clipboard_send: true,
            ..IncomingPeerConfig::default()
        },
    )]);

    let window = dev_snapshot::main_window(
        vec![studio, office],
        authorized,
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    expand_first(&window, "ClientRow");
    window
}

const FILE_GATES_FINGERPRINT: &str = "3f:9a:c2:71:0b:5e:d4:88:16:ae:27:c9:40:f3:6b:12:8d:e5:a0:39:74:c6:1f:b2:5d:08:e7:93:2a:6c:b1:4f";

/// Shared builder for the `file-gates*` screens: one outgoing computer
/// and one incoming authorization, both expanded, file switches on.
fn file_gates_window(
    outgoing_support: Option<bool>,
    incoming_support: Option<bool>,
    local_supported: bool,
) -> gtk::Window {
    let ip = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));
    let client = (
        0,
        ClientConfig {
            hostname: Some("studio-mac.local".into()),
            pos: Position::Right,
            clipboard_send: true,
            clipboard_receive: true,
            file_send: true,
            file_receive: true,
            ..ClientConfig::default()
        },
        ClientState {
            active: true,
            alive: true,
            dns_ips: vec![ip],
            ips: HashSet::from([ip]),
            latencies: HashMap::from([(ip, Some(1_800))]),
            peer_commit: Some(*FAKE_COMMIT),
            file_transfer_supported: outgoing_support,
            ..ClientState::default()
        },
    );
    let authorized = HashMap::from([(
        FILE_GATES_FINGERPRINT.to_string(),
        IncomingPeerConfig {
            description: "MacBook Air".into(),
            last_addr: Some("192.0.2.31".into()),
            last_hostname: Some("macbook-air.local".into()),
            clipboard_receive: true,
            clipboard_send: true,
            file_send: true,
            file_receive: true,
            ..IncomingPeerConfig::default()
        },
    )]);
    let window = dev_snapshot::main_window(
        vec![client],
        authorized,
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    dev_snapshot::set_incoming_peer_file_transfer(
        &window,
        FILE_GATES_FINGERPRINT,
        incoming_support,
    );
    dev_snapshot::set_local_file_transfer(&window, local_supported);
    expand_first(&window, "ClientRow");
    expand_first(&window, "KeyRow");
    window
}

fn launch_at_login_window(enabled: bool) -> gtk::Window {
    let window = dev_snapshot::main_window(
        Vec::new(),
        HashMap::new(),
        "my-mac.local",
        "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5",
    );
    dev_snapshot::set_launch_at_login(&window, enabled);
    window
}

fn launch_at_login_on() -> gtk::Window {
    launch_at_login_window(true)
}

fn launch_at_login_off() -> gtk::Window {
    launch_at_login_window(false)
}

fn settings_ask_before_join_window(enabled: bool) -> gtk::Window {
    let window = main_window();
    dev_snapshot::set_require_join_confirm(&window, enabled);
    window
}

fn settings_ask_before_join_on() -> gtk::Window {
    settings_ask_before_join_window(true)
}

fn settings_ask_before_join_off() -> gtk::Window {
    settings_ask_before_join_window(false)
}

fn file_gates() -> gtk::Window {
    file_gates_window(Some(true), Some(true), true)
}

fn file_gates_peer_unsupported() -> gtk::Window {
    file_gates_window(Some(false), Some(false), true)
}

fn file_gates_local_unsupported() -> gtk::Window {
    file_gates_window(Some(true), Some(true), false)
}

// ---- Main window (feature 002) ----
//
// Fake data only: `sample-*` names, 192.0.2.x addresses (TEST-NET-1) and
// made-up fingerprints whose colours are clearly different.

const FP_LOCAL: &str = "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5";
const FP_1: &str = "18:24:e4:22:77:78:43:1b:63:87:6f:36:4c:de:09:c8:8c:5f:25:5a:dc:5f:d0:4b:74:77:00:12:9e:54:24:71";
const FP_2: &str = "a0:4c:97:49:34:29:fe:e0:86:bf:8d:90:5a:9e:c5:d6:f6:58:58:d9:c0:30:19:27:d3:8c:20:20:e5:68:dd:46";
const FP_3: &str = "fe:44:7c:2f:06:54:5f:2c:51:97:0a:af:d0:ac:18:d9:f2:4e:eb:8e:ac:1c:61:d8:22:56:ab:a7:37:57:d0:df";
const FP_4: &str = "d7:ae:f5:45:b0:bf:83:85:98:a2:57:34:f9:5f:3f:a6:ee:13:30:76:f9:64:ec:c9:71:fe:c0:b9:ac:c0:cf:fb";
const FP_5: &str = "d1:11:22:c4:a6:f7:b2:64:6d:0e:6e:40:5a:5d:f7:52:07:76:d0:b3:68:35:65:fe:5b:3c:d5:f1:f5:d4:1a:b1";
const FP_6: &str = "9c:4c:c3:5a:bc:b3:67:48:6f:cf:5e:fc:57:65:b6:b4:6a:7f:98:6c:aa:2a:25:75:c3:96:43:b7:f3:82:d1:68";
const FP_7: &str = "39:25:db:bd:66:0f:39:7f:82:06:ee:c7:23:e0:44:83:59:50:cf:b1:99:94:ca:6d:84:b5:77:62:1c:e4:26:0c";

fn test_net(last: u8) -> Option<IpAddr> {
    Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, last)))
}

fn local_identity(address: Option<IpAddr>) -> LocalIdentity {
    LocalIdentity {
        name: "sample-design-studio".into(),
        address,
        fingerprint: FP_LOCAL.into(),
        os: DeviceOs::Macos,
        wallpaper: None,
    }
}

/// A main window in `role` with this computer's identity applied.
fn main_window_in(role: Role, owner: Option<OwnerInfo>, address: Option<IpAddr>) -> MainWindow {
    let window = MainWindow::default();
    window.handle_event(&FrontendEvent::LocalIdentity(local_identity(address)));
    window.handle_event(&FrontendEvent::Role { role, owner });
    window.handle_event(&FrontendEvent::RequireJoinConfirm(false));
    window
}

fn host_info(fingerprint: &str, name: &str, last: u8, os: DeviceOs) -> HostInfo {
    HostInfo {
        fingerprint: fingerprint.into(),
        name: name.into(),
        address: test_net(last),
        os: Some(os),
    }
}

fn home_with_prompt(hosts: Vec<HostInfo>, prompt: JoinPrompt) -> gtk::Window {
    let window = main_window_in(Role::Standby, None, test_net(10));
    window.handle_event(&FrontendEvent::NearbyHosts { hosts, prompt });
    window.upcast()
}

fn home() -> gtk::Window {
    home_with_prompt(Vec::new(), JoinPrompt::None)
}

fn home_no_network() -> gtk::Window {
    let window = main_window_in(Role::Standby, None, None);
    window.upcast()
}

fn home_choose_host() -> gtk::Window {
    home_with_prompt(
        vec![
            host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos),
            host_info(FP_7, "sample-gaming-desktop-windows", 22, DeviceOs::Windows),
        ],
        JoinPrompt::Choose,
    )
}

fn home_stranger_host() -> gtk::Window {
    home_with_prompt(
        vec![host_info(
            FP_7,
            "sample-gaming-desktop-windows",
            22,
            DeviceOs::Windows,
        )],
        JoinPrompt::Confirm {
            fingerprint: FP_7.into(),
        },
    )
}

fn home_reconnect() -> gtk::Window {
    home_with_prompt(
        vec![host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos)],
        JoinPrompt::Reconnect {
            fingerprint: FP_6.into(),
        },
    )
}

fn device(
    handle: Option<u64>,
    fingerprint: &str,
    name: &str,
    os: DeviceOs,
    last: u8,
    side: Option<Position>,
    status: DeviceStatus,
) -> GroupTile {
    GroupTile {
        key: fingerprint.into(),
        handle,
        fingerprint: Some(fingerprint.into()),
        name: name.into(),
        os: Some(os),
        address: test_net(last),
        side,
        status,
        cell: None,
        wallpaper: None,
        reachable: false,
        group: false,
    }
}

fn four_devices() -> Vec<GroupTile> {
    use DeviceStatus::Connected;
    vec![
        device(
            Some(1),
            FP_1,
            "sample-office-pc",
            DeviceOs::Windows,
            31,
            Some(Position::Right),
            Connected,
        ),
        device(
            Some(2),
            FP_2,
            "sample-surface-laptop",
            DeviceOs::Windows,
            42,
            Some(Position::Left),
            Connected,
        ),
        device(
            Some(3),
            FP_3,
            "sample-mac-mini",
            DeviceOs::Macos,
            15,
            Some(Position::Bottom),
            Connected,
        ),
        device(
            Some(4),
            FP_4,
            "sample-linux-workstation",
            DeviceOs::Linux,
            57,
            Some(Position::Top),
            Connected,
        ),
    ]
}

/// Host window with `devices`; `round` is `None` while discovering, or
/// the number of new computers of the finished round.
fn host_window(devices: Vec<GroupTile>, round: Option<u32>) -> MainWindow {
    host_window_with(devices, round.map(|n| (n, 0)))
}

/// Like [`host_window`], with the number of new computers that are still
/// waiting for the user to allow them.
fn host_window_with(devices: Vec<GroupTile>, round: Option<(u32, u32)>) -> MainWindow {
    let window = main_window_in(Role::Host, None, test_net(10));
    window.handle_event(&FrontendEvent::NearbyHosts {
        hosts: Vec::new(),
        prompt: JoinPrompt::None,
    });
    window.handle_event(&FrontendEvent::DiscoveryStarted);
    window.handle_event(&FrontendEvent::Devices(devices));
    if let Some((new_devices, awaiting_approval)) = round {
        window.handle_event(&FrontendEvent::DiscoveryFinished {
            new_devices,
            awaiting_approval,
        });
    }
    window.freeze_discovery_animation(0.3);
    window
}

fn host_discovering() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(1);
    host_window(devices, None).upcast()
}

fn host_four_devices() -> gtk::Window {
    host_window(four_devices(), Some(4)).upcast()
}

fn host_no_devices() -> gtk::Window {
    host_window(Vec::new(), Some(0)).upcast()
}

fn host_none_new() -> gtk::Window {
    host_window(four_devices(), Some(0)).upcast()
}

fn host_waiting_arrangement() -> gtk::Window {
    let mut devices = four_devices();
    devices.push(device(
        Some(5),
        FP_5,
        "sample-studio-display-pc",
        DeviceOs::Windows,
        63,
        None,
        DeviceStatus::WaitingArrangement,
    ));
    devices.push(device(
        None,
        FP_6,
        "sample-reception-pc",
        DeviceOs::Windows,
        77,
        None,
        DeviceStatus::WaitingConfirm,
    ));
    host_window(devices, Some(2)).upcast()
}

fn waiting_approval(fp: &str, name: &str, os: DeviceOs, last: u8) -> GroupTile {
    device(
        None,
        fp,
        name,
        os,
        last,
        None,
        DeviceStatus::WaitingApproval,
    )
}

fn host_approval_one() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(2);
    devices.push(waiting_approval(
        FP_5,
        "sample-studio-display-pc",
        DeviceOs::Windows,
        63,
    ));
    host_window_with(devices, Some((1, 1))).upcast()
}

/// One computer already connected, two waiting for the user.
fn two_waiting_devices() -> Vec<GroupTile> {
    let mut devices = four_devices();
    devices.truncate(1);
    devices.push(waiting_approval(
        FP_5,
        "sample-studio-display-pc",
        DeviceOs::Windows,
        63,
    ));
    devices.push(waiting_approval(
        FP_6,
        "sample-reception-imac",
        DeviceOs::Macos,
        77,
    ));
    devices
}

fn host_approval_two() -> gtk::Window {
    host_window_with(two_waiting_devices(), Some((0, 0))).upcast()
}

/// One computer connected, two waiting that share the same computer name
/// (the list tells them apart by appending the address suffix).
fn host_approval_same_name() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(1);
    devices.push(waiting_approval(
        FP_5,
        "sample-meeting-room",
        DeviceOs::Windows,
        63,
    ));
    devices.push(waiting_approval(
        FP_6,
        "sample-meeting-room",
        DeviceOs::Macos,
        77,
    ));
    host_window_with(devices, Some((0, 0))).upcast()
}

fn host_found_awaiting() -> gtk::Window {
    let mut devices = two_waiting_devices();
    devices.remove(0);
    host_window_with(devices, Some((2, 2))).upcast()
}

fn host_found_some_awaiting() -> gtk::Window {
    let mut devices = two_waiting_devices();
    devices.pop();
    host_window_with(devices, Some((2, 1))).upcast()
}

fn member_waiting_for_host() -> gtk::Window {
    main_window_in(Role::Member, Some(owner(OwnerStatus::Online)), test_net(10)).upcast()
}

fn host_offline_device() -> gtk::Window {
    let mut devices = four_devices();
    devices[0].status = DeviceStatus::Offline;
    devices[1].status = DeviceStatus::Disconnected;
    devices[2].status = DeviceStatus::Connecting;
    host_window(devices, Some(0)).upcast()
}

fn host_same_name() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(2);
    devices[1].name = devices[0].name.clone();
    host_window(devices, Some(2)).upcast()
}

fn host_tile_menu() -> gtk::Window {
    let window = host_window(four_devices(), Some(4));
    window.popup_device_menu_when_shown(FP_1);
    window.upcast()
}

fn owner(status: OwnerStatus) -> OwnerInfo {
    OwnerInfo {
        fingerprint: FP_6.into(),
        name: "sample-office-imac".into(),
        address: test_net(21),
        status,
    }
}

fn member_connected() -> gtk::Window {
    let window = main_window_in(
        Role::Member,
        Some(owner(OwnerStatus::Connected)),
        test_net(10),
    );
    window.upcast()
}

fn member_host_offline() -> gtk::Window {
    let window = main_window_in(
        Role::Member,
        Some(owner(OwnerStatus::Offline)),
        test_net(10),
    );
    window.upcast()
}

fn member_stranger_host() -> gtk::Window {
    let window = main_window_in(
        Role::Member,
        Some(owner(OwnerStatus::Connected)),
        test_net(10),
    );
    window.handle_event(&FrontendEvent::NearbyHosts {
        hosts: vec![
            host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos),
            host_info(FP_7, "sample-gaming-desktop-windows", 22, DeviceOs::Windows),
        ],
        prompt: JoinPrompt::Confirm {
            fingerprint: FP_7.into(),
        },
    });
    window.upcast()
}

/// Expand the first descendant row whose GType name is `type_name`.
fn expand_first(root: &impl IsA<gtk::Widget>, type_name: &str) {
    let mut stack = vec![root.as_ref().clone()];
    while let Some(widget) = stack.pop() {
        if widget.type_().name() == type_name {
            if let Some(row) = widget.downcast_ref::<adw::ExpanderRow>() {
                row.set_expanded(true);
                return;
            }
        }
        // Push in reverse so the first child is visited first.
        let mut children = Vec::new();
        let mut child = widget.first_child();
        while let Some(c) = child {
            child = c.next_sibling();
            children.push(c);
        }
        stack.extend(children.into_iter().rev());
    }
}

#[cfg(target_os = "macos")]
fn permissions_none() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: false,
        input_monitoring: false,
    })
}

#[cfg(target_os = "macos")]
fn permissions_accessibility_only() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: true,
        input_monitoring: false,
    })
}

#[cfg(target_os = "macos")]
fn permissions_input_monitoring_only() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Waiting {
        accessibility: false,
        input_monitoring: true,
    })
}

#[cfg(target_os = "macos")]
fn permissions_all() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::Relaunching)
}

#[cfg(target_os = "macos")]
fn permissions_all_reopen() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::ReopenManually)
}

#[cfg(target_os = "macos")]
fn permissions_restart_offered() -> gtk::Window {
    dev_snapshot::permissions_window(dev_snapshot::PermissionsScreen::RestartOffered)
}

struct Options {
    screen: &'static Screen,
    output: PathBuf,
    size: (i32, i32),
    dark: bool,
    scale: f32,
    lang: String,
}

const USAGE: &str = "usage:
  ui_snapshot list
  ui_snapshot <screen> <out.png> [width height] [--dark] [--scale N] [--lang L]

Renders a screen with fake data to a PNG without showing a window.
--dark selects the dark style (default light); --scale sets the pixel
density of the output (default 2, i.e. Retina); --lang selects the text
of the new screens: en (default) or zh-CN.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("list") {
        for screen in SCREENS {
            println!(
                "{:<26} {}x{}  {}",
                screen.name, screen.size.0, screen.size.1, screen.about
            );
        }
        return ExitCode::SUCCESS;
    }
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("ui_snapshot: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match render(&options) {
        Ok(()) => {
            println!("{}", options.output.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ui_snapshot: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut positional = Vec::new();
    let mut dark = false;
    let mut scale = 2.0_f32;
    let mut lang = String::from("en");
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--dark" => dark = true,
            "--light" => dark = false,
            "--scale" => {
                let value = iter.next().ok_or("--scale needs a value")?;
                scale = value
                    .parse()
                    .ok()
                    .filter(|s: &f32| *s > 0.0 && *s <= 4.0)
                    .ok_or_else(|| format!("invalid --scale {value:?} (0 < N <= 4)"))?;
            }
            "--lang" => {
                let value = iter.next().ok_or("--lang needs a value")?;
                if !matches!(value.as_str(), "en" | "zh-CN") {
                    return Err(format!("invalid --lang {value:?} (en or zh-CN)"));
                }
                lang = value.clone();
            }
            "-h" | "--help" => return Err("help requested".into()),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            _ => positional.push(arg.as_str()),
        }
    }
    let (name, output, size) = match positional.as_slice() {
        [name, output] => (*name, *output, None),
        [name, output, w, h] => {
            let parse = |v: &str| {
                v.parse::<i32>()
                    .ok()
                    .filter(|n| (100..=8000).contains(n))
                    .ok_or_else(|| format!("invalid size {v:?} (100..=8000)"))
            };
            (*name, *output, Some((parse(w)?, parse(h)?)))
        }
        [] => return Err("missing screen name".into()),
        _ => return Err("expected <screen> <out.png> [width height]".into()),
    };
    let screen = SCREENS.iter().find(|s| s.name == name).ok_or_else(|| {
        let names: Vec<_> = SCREENS.iter().map(|s| s.name).collect();
        format!("unknown screen {name:?}; available: {}", names.join(", "))
    })?;
    Ok(Options {
        screen,
        output: PathBuf::from(output),
        size: size.unwrap_or(screen.size),
        dark,
        scale,
        lang,
    })
}

/// Private temporary directory, removed (by its recorded path) on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let path = std::env::temp_dir().join(format!(
            "roamkey-ui-snapshot-{}-{nanos}",
            std::process::id()
        ));
        // create_dir (not create_dir_all) fails if the path already exists,
        // so we never adopt a directory we did not create.
        std::fs::create_dir(&path)
            .map_err(|e| format!("cannot create temp dir {}: {e}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn render(options: &Options) -> Result<(), String> {
    if let Some(parent) = options
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        if !parent.is_dir() {
            return Err(format!(
                "output directory {} does not exist",
                parent.display()
            ));
        }
    }

    // glyph_font::install stages fonts under $XDG_CACHE_HOME; keep that
    // out of the user's real cache.
    let cache = TempDir::new()?;
    // SAFETY: single-threaded at this point; nothing else reads the env yet.
    unsafe { std::env::set_var("XDG_CACHE_HOME", &cache.0) };

    #[cfg(target_os = "macos")]
    let initialised = macos::init_without_dock_icon(adw::init);
    #[cfg(not(target_os = "macos"))]
    let initialised = adw::init();
    initialised.map_err(|e| format!("cannot initialise GTK/libadwaita: {e}"))?;

    adw::StyleManager::default().set_color_scheme(if options.dark {
        adw::ColorScheme::ForceDark
    } else {
        adw::ColorScheme::ForceLight
    });

    dev_snapshot::set_language(&options.lang);
    dev_snapshot::init(BuildInfo {
        local_commit: *FAKE_COMMIT,
        version: env!("CARGO_PKG_VERSION"),
        build_time: "2026-12-21 00:00:00 +00:00",
        rust_version: "rustc 1.95.0 (59807616e 2026-04-14)",
        source_url: "https://github.com/xanto-ai/roamkey",
    });

    let window = (options.screen.build)();
    window.set_default_size(options.size.0, options.size.1);
    window.set_resizable(false);
    window.set_focusable(false);
    WidgetExt::realize(&window);
    #[cfg(target_os = "macos")]
    macos::make_invisible(&window)?;

    let texture = capture(&window, options.scale)?;
    texture
        .save_to_png(&options.output)
        .map_err(|e| format!("cannot write {}: {e}", options.output.display()))?;
    window.destroy();
    drop(cache);
    check_png(&options.output)
}

/// Present the window, wait for it to paint, then re-render its last
/// frame offscreen at `scale`.
fn capture(window: &gtk::Window, scale: f32) -> Result<gdk::Texture, String> {
    let main_context = glib::MainContext::default();
    let painted = Rc::new(Cell::new(0u32));

    window.present();
    let frame_clock = window
        .frame_clock()
        .ok_or("window has no frame clock after present")?;
    let handler = frame_clock.connect_after_paint({
        let painted = painted.clone();
        move |_| painted.set(painted.get() + 1)
    });

    // A couple of frames let late style/icon loads and the expander
    // animation settle; then wait briefly for anything time-based.
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    while painted.get() < 3 {
        if std::time::Instant::now() > deadline {
            frame_clock.disconnect(handler);
            return Err("timed out waiting for the window to paint".into());
        }
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    #[cfg(target_os = "macos")]
    {
        let (want_w, want_h) = window.default_size();
        if window.width() < want_w || window.height() < want_h {
            macos::force_size(window, want_w, want_h)?;
        }
    }
    let settle = Rc::new(Cell::new(false));
    glib::timeout_add_local_once(Duration::from_millis(400), {
        let settle = settle.clone();
        move || settle.set(true)
    });
    while !settle.get() {
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    // One more paint so the final state is in the render node.
    let target = painted.get() + 1;
    while painted.get() < target {
        if std::time::Instant::now() > deadline {
            break;
        }
        frame_clock.request_phase(gdk::FrameClockPhase::PAINT);
        main_context.iteration(true);
    }
    frame_clock.disconnect(handler);

    let paintable = gtk::WidgetPaintable::new(Some(window));
    let image = paintable.current_image();
    let (w, h) = (image.intrinsic_width(), image.intrinsic_height());
    if w <= 0 || h <= 0 {
        return Err(format!("window rendered nothing ({w}x{h})"));
    }
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(scale, scale);
    image.snapshot(&snapshot, w as f64, h as f64);
    // Open popovers live on their own surfaces; draw them on top at the
    // place they occupy relative to the window.
    for popover in open_popovers(window) {
        let Some(offset) = popover_offset(window, &popover) else {
            continue;
        };
        let image = gtk::WidgetPaintable::new(Some(&popover)).current_image();
        snapshot.save();
        snapshot.translate(&graphene::Point::new(offset.0, offset.1));
        image.snapshot(
            &snapshot,
            image.intrinsic_width() as f64,
            image.intrinsic_height() as f64,
        );
        snapshot.restore();
    }
    let node = snapshot
        .to_node()
        .ok_or("window produced an empty render node")?;
    let renderer = window
        .renderer()
        .ok_or("window has no renderer")?
        .upcast::<gsk::Renderer>();
    let viewport = graphene::Rect::new(0.0, 0.0, w as f32 * scale, h as f32 * scale);
    Ok(renderer.render_texture(&node, Some(&viewport)))
}

/// Visible popovers anywhere below `root`.
fn open_popovers(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Popover> {
    let mut found = Vec::new();
    let mut stack = vec![root.as_ref().clone()];
    while let Some(widget) = stack.pop() {
        if let Some(popover) = widget.downcast_ref::<gtk::Popover>() {
            if popover.is_visible() && popover.is_mapped() {
                found.push(popover.clone());
            }
        }
        let mut child = widget.first_child();
        while let Some(c) = child {
            child = c.next_sibling();
            stack.push(c);
        }
    }
    found
}

/// Top-left corner of `popover`'s widget in `window`'s widget coordinates.
fn popover_offset(window: &gtk::Window, popover: &gtk::Popover) -> Option<(f32, f32)> {
    let popup = popover.surface()?.downcast::<gdk::Popup>().ok()?;
    let (px, py) = (popup.position_x() as f64, popup.position_y() as f64);
    let (pop_dx, pop_dy) = popover.surface_transform();
    let (win_dx, win_dy) = window.surface_transform();
    Some(((px + pop_dx - win_dx) as f32, (py + pop_dy - win_dy) as f32))
}

/// Reject an output that is fully transparent or a single flat colour.
fn check_png(path: &Path) -> Result<(), String> {
    let texture = gdk::Texture::from_filename(path)
        .map_err(|e| format!("cannot read back {}: {e}", path.display()))?;
    let (w, h) = (texture.width() as usize, texture.height() as usize);
    let stride = w * 4;
    let mut pixels = vec![0u8; stride * h];
    texture.download(&mut pixels, stride);
    let first = &pixels[0..4];
    let varied = pixels.chunks_exact(4).any(|p| p != first);
    let opaque = pixels.chunks_exact(4).any(|p| p[3] != 0);
    if !varied || !opaque {
        return Err(format!("{} is blank ({w}x{h})", path.display()));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod macos {
    //! Minimal AppKit calls through the Objective-C runtime.

    use std::ffi::{CStr, c_void};

    use gtk::prelude::*;
    use gtk::{gdk, glib::translate::ToGlibPtr};

    type Id = *mut c_void;

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const std::ffi::c_char) -> Id;
        fn sel_registerName(name: *const std::ffi::c_char) -> Id;
        fn objc_msgSend();
    }

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {}

    // Exported by libgtk-4 on macOS.
    unsafe extern "C" {
        fn gdk_macos_surface_get_native_window(surface: *mut c_void) -> Id;
    }

    fn sel(name: &CStr) -> Id {
        unsafe { sel_registerName(name.as_ptr()) }
    }

    fn shared_app() -> Id {
        unsafe {
            let send: unsafe extern "C" fn(Id, Id) -> Id =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(
                objc_getClass(c"NSApplication".as_ptr()),
                sel(c"sharedApplication"),
            )
        }
    }

    // `const GTestConfig *const g_test_config_vars` in GLib; the first
    // field is `gboolean test_initialized`.
    #[link(name = "glib-2.0")]
    unsafe extern "C" {
        static g_test_config_vars: *mut i32;
    }

    /// GTK's macOS backend turns an unbundled process into a regular
    /// foreground app (`TransformProcessType`, i.e. a Dock icon) while
    /// opening the display, unless GLib's test mode is flagged. Flag it
    /// only for the duration of `init` and restore it right after.
    pub fn init_without_dock_icon<T>(init: impl FnOnce() -> T) -> T {
        unsafe {
            let flag = g_test_config_vars;
            let saved = *flag;
            *flag = 1;
            let result = init();
            *flag = saved;
            hide_from_dock();
            result
        }
    }

    /// NSApplicationActivationPolicyProhibited: no Dock icon, no menu
    /// bar, and the app can never become active (so never takes focus).
    fn hide_from_dock() {
        unsafe {
            let app = shared_app();
            if app.is_null() {
                return;
            }
            let send: unsafe extern "C" fn(Id, Id, isize) -> bool =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(app, sel(c"setActivationPolicy:"), 2);
        }
    }

    fn native_window(window: &gtk::Window) -> Result<Id, String> {
        let surface = window
            .surface()
            .ok_or("window has no surface after realize")?;
        let ns_window = unsafe {
            let raw: *mut gdk::ffi::GdkSurface = surface.to_glib_none().0;
            gdk_macos_surface_get_native_window(raw.cast())
        };
        if ns_window.is_null() {
            return Err("no native NSWindow for the GDK surface".into());
        }
        Ok(ns_window)
    }

    #[repr(C)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    /// macOS clamps a window to the visible screen area when it is shown.
    /// Resize the (invisible) native window directly afterwards so screens
    /// taller than the display can still be captured at their full size.
    pub fn force_size(window: &gtk::Window, width: i32, height: i32) -> Result<(), String> {
        let ns_window = native_window(window)?;
        unsafe {
            let send: unsafe extern "C" fn(Id, Id, Rect, bool) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let frame = Rect {
                x: 0.0,
                y: 0.0,
                width: width as f64,
                height: height as f64,
            };
            send(ns_window, sel(c"setFrame:display:"), frame, false);
        }
        Ok(())
    }

    /// Fully transparent, click-through, never key: the window can be
    /// ordered in (GTK only paints mapped widgets) without anything
    /// visible or interactive appearing on screen.
    pub fn make_invisible(window: &gtk::Window) -> Result<(), String> {
        let ns_window = native_window(window)?;
        unsafe {
            let send_f64: unsafe extern "C" fn(Id, Id, f64) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let send_bool: unsafe extern "C" fn(Id, Id, bool) =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send_f64(ns_window, sel(c"setAlphaValue:"), 0.0);
            send_bool(ns_window, sel(c"setIgnoresMouseEvents:"), true);
            send_bool(ns_window, sel(c"setHasShadow:"), false);
            send_bool(ns_window, sel(c"setExcludedFromWindowsMenu:"), true);
        }
        Ok(())
    }
}

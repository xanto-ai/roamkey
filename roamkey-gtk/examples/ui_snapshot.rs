//! Development tool: render a RoamKey screen with fake data to a PNG
//! without showing anything on screen.
//!
//! ```sh
//! cargo run -p roamkey-gtk --example ui_snapshot -- list
//! cargo run -p roamkey-gtk --example ui_snapshot -- <screen> <out.png> [width height] [--dark] [--scale N] [--lang CODE]
//! cargo run -p roamkey-gtk --example ui_snapshot -- --all-langs <dir> [screen…] [--dark] [--scale N]
//! cargo run -p roamkey-gtk --example ui_snapshot -- --check-layout [--lang CODE|all] [screen…]
//! cargo run -p roamkey-gtk --example ui_snapshot -- measure-drag [frames]
//! ```
//!
//! `CODE` is one of the 18 language codes (`en`, `zh-Hans`, `pt-BR`, …) or
//! the older `zh-CN`. `--all-langs` writes `<dir>/<code>/<screen>.png` for
//! every language. `--check-layout` shows the screens the same invisible
//! way and measures them instead of taking pictures, see [`layout`]; the
//! exit code is 1 when a rule is broken.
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
//! The real wallpapers on the `*-picture*` screens are painted by this
//! program. To see one of your own instead, name a JPEG of at most 640
//! pixels in `UI_SNAPSHOT_PICTURE`; keep such screenshots out of the
//! repository.
//!
//! Adding a screen: write a `fn my_screen() -> gtk::Window` that builds the
//! UI with fake data (use `roamkey_gtk::dev_snapshot` for crate-private
//! widgets), then add one line to [`SCREENS`].

mod support;

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    time::Duration,
};

use adw::prelude::*;
use gtk::{gdk, gdk_pixbuf, glib};
use roamkey_gtk::{
    dev_snapshot,
    dev_snapshot::{DeviceTile, MainWindow, PendingCard},
};
use roamkey_i18n::Language;
use roamkey_ipc::{
    ClientConfig, ClientState, DeviceOs, DeviceStatus, DeviceTile as GroupTile, FileTransferNotice,
    FrontendEvent, HostInfo, IncomingPeerConfig, JoinPrompt, LocalIdentity, OwnerInfo, OwnerStatus,
    Position, RemoteHostState, Role, RunningApp, TakeOverBlock, TakeOverFailure, TakeOverStatus,
    arrangement::{Arrangement, Cell as GridCell},
    picture::{PICTURE_MAX_SIDE, Picture},
    thumb::Thumb,
    update::{
        ComputerStage, UpdateCheck, UpdateComputer, UpdateError, UpdateLead, UpdateOffer,
        UpdatePhase, UpdatePlan, UpdateRun, UpdateSupport, UpdateView,
    },
};
#[cfg(target_os = "macos")]
use support::macos;
use support::{FAKE_COMMIT, capture, descendants, init_ui, thumb_of};

/// One renderable screen.
struct Screen {
    name: &'static str,
    about: &'static str,
    /// Size used when the command line does not give one; `(-1, -1)` for
    /// the window's natural size.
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
        name: "update-home",
        about: "New version on the home screen: only this computer can be updated",
        size: (400, 500),
        build: update_home,
    },
    Screen {
        name: "update-home-notes",
        about: "The same with What's New open and a long text: it takes the place of the screen",
        size: (400, 500),
        build: update_home_notes,
    },
    Screen {
        name: "update-home-linux",
        about: "New version on Linux: how to update by hand, no Update button",
        size: (400, 500),
        build: update_home_linux,
    },
    Screen {
        name: "update-home-disk-image",
        about: "New version, but RoamKey runs from a disk image",
        size: (400, 500),
        build: update_home_disk_image,
    },
    Screen {
        name: "update-home-prompt",
        about: "New version while the user has to choose a host: only the title",
        size: (400, 500),
        build: update_home_prompt,
    },
    Screen {
        name: "update-home-prompt-open",
        about: "The same after Details",
        size: (400, 500),
        build: update_home_prompt_open,
    },
    Screen {
        name: "update-home-reconnect",
        about: "New version next to the Reconnect button",
        size: (400, 500),
        build: update_home_reconnect,
    },
    Screen {
        name: "update-home-downloading",
        about: "Update of this computer alone: downloading",
        size: (400, 500),
        build: update_home_downloading,
    },
    Screen {
        name: "update-home-blocked",
        about: "Update of this computer alone: the download failed",
        size: (400, 500),
        build: update_home_blocked,
    },
    Screen {
        name: "update-home-countdown",
        about: "Update of this computer alone: countdown",
        size: (400, 500),
        build: update_home_countdown,
    },
    Screen {
        name: "update-home-done",
        about: "Update of this computer alone: done",
        size: (400, 500),
        build: update_home_done,
    },
    Screen {
        name: "update-home-rolled-back",
        about: "Update of this computer alone: the old version is back",
        size: (400, 500),
        build: update_home_rolled_back,
    },
    Screen {
        name: "update-home-permission",
        about: "Update of this computer alone: a permission has to be given again",
        size: (400, 500),
        build: update_home_permission,
    },
    Screen {
        name: "update-member-on-host",
        about: "New version on a member: led to its host",
        size: (400, 500),
        build: update_member_on_host,
    },
    Screen {
        name: "update-member-alone",
        about: "New version on a member whose host is offline: Update",
        size: (400, 500),
        build: update_member_alone,
    },
    Screen {
        name: "update-member-preparing",
        about: "A member while its host updates the group: no buttons",
        size: (400, 500),
        build: update_member_preparing,
    },
    Screen {
        name: "update-member-installing",
        about: "A member while the new version is installed",
        size: (400, 500),
        build: update_member_installing,
    },
    Screen {
        name: "update-host",
        about: "New version on a host without other computers",
        size: (900, 580),
        build: update_host,
    },
    Screen {
        name: "update-host-many",
        about: "New version for a group: also offline, by hand and too old",
        size: (900, 580),
        build: update_host_many,
    },
    Screen {
        name: "update-host-eleven",
        about: "New version for eleven computers, and computers waiting to be added",
        size: (900, 580),
        build: update_host_eleven,
    },
    Screen {
        name: "update-host-notes",
        about: "New version for a group with What's New open and a long text",
        size: (900, 580),
        build: update_host_notes,
    },
    Screen {
        name: "update-host-behind",
        about: "The host is up to date, another computer came back with an old version",
        size: (900, 580),
        build: update_host_behind,
    },
    Screen {
        name: "update-host-linux",
        about: "A Linux host: every computer is updated on its own",
        size: (900, 580),
        build: update_host_linux,
    },
    Screen {
        name: "update-host-preparing",
        about: "Update of a group: downloading and checking",
        size: (900, 580),
        build: update_host_preparing,
    },
    Screen {
        name: "update-host-files",
        about: "Update of a group: waiting for files",
        size: (900, 580),
        build: update_host_files,
    },
    Screen {
        name: "update-host-blocked",
        about: "Update of a group: one computer is not ready",
        size: (900, 580),
        build: update_host_blocked,
    },
    Screen {
        name: "update-host-countdown",
        about: "Update of a group: countdown",
        size: (900, 580),
        build: update_host_countdown,
    },
    Screen {
        name: "update-host-installing",
        about: "Update of a group: installing",
        size: (900, 580),
        build: update_host_installing,
    },
    Screen {
        name: "update-host-done",
        about: "Update of a group: everything worked",
        size: (900, 580),
        build: update_host_done,
    },
    Screen {
        name: "update-host-mixed",
        about: "Update of a group: one has the old version back, one needs a permission",
        size: (900, 580),
        build: update_host_mixed,
    },
    Screen {
        name: "update-settings-available",
        about: "Settings, About: a new version was found",
        size: (600, 1800),
        build: update_settings_available,
    },
    Screen {
        name: "update-settings-current",
        about: "Settings, About: up to date, automatic checks off",
        size: (600, 1800),
        build: update_settings_current,
    },
    Screen {
        name: "update-settings-checking",
        about: "Settings, About: checking",
        size: (600, 1800),
        build: update_settings_checking,
    },
    Screen {
        name: "update-settings-failed",
        about: "Settings, About: looking did not work",
        size: (600, 1800),
        build: update_settings_failed,
    },
    Screen {
        name: "host-three",
        about: "Arrangement canvas: 3 computers in a row, with wallpapers",
        size: (900, 580),
        build: host_three,
    },
    Screen {
        name: "host-eight",
        about: "Arrangement canvas: the host and 8 computers",
        size: (900, 580),
        build: host_eight,
    },
    Screen {
        name: "host-sixteen",
        about: "Arrangement canvas: 16 computers",
        size: (900, 580),
        build: host_sixteen,
    },
    Screen {
        name: "host-thirty",
        about: "Arrangement canvas: 30 computers, scaled down to fit",
        size: (900, 580),
        build: host_thirty,
    },
    Screen {
        name: "host-thirty-zoomed",
        about: "Arrangement canvas: 30 computers, zoomed in, with Fit to Window",
        size: (900, 580),
        build: host_thirty_zoomed,
    },
    Screen {
        name: "host-dragging",
        about: "Arrangement canvas: a tile dragged to a free cell; the others slide to the preview",
        size: (900, 580),
        build: host_dragging,
    },
    Screen {
        name: "host-dragging-swap",
        about: "Arrangement canvas: a tile dragged onto another one (the two swap)",
        size: (900, 580),
        build: host_dragging_swap,
    },
    Screen {
        name: "host-dragging-insert",
        about: "Arrangement canvas: a tile dragged between two others (one side makes room)",
        size: (900, 580),
        build: host_dragging_insert,
    },
    Screen {
        name: "host-dragging-host",
        about: "Arrangement canvas: the host's own tile being dragged",
        size: (900, 580),
        build: host_dragging_host,
    },
    Screen {
        name: "host-unreachable",
        about: "Arrangement canvas: one computer offline, the one behind it cannot be reached",
        size: (900, 580),
        build: host_unreachable,
    },
    Screen {
        name: "host-wallpapers",
        about: "Arrangement canvas: white, busy, warm, cool, green and missing wallpapers",
        size: (900, 580),
        build: host_wallpapers,
    },
    Screen {
        name: "host-pictures",
        about: "Arrangement canvas with real wallpapers: forest, shore, dusk, white and busy",
        size: (900, 580),
        build: host_pictures,
    },
    Screen {
        name: "host-pictures-hover",
        about: "The same with the pointer on the forest: that tile is frosted glass",
        size: (900, 580),
        build: host_pictures_hover,
    },
    Screen {
        name: "host-pictures-halfway",
        about: "The same halfway through the transition",
        size: (900, 580),
        build: host_pictures_halfway,
    },
    Screen {
        name: "host-pictures-extreme",
        about: "White and busy wallpapers: clear on top, frosted below",
        size: (900, 580),
        build: host_pictures_extreme,
    },
    Screen {
        name: "host-pictures-mixed",
        about: "Real wallpapers next to one that is still missing (colour blocks) and none (gradient)",
        size: (900, 580),
        build: host_pictures_mixed,
    },
    Screen {
        name: "host-pictures-unreachable",
        about: "Real wallpapers: one computer offline, two (white, forest) behind it cannot be reached",
        size: (900, 580),
        build: host_pictures_unreachable,
    },
    Screen {
        name: "host-pictures-sixteen",
        about: "16 computers with real wallpapers",
        size: (900, 580),
        build: host_pictures_sixteen,
    },
    Screen {
        name: "home-picture",
        about: "Home screen with this computer's real wallpaper",
        size: (400, 500),
        build: home_picture,
    },
    Screen {
        name: "home-picture-hover",
        about: "Home screen with the pointer on the wallpaper: frosted glass",
        size: (400, 500),
        build: home_picture_hover,
    },
    Screen {
        name: "member-picture",
        about: "Member screen with this computer's real wallpaper",
        size: (400, 500),
        build: member_picture,
    },
    Screen {
        name: "member-picture-hover",
        about: "Member screen with the pointer on the wallpaper: frosted glass",
        size: (400, 500),
        build: member_picture_hover,
    },
    Screen {
        name: "host-rtl",
        about: "Arrangement canvas with right-to-left text: the grid is not mirrored",
        size: (900, 580),
        build: host_rtl,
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
        name: "host-waiting-confirm",
        about: "Host screen: a computer that still has to accept is not shown at all",
        size: (900, 580),
        build: host_waiting_confirm,
    },
    Screen {
        name: "host-many-pending",
        about: "Host screen: 8 computers on the canvas, 6 cards waiting below (they scroll), 2 that have to accept not shown",
        size: (900, 580),
        build: host_many_pending,
    },
    Screen {
        name: "host-pending-one",
        about: "Host screen: one computer waiting to be added, as a card below the canvas",
        size: (900, 580),
        build: host_pending_one,
    },
    Screen {
        name: "host-pending-two",
        about: "Host screen: one connected computer, two cards waiting to be added",
        size: (900, 580),
        build: host_pending_two,
    },
    Screen {
        name: "host-pending-same-name",
        about: "Host screen: one connected computer, two waiting cards with the same name",
        size: (900, 580),
        build: host_pending_same_name,
    },
    Screen {
        name: "host-pending-hover",
        about: "Host screen: the pointer on a waiting card shows its round Don't Add button",
        size: (900, 580),
        build: host_pending_hover,
    },
    Screen {
        name: "host-pending-dragging",
        about: "Host screen: a waiting card dragged over a free cell of the canvas",
        size: (900, 580),
        build: host_pending_dragging,
    },
    Screen {
        name: "host-pending-dragging-outside",
        about: "Host screen: a waiting card picked up, not over the canvas yet",
        size: (900, 580),
        build: host_pending_dragging_outside,
    },
    Screen {
        name: "host-pending-dragging-insert",
        about: "Host screen: a waiting card dragged between two computers, which make room",
        size: (900, 580),
        build: host_pending_dragging_insert,
    },
    Screen {
        name: "host-pending-menu",
        about: "Host screen: the menu of a waiting card (Add, Don't Add)",
        size: (900, 580),
        build: host_pending_menu,
    },
    Screen {
        name: "host-pending-busy",
        about: "Host screen: a waiting card greyed out after a request for it was sent",
        size: (900, 580),
        build: host_pending_busy,
    },
    Screen {
        name: "host-pending-guide",
        about: "Host screen: the guide animation half-way from the first card to the dashed box",
        size: (900, 580),
        build: host_pending_guide,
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
        name: "host-tile-menu-old",
        about: "The menu of a computer with an older version: no Identify",
        size: (900, 580),
        build: host_tile_menu_old,
    },
    Screen {
        name: "host-tile-menu-host",
        about: "The menu of the host's own tile: only the four moves",
        size: (900, 580),
        build: host_tile_menu_host,
    },
    Screen {
        name: "host-tile-menu-small",
        about: "The menu of a tile that is scaled down (30 computers)",
        size: (900, 580),
        build: host_tile_menu_small,
    },
    Screen {
        name: "host-no-room",
        about: "The notice after a move without a free place",
        size: (900, 580),
        build: host_no_room,
    },
    Screen {
        name: "host-remove-confirm",
        about: "The question before a computer is removed",
        size: (-1, -1),
        build: host_remove_confirm,
    },
    Screen {
        name: "member-connected",
        about: "Member screen: connected to the host, Disconnect",
        size: (400, 500),
        build: member_connected,
    },
    Screen {
        name: "member-takeover-progress",
        about: "Member screen: taking over as host",
        size: (400, 500),
        build: member_takeover_progress,
    },
    Screen {
        name: "member-takeover-host-offline",
        about: "Member screen: cannot take over, the host is offline",
        size: (400, 500),
        build: member_takeover_host_offline,
    },
    Screen {
        name: "member-takeover-too-old",
        about: "Member screen: cannot take over, the host runs an older version",
        size: (400, 500),
        build: member_takeover_too_old,
    },
    Screen {
        name: "member-takeover-no-answer",
        about: "Member screen: taking over failed, no answer",
        size: (400, 500),
        build: member_takeover_no_answer,
    },
    Screen {
        name: "member-takeover-denied",
        about: "Member screen: taking over failed, declined",
        size: (400, 500),
        build: member_takeover_denied,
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
    Screen {
        name: "member-handed-over",
        about: "Member screen with the card: the host handed over to this computer, join it?",
        size: (400, 500),
        build: member_handed_over,
    },
    Screen {
        name: "home-toast",
        about: "Home screen with the notice that the other computer can't receive files",
        size: (400, 500),
        build: home_toast,
    },
    Screen {
        name: "settings-language",
        about: "Settings window with the list of languages open",
        size: (600, 1100),
        build: settings_language,
    },
    Screen {
        name: "lock-recovery-locked",
        about: "Guidance while the controlled Mac is locked",
        size: (-1, -1),
        build: lock_recovery_locked,
    },
    Screen {
        name: "lock-recovery-unavailable",
        about: "Guidance while the state of the controlled Mac is unknown (IPv6 address)",
        size: (-1, -1),
        build: lock_recovery_unavailable,
    },
    Screen {
        name: "lock-recovery-unlocked",
        about: "Guidance after the controlled Mac was unlocked",
        size: (-1, -1),
        build: lock_recovery_unlocked,
    },
    Screen {
        name: "fingerprint",
        about: "Authorize a computer by its fingerprint",
        size: (-1, -1),
        build: fingerprint,
    },
    Screen {
        name: "authorization",
        about: "An unknown computer is trying to connect",
        size: (-1, -1),
        build: authorization,
    },
    Screen {
        name: "clipboard-privacy",
        about: "Clipboard privacy: two suppressed apps, two more to pick from",
        size: (560, 600),
        build: clipboard_privacy,
    },
    Screen {
        name: "clipboard-privacy-empty",
        about: "Clipboard privacy: nothing suppressed, nothing to pick from",
        size: (560, 600),
        build: clipboard_privacy_empty,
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

fn main_window() -> gtk::Window {
    let lan = |last: u8| IpAddr::V4(Ipv4Addr::new(192, 0, 2, last));

    let studio_ip = lan(20);
    let studio = (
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
            dns_ips: vec![studio_ip],
            ips: HashSet::from([studio_ip]),
            latencies: HashMap::from([(studio_ip, Some(1_800))]),
            peer_commit: Some(*FAKE_COMMIT),
            file_transfer_supported: Some(true),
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
    dev_snapshot::set_launch_at_login(&window, true);
    dev_snapshot::dispatch_event(
        &MainWindow::default(),
        &window,
        FrontendEvent::MdnsDiscovery(true),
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
    let ip = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 20));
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
    // Applies to the whole process, so put it back for the next screen.
    // Not in "destroy", which waits until nothing refers to the window.
    window.connect_unmap(|window| dev_snapshot::set_local_file_transfer(window, true));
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
            handed_over: false,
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

/// One of the sample pictures as wallpaper colour blocks.
fn sample_wallpaper(file: &str) -> Thumb {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/assets")
        .join(file);
    thumb_of(&path).unwrap_or_else(|e| panic!("{e}"))
}

const WALLPAPERS: [&str; 5] = [
    "wallpaper-warm.jpg",
    "wallpaper-cool.png",
    "wallpaper-green.bmp",
    "wallpaper-busy.png",
    "wallpaper-white.png",
];

fn device(
    handle: Option<u64>,
    fingerprint: &str,
    name: &str,
    os: DeviceOs,
    last: u8,
    cell: Option<(i32, i32)>,
    status: DeviceStatus,
) -> GroupTile {
    GroupTile {
        key: fingerprint.into(),
        handle,
        fingerprint: Some(fingerprint.into()),
        name: name.into(),
        os: Some(os),
        address: test_net(last),
        status,
        cell: cell.map(|(x, y)| GridCell::new(x, y)),
        wallpaper: None,
        reachable: status == DeviceStatus::Connected,
        group: status == DeviceStatus::Connected,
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
            Some((1, 0)),
            Connected,
        ),
        device(
            Some(2),
            FP_2,
            "sample-surface-laptop",
            DeviceOs::Windows,
            42,
            Some((-1, 0)),
            Connected,
        ),
        device(
            Some(3),
            FP_3,
            "sample-mac-mini",
            DeviceOs::Macos,
            15,
            Some((0, 1)),
            Connected,
        ),
        device(
            Some(4),
            FP_4,
            "sample-linux-workstation",
            DeviceOs::Linux,
            57,
            Some((0, -1)),
            Connected,
        ),
    ]
}

/// `count` computers placed one after the other the way the daemon does,
/// with the sample wallpapers taking turns (every sixth has none).
fn many_devices(count: u8) -> Vec<GroupTile> {
    let mut arrangement = Arrangement::new(FP_LOCAL);
    (1..=count)
        .map(|n| {
            let fingerprint = vec![format!("{n:02x}"); 32].join(":");
            arrangement = arrangement.insert(FP_LOCAL, &fingerprint);
            let cell = arrangement.get(&fingerprint).expect("just inserted");
            let os = [DeviceOs::Macos, DeviceOs::Windows, DeviceOs::Linux][usize::from(n) % 3];
            let mut tile = device(
                Some(n.into()),
                &fingerprint,
                &format!("sample-computer-{n:02}"),
                os,
                100 + n,
                Some((cell.x, cell.y)),
                DeviceStatus::Connected,
            );
            tile.wallpaper = WALLPAPERS
                .get(usize::from(n) % 6)
                .map(|file| sample_wallpaper(file));
            tile
        })
        .collect()
}

/// Three computers in a row: left, center (the host), right.
fn three_in_a_row() -> Vec<GroupTile> {
    let mut devices = vec![
        device(
            Some(1),
            FP_1,
            "right",
            DeviceOs::Macos,
            31,
            Some((1, 0)),
            DeviceStatus::Connected,
        ),
        device(
            Some(2),
            FP_2,
            "left",
            DeviceOs::Windows,
            42,
            Some((-1, 0)),
            DeviceStatus::Connected,
        ),
    ];
    devices[0].wallpaper = Some(sample_wallpaper("wallpaper-warm.jpg"));
    devices[1].wallpaper = Some(sample_wallpaper("wallpaper-green.bmp"));
    devices
}

/// The host "center" (cool wallpaper) with `devices`.
fn canvas_window(devices: Vec<GroupTile>) -> MainWindow {
    let window = host_window(devices, None);
    window.handle_event(&FrontendEvent::DiscoveryFinished {
        new_devices: 0,
        awaiting_approval: 0,
    });
    let mut identity = local_identity(test_net(10));
    identity.name = "center".into();
    identity.wallpaper = Some(sample_wallpaper("wallpaper-cool.png"));
    window.handle_event(&FrontendEvent::LocalIdentity(identity));
    window
}

/// Run `f` once the window has been laid out.
fn when_shown(window: &MainWindow, f: impl FnOnce(&MainWindow) + 'static) {
    let f = Cell::new(Some(f));
    window.connect_map(move |window| {
        let Some(f) = f.take() else { return };
        let window = window.clone();
        glib::timeout_add_local_once(Duration::from_millis(120), move || f(&window));
    });
}

/// Pick up the tile `key` and move it by `cells` grid steps, without
/// letting go.
fn drag_tile(window: &MainWindow, key: &str, cells: (f64, f64)) {
    let canvas = window.arrangement_canvas();
    let Some(bounds) = canvas.tile(key).and_then(|t| t.compute_bounds(&canvas)) else {
        eprintln!("ui_snapshot: no tile {key}");
        return;
    };
    let center = bounds.center();
    if !canvas.simulate_press((center.x().into(), center.y().into())) {
        eprintln!("ui_snapshot: nothing to drag at the centre of {key}");
        return;
    }
    // Tile plus gap, at the current scale.
    let (pitch_x, pitch_y) = (
        f64::from(bounds.width()) * 200.0 / 184.0,
        f64::from(bounds.height()) * 120.0 / 104.0,
    );
    canvas.simulate_motion((cells.0 * pitch_x, cells.1 * pitch_y));
}

fn host_three() -> gtk::Window {
    canvas_window(three_in_a_row()).upcast()
}

fn host_eight() -> gtk::Window {
    canvas_window(many_devices(8)).upcast()
}

fn host_sixteen() -> gtk::Window {
    canvas_window(many_devices(15)).upcast()
}

fn host_thirty() -> gtk::Window {
    canvas_window(many_devices(29)).upcast()
}

fn host_thirty_zoomed() -> gtk::Window {
    let window = canvas_window(many_devices(29));
    when_shown(&window, |w| {
        let canvas = w.arrangement_canvas();
        let center = (
            f64::from(canvas.width()) / 2.0,
            f64::from(canvas.height()) / 2.0,
        );
        canvas.simulate_zoom(2.0, center);
    });
    window.upcast()
}

/// `right` picked up from between the host and another computer.
fn host_dragging() -> gtk::Window {
    let mut devices = three_in_a_row();
    let mut far = device(
        Some(3),
        FP_3,
        "far-right",
        DeviceOs::Linux,
        15,
        Some((2, 0)),
        DeviceStatus::Connected,
    );
    far.wallpaper = Some(sample_wallpaper("wallpaper-busy.png"));
    devices.push(far);
    let window = canvas_window(devices);
    when_shown(&window, |w| drag_tile(w, FP_1, (-0.8, 0.8)));
    window.upcast()
}

fn host_dragging_swap() -> gtk::Window {
    let window = canvas_window(three_in_a_row());
    when_shown(&window, |w| drag_tile(w, FP_1, (-1.8, 0.25)));
    window.upcast()
}

/// Three in a row and `below` under the host, dragged onto the edge
/// between `left` and the host: `left` makes room to the left.
fn host_dragging_insert() -> gtk::Window {
    let mut devices = three_in_a_row();
    let mut below = device(
        Some(3),
        FP_3,
        "below",
        DeviceOs::Linux,
        15,
        Some((0, 1)),
        DeviceStatus::Connected,
    );
    below.wallpaper = Some(sample_wallpaper("wallpaper-busy.png"));
    devices.push(below);
    let window = canvas_window(devices);
    when_shown(&window, |w| drag_tile(w, FP_3, (-0.45, -0.95)));
    window.upcast()
}

fn host_dragging_host() -> gtk::Window {
    let window = canvas_window(three_in_a_row());
    when_shown(&window, |w| drag_tile(w, FP_LOCAL, (0.9, 0.7)));
    window.upcast()
}

fn host_unreachable() -> gtk::Window {
    let mut devices = three_in_a_row();
    devices[0].status = DeviceStatus::Offline;
    devices[0].group = false;
    devices[0].reachable = false;
    let mut behind = device(
        Some(3),
        FP_3,
        "below-right",
        DeviceOs::Macos,
        15,
        Some((1, 1)),
        DeviceStatus::Connected,
    );
    behind.reachable = false;
    behind.wallpaper = Some(sample_wallpaper("wallpaper-white.png"));
    devices.push(behind);
    canvas_window(devices).upcast()
}

fn host_wallpapers() -> gtk::Window {
    let mut devices = many_devices(6);
    for (device, name) in devices
        .iter_mut()
        .zip(["cool", "green", "busy", "white", "none", "warm"])
    {
        device.name = format!("sample-{name}");
    }
    canvas_window(devices).upcast()
}

// ---- Real wallpapers (V13) ----

const SCENE_SIZE: (u32, u32) = (PICTURE_MAX_SIDE, 400);

/// Painted stand-ins for photos; `x` and `y` run from 0 to 1.
#[derive(Clone, Copy)]
enum Scene {
    /// Dark woods with two sunlit trunks.
    Forest,
    /// Sky, sea and sand.
    Shore,
    /// Hills under an evening sky.
    Dusk,
    White,
    /// Small shapes in loud colours.
    Busy,
}

impl Scene {
    fn paint(self, x: f32, y: f32) -> [f32; 3] {
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| {
            let t = t.clamp(0.0, 1.0);
            [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * t)
        };
        // Cheap value noise, stretched by the caller.
        let hash = |i: i32, j: i32| {
            let n = i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263);
            let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
            ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
        };
        let noise = |x: f32, y: f32| {
            let (i, j) = (x.floor(), y.floor());
            let (u, v) = (x - i, y - j);
            let (i, j) = (i as i32, j as i32);
            let top = hash(i, j) + (hash(i + 1, j) - hash(i, j)) * u;
            let bottom = hash(i, j + 1) + (hash(i + 1, j + 1) - hash(i, j + 1)) * u;
            top + (bottom - top) * v
        };
        match self {
            Scene::Forest => {
                let leaves = noise(x * 90.0, y * 60.0) * noise(x * 25.0, y * 18.0);
                let mut colour = mix([14.0, 26.0, 16.0], [120.0, 135.0, 50.0], leaves);
                for (centre, width, sun) in [
                    (0.07, 0.03, 0.15),
                    (0.22, 0.05, 0.2),
                    (0.43, 0.15, 1.0),
                    (0.6, 0.02, 0.1),
                    (0.8, 0.27, 0.35),
                ] {
                    let across = (x - centre) / width + 0.5;
                    if (0.0..1.0).contains(&across) {
                        let bark = noise(x * 160.0, y * 6.0) * 0.6 + noise(x * 60.0, y * 3.0) * 0.4;
                        let dark = mix([34.0, 20.0, 14.0], [92.0, 56.0, 36.0], bark);
                        let lit = mix([170.0, 105.0, 65.0], [255.0, 215.0, 175.0], bark);
                        colour = mix(dark, lit, sun * (1.3 - across * 1.6));
                    }
                }
                colour
            }
            Scene::Shore => {
                if y < 0.42 {
                    mix([70.0, 145.0, 220.0], [205.0, 230.0, 245.0], y / 0.42)
                } else if y < 0.68 + 0.03 * (x * 9.0).sin() {
                    let foam = noise(x * 30.0, y * 160.0).powi(4);
                    let sea = mix([20.0, 95.0, 140.0], [70.0, 190.0, 190.0], (y - 0.42) / 0.3);
                    mix(sea, [255.0; 3], foam)
                } else {
                    let grain = noise(x * 300.0, y * 200.0);
                    mix([214.0, 188.0, 140.0], [244.0, 226.0, 188.0], grain)
                }
            }
            Scene::Dusk => {
                let ridge = |base: f32, height: f32, rate: f32| {
                    base - height * noise(x * rate, base * 50.0)
                };
                if y > ridge(0.98, 0.22, 5.0) {
                    [18.0, 16.0, 34.0]
                } else if y > ridge(0.78, 0.25, 3.5) {
                    [58.0, 38.0, 78.0]
                } else {
                    mix([52.0, 48.0, 110.0], [255.0, 160.0, 110.0], y / 0.7)
                }
            }
            Scene::White => [255.0; 3],
            Scene::Busy => {
                let (i, j) = ((x * 40.0) as i32, (y * 25.0) as i32);
                let loud = [
                    [255.0, 235.0, 0.0],
                    [0.0, 0.0, 0.0],
                    [255.0, 255.0, 255.0],
                    [230.0, 0.0, 90.0],
                    [0.0, 240.0, 255.0],
                ];
                loud[(hash(i, j) * 4.99) as usize]
            }
        }
    }

    fn picture(self) -> Picture {
        if let Some(path) = std::env::var_os("UI_SNAPSHOT_PICTURE") {
            let jpeg = std::fs::read(&path).expect("read UI_SNAPSHOT_PICTURE");
            return Picture::new(jpeg).expect("UI_SNAPSHOT_PICTURE is a small JPEG");
        }
        let (w, h) = SCENE_SIZE;
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let colour = self.paint(x as f32 / w as f32, y as f32 / h as f32);
                rgb.extend(colour.map(|c| c.round() as u8));
            }
        }
        let jpeg = gdk_pixbuf::Pixbuf::from_bytes(
            &glib::Bytes::from_owned(rgb),
            gdk_pixbuf::Colorspace::Rgb,
            false,
            8,
            w as i32,
            h as i32,
            w as i32 * 3,
        )
        .save_to_bufferv("jpeg", &[("quality", "80")])
        .expect("encode the sample picture");
        Picture::new(jpeg).expect("the sample picture is small enough")
    }
}

/// Send V13 for each computer and wait until the tiles show the pictures.
fn send_pictures(window: &MainWindow, pictures: &[(&str, Scene)]) {
    for (fingerprint, scene) in pictures {
        window.handle_event(&FrontendEvent::WallpaperPicture {
            fingerprint: (*fingerprint).into(),
            picture: Some(scene.picture()),
        });
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while pictures
        .iter()
        .flat_map(|(fingerprint, _)| tiles_of(window, fingerprint))
        .any(|tile| !tile.shows_picture())
    {
        assert!(std::time::Instant::now() < deadline, "pictures never came");
        glib::MainContext::default().iteration(true);
    }
}

/// The tiles that show the computer with this fingerprint: on the canvas,
/// or for this computer also the big ones of the home and member screens.
fn tiles_of(window: &MainWindow, fingerprint: &str) -> Vec<DeviceTile> {
    let canvas = window.arrangement_canvas();
    let on_canvas = canvas.tile(fingerprint);
    let big = descendants(window)
        .into_iter()
        .filter(|w| fingerprint == FP_LOCAL && w.has_css_class("hero"));
    on_canvas
        .into_iter()
        .chain(big)
        .filter_map(|w| w.downcast().ok())
        .collect()
}

fn pin_frost(window: &MainWindow, fingerprint: &str, frost: f64) {
    for tile in tiles_of(window, fingerprint) {
        tile.pin_frost(frost);
    }
}

/// The host and four computers around it.
fn pictures_window() -> MainWindow {
    let window = canvas_window(four_devices());
    send_pictures(
        &window,
        &[
            (FP_LOCAL, Scene::Dusk),
            (FP_1, Scene::Forest),
            (FP_2, Scene::Shore),
            (FP_3, Scene::White),
            (FP_4, Scene::Busy),
        ],
    );
    window
}

fn host_pictures() -> gtk::Window {
    pictures_window().upcast()
}

fn host_pictures_hover() -> gtk::Window {
    let window = pictures_window();
    pin_frost(&window, FP_1, 1.0);
    window.upcast()
}

fn host_pictures_halfway() -> gtk::Window {
    let window = pictures_window();
    pin_frost(&window, FP_1, 0.5);
    window.upcast()
}

/// Four tiles of the same size, whatever else is on the canvas.
fn host_pictures_extreme() -> gtk::Window {
    let mut devices = four_devices();
    for (device, (name, cell)) in devices.iter_mut().zip([
        ("sample-white", (1, 0)),
        ("sample-white-hover", (1, 1)),
        ("sample-busy", (2, 0)),
        ("sample-busy-hover", (2, 1)),
    ]) {
        device.name = name.into();
        device.cell = Some(GridCell::new(cell.0, cell.1));
    }
    let window = canvas_window(devices);
    send_pictures(
        &window,
        &[
            (FP_LOCAL, Scene::Forest),
            (FP_1, Scene::White),
            (FP_2, Scene::White),
            (FP_3, Scene::Busy),
            (FP_4, Scene::Busy),
        ],
    );
    pin_frost(&window, FP_2, 1.0);
    pin_frost(&window, FP_4, 1.0);
    window.upcast()
}

fn host_pictures_mixed() -> gtk::Window {
    let mut devices = four_devices();
    devices[1].wallpaper = Some(sample_wallpaper("wallpaper-warm.jpg"));
    let window = canvas_window(devices);
    send_pictures(
        &window,
        &[
            (FP_LOCAL, Scene::Dusk),
            (FP_1, Scene::Forest),
            (FP_4, Scene::Shore),
        ],
    );
    window.upcast()
}

fn host_pictures_unreachable() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(3);
    devices[0].status = DeviceStatus::Offline;
    devices[0].cell = Some(GridCell::new(1, 0));
    devices[1].cell = Some(GridCell::new(1, 1));
    devices[2].cell = Some(GridCell::new(2, 0));
    for device in &mut devices {
        device.reachable = false;
    }
    let window = canvas_window(devices);
    send_pictures(
        &window,
        &[
            (FP_LOCAL, Scene::Dusk),
            (FP_1, Scene::Shore),
            (FP_2, Scene::White),
            (FP_3, Scene::Forest),
        ],
    );
    window.upcast()
}

/// [`many_devices`], all of them with a real wallpaper.
fn many_pictures_window(count: u8) -> MainWindow {
    let devices = many_devices(count);
    let keys: Vec<String> = devices.iter().map(|d| d.key.clone()).collect();
    let window = canvas_window(devices);
    let scenes = [
        Scene::Forest,
        Scene::Shore,
        Scene::Dusk,
        Scene::Busy,
        Scene::White,
    ];
    let pictures: Vec<(&str, Scene)> = std::iter::once(FP_LOCAL)
        .chain(keys.iter().map(String::as_str))
        .zip(scenes.into_iter().cycle())
        .collect();
    send_pictures(&window, &pictures);
    window
}

fn host_pictures_sixteen() -> gtk::Window {
    many_pictures_window(15).upcast()
}

fn own_picture(window: MainWindow, frost: Option<f64>) -> gtk::Window {
    send_pictures(&window, &[(FP_LOCAL, Scene::Forest)]);
    if let Some(frost) = frost {
        pin_frost(&window, FP_LOCAL, frost);
    }
    window.upcast()
}

fn home_picture() -> gtk::Window {
    own_picture(main_window_in(Role::Standby, None, test_net(10)), None)
}

fn home_picture_hover() -> gtk::Window {
    own_picture(main_window_in(Role::Standby, None, test_net(10)), Some(1.0))
}

fn member_picture() -> gtk::Window {
    let window = member_with(OwnerStatus::Connected, TakeOverStatus::Available);
    own_picture(window, None)
}

fn member_picture_hover() -> gtk::Window {
    let window = member_with(OwnerStatus::Connected, TakeOverStatus::Available);
    own_picture(window, Some(1.0))
}

fn host_rtl() -> gtk::Window {
    gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
    let mut devices = three_in_a_row();
    let mut below = device(
        Some(3),
        FP_3,
        "sample-\u{645}\u{643}\u{62a}\u{628}",
        DeviceOs::Macos,
        15,
        Some((1, 1)),
        DeviceStatus::Connected,
    );
    below.wallpaper = Some(sample_wallpaper("wallpaper-white.png"));
    devices.push(below);
    canvas_window(devices).upcast()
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
    // The guide animation would start by itself a moment after the window
    // appears: here it only plays where a screen asks for it.
    window.set_guide_manual(true);
    window
}

fn host_discovering() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(1);
    host_window(devices, None).upcast()
}

fn host_no_devices() -> gtk::Window {
    host_window(Vec::new(), Some(0)).upcast()
}

fn host_none_new() -> gtk::Window {
    host_window(four_devices(), Some(0)).upcast()
}

fn waiting_confirm(fp: &str, name: &str, last: u8) -> GroupTile {
    device(
        None,
        fp,
        name,
        DeviceOs::Windows,
        last,
        None,
        DeviceStatus::WaitingConfirm,
    )
}

fn host_waiting_confirm() -> gtk::Window {
    let mut devices = three_in_a_row();
    devices.push(waiting_confirm(FP_6, "sample-reception-pc", 77));
    canvas_window(devices).upcast()
}

fn host_many_pending() -> gtk::Window {
    let mut devices = many_devices(8);
    for n in 0..6u8 {
        let mut waiting = waiting_approval(
            &vec![format!("{:02x}", 0xa0 + n); 32].join(":"),
            &format!("sample-new-{n}"),
            [DeviceOs::Macos, DeviceOs::Windows, DeviceOs::Linux][usize::from(n) % 3],
            60 + n,
        );
        waiting.wallpaper = WALLPAPERS
            .get(usize::from(n) % 6)
            .map(|file| sample_wallpaper(file));
        devices.push(waiting);
    }
    devices.push(waiting_confirm(FP_5, "sample-reception-pc", 77));
    devices.push(waiting_confirm(FP_6, "sample-meeting-pc", 78));
    canvas_window(devices).upcast()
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

fn host_pending_one() -> gtk::Window {
    let mut devices = four_devices();
    devices.truncate(2);
    let mut waiting = waiting_approval(FP_5, "sample-studio-display-pc", DeviceOs::Windows, 63);
    waiting.wallpaper = Some(sample_wallpaper("wallpaper-cool.png"));
    devices.push(waiting);
    host_window_with(devices, Some((1, 1))).upcast()
}

/// One computer already connected, two waiting to be added: the first
/// announces a wallpaper, the second none (it gets its gradient).
fn two_waiting_devices() -> Vec<GroupTile> {
    let mut devices = four_devices();
    devices.truncate(1);
    let mut first = waiting_approval(FP_5, "sample-studio-display-pc", DeviceOs::Windows, 63);
    first.wallpaper = Some(sample_wallpaper("wallpaper-cool.png"));
    devices.push(first);
    devices.push(waiting_approval(
        FP_6,
        "sample-reception-imac",
        DeviceOs::Macos,
        77,
    ));
    devices
}

fn host_pending_two() -> gtk::Window {
    host_window_with(two_waiting_devices(), Some((0, 0))).upcast()
}

/// One computer connected, two waiting that share the same computer name
/// (the cards tell them apart by appending the address suffix).
fn host_pending_same_name() -> gtk::Window {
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

/// The card of `fingerprint`, with a complaint when there is none.
fn pending_card(window: &MainWindow, fingerprint: &str) -> Option<PendingCard> {
    let card = window.pending_card(fingerprint);
    if card.is_none() {
        eprintln!("ui_snapshot: no card for {fingerprint}");
    }
    card
}

/// Pick up the card of `fingerprint` in its middle and move the pointer to
/// the middle of the cell `cells` grid steps away from the host's, without
/// letting go.
fn drag_card(window: &MainWindow, fingerprint: &str, cells: (f64, f64)) {
    let canvas = window.arrangement_canvas();
    let Some(card) = pending_card(window, fingerprint) else {
        return;
    };
    let host = canvas
        .tile(&canvas.host_key())
        .and_then(|t| t.compute_bounds(&canvas));
    let Some(host) = host else {
        eprintln!("ui_snapshot: no host tile");
        return;
    };
    // Tile plus gap, at the current scale.
    let to = gtk::graphene::Point::new(
        host.center().x() + cells.0 as f32 * host.width() * 200.0 / 184.0,
        host.center().y() + cells.1 as f32 * host.height() * 120.0 / 104.0,
    );
    let Some(to) = canvas.compute_point(&card, &to) else {
        eprintln!("ui_snapshot: the card and the canvas are not laid out together");
        return;
    };
    let press = (
        f64::from(card.width()) / 2.0,
        f64::from(card.height()) / 2.0,
    );
    if !card.simulate_press(press) {
        eprintln!("ui_snapshot: the card of {fingerprint} cannot be pressed");
        return;
    }
    card.simulate_motion((f64::from(to.x()) - press.0, f64::from(to.y()) - press.1));
}

fn host_pending_hover() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| {
        if let Some(card) = pending_card(w, FP_5) {
            card.simulate_hover(true);
        }
    });
    window.upcast()
}

/// The first waiting card over the free cell left of the host.
fn host_pending_dragging() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| drag_card(w, FP_5, (-1.0, 0.0)));
    window.upcast()
}

fn host_pending_dragging_outside() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| {
        let Some(card) = pending_card(w, FP_5) else {
            return;
        };
        let press = (
            f64::from(card.width()) / 2.0,
            f64::from(card.height()) / 2.0,
        );
        // Towards the middle of the window: the cards start at the right
        // edge in right-to-left languages.
        let sideways = match card.direction() {
            gtk::TextDirection::Rtl => -150.0,
            _ => 150.0,
        };
        if card.simulate_press(press) {
            card.simulate_motion((sideways, -34.0));
        }
    });
    window.upcast()
}

/// Three in a row, and the waiting card dragged onto the edge between the
/// host and `right`: `right` makes room.
fn host_pending_dragging_insert() -> gtk::Window {
    let mut devices = three_in_a_row();
    let mut waiting = waiting_approval(FP_5, "sample-studio-display-pc", DeviceOs::Windows, 63);
    waiting.wallpaper = Some(sample_wallpaper("wallpaper-busy.png"));
    devices.push(waiting);
    let window = canvas_window(devices);
    when_shown(&window, |w| drag_card(w, FP_5, (0.5, 0.05)));
    window.upcast()
}

fn host_pending_menu() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| {
        if let Some(card) = pending_card(w, FP_5) {
            card.popup_menu();
        }
    });
    window.upcast()
}

/// "Don't Add" was clicked on the second card: it is grey until the
/// daemon's next list (there is no daemon here, nothing is sent).
fn host_pending_busy() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| {
        if let Some(card) = pending_card(w, FP_6) {
            card.close_button().emit_clicked();
        }
    });
    window.upcast()
}

/// The guide, pinned a little before the middle of its first round.
fn host_pending_guide() -> gtk::Window {
    let window = host_window_with(two_waiting_devices(), Some((0, 0)));
    when_shown(&window, |w| {
        w.guide_fire();
        if w.guide_rounds().is_none() {
            eprintln!("ui_snapshot: the guide does not play (are animations turned off?)");
        }
        w.guide_seek(0.4);
    });
    window.upcast()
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
    let window = canvas_window(three_in_a_row());
    window.popup_device_menu_when_shown(FP_1);
    window.upcast()
}

fn host_tile_menu_old() -> gtk::Window {
    let mut devices = three_in_a_row();
    devices[0].group = false;
    let window = canvas_window(devices);
    window.popup_device_menu_when_shown(FP_1);
    window.upcast()
}

fn host_tile_menu_host() -> gtk::Window {
    let window = canvas_window(three_in_a_row());
    window.popup_device_menu_when_shown(FP_LOCAL);
    window.upcast()
}

fn host_tile_menu_small() -> gtk::Window {
    let devices = many_devices(29);
    let key = devices[4].key.clone();
    let window = canvas_window(devices);
    window.popup_device_menu_when_shown(&key);
    window.upcast()
}

fn host_no_room() -> gtk::Window {
    let window = canvas_window(three_in_a_row());
    when_shown(&window, |w| {
        w.handle_event(&FrontendEvent::ArrangeRejected { key: FP_1.into() });
    });
    window.upcast()
}

fn host_remove_confirm() -> gtk::Window {
    let window = canvas_window(four_devices());
    let dialog = window.remove_dialog(FP_1);
    dialog.set_transient_for(None::<&gtk::Window>);
    dialog.set_modal(false);
    dialog.upcast()
}

fn owner(status: OwnerStatus) -> OwnerInfo {
    OwnerInfo {
        fingerprint: FP_6.into(),
        name: "sample-office-imac".into(),
        address: test_net(21),
        status,
    }
}

fn member_with(status: OwnerStatus, takeover: TakeOverStatus) -> MainWindow {
    let window = main_window_in(Role::Member, Some(owner(status)), test_net(10));
    window.handle_event(&FrontendEvent::TakeOver(takeover));
    window
}

fn member_connected() -> gtk::Window {
    member_with(OwnerStatus::Connected, TakeOverStatus::Available).upcast()
}

fn member_takeover_progress() -> gtk::Window {
    member_with(OwnerStatus::Connected, TakeOverStatus::InProgress).upcast()
}

fn member_takeover_host_offline() -> gtk::Window {
    member_with(
        OwnerStatus::Offline,
        TakeOverStatus::Unavailable(TakeOverBlock::HostOffline),
    )
    .upcast()
}

fn member_takeover_too_old() -> gtk::Window {
    member_with(
        OwnerStatus::Connected,
        TakeOverStatus::Unavailable(TakeOverBlock::HostTooOld),
    )
    .upcast()
}

fn member_takeover_no_answer() -> gtk::Window {
    member_with(
        OwnerStatus::Connected,
        TakeOverStatus::Failed(TakeOverFailure::NoAnswer),
    )
    .upcast()
}

fn member_takeover_denied() -> gtk::Window {
    member_with(
        OwnerStatus::Connected,
        TakeOverStatus::Failed(TakeOverFailure::Denied),
    )
    .upcast()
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
    member_confirm_card(false)
}

fn member_handed_over() -> gtk::Window {
    member_confirm_card(true)
}

fn member_confirm_card(handed_over: bool) -> gtk::Window {
    let window = member_with(OwnerStatus::Connected, TakeOverStatus::Available);
    window.handle_event(&FrontendEvent::NearbyHosts {
        hosts: vec![
            host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos),
            host_info(FP_7, "sample-gaming-desktop-windows", 22, DeviceOs::Windows),
        ],
        prompt: JoinPrompt::Confirm {
            fingerprint: FP_7.into(),
            handed_over,
        },
    });
    window.upcast()
}

// ---- New versions (feature 015) ----

const OLD_VERSION: &str = "0.20.0";
const NEW_VERSION: &str = "0.21.0";

fn update_offer(notes: &[(&str, &str)]) -> UpdateOffer {
    UpdateOffer {
        version: NEW_VERSION.into(),
        published: "2026-12-25".into(),
        notes: notes
            .iter()
            .map(|(lang, text)| ((*lang).to_owned(), (*text).to_owned()))
            .collect(),
        page: "https://example.invalid/roamkey/releases/0.21.0".into(),
        skipped: false,
    }
}

fn short_notes() -> UpdateOffer {
    update_offer(&[
        (
            "en",
            "• Update all your computers with one click\n• Fixes a key that kept repeating",
        ),
        (
            "zh-Hans",
            "• 点一下，所有电脑一起升级\n• 修正按键连续重复的问题",
        ),
    ])
}

/// More than fits.
fn long_notes() -> UpdateOffer {
    let english = "• Update all your computers with one click: they download and get ready on their own, and install together\n• Fixes a key that kept repeating after the connection was lost for a moment\n";
    let chinese = "• 点一下，所有电脑一起升级：各自下载、各自准备，都准备好后一起安装\n• 修正连接短暂中断后，按键连续重复的问题\n";
    update_offer(&[("en", &english.repeat(8)), ("zh-Hans", &chinese.repeat(8))])
}

fn update_computer(name: &str, version: Option<&str>, plan: UpdatePlan) -> UpdateComputer {
    UpdateComputer {
        key: name.into(),
        name: name.into(),
        this: false,
        version: version.map(str::to_owned),
        plan,
        in_run: false,
        stage: ComputerStage::Idle,
        percent: 0,
        error: None,
        needs_permission: false,
    }
}

fn this_computer(plan: UpdatePlan) -> UpdateComputer {
    UpdateComputer {
        this: true,
        ..update_computer("sample-design-studio", Some(OLD_VERSION), plan)
    }
}

/// This computer and three that can be updated along with it.
fn update_group() -> Vec<UpdateComputer> {
    let mut group = vec![this_computer(UpdatePlan::Update)];
    group.extend(
        ["sample-office-pc", "sample-mac-mini", "sample-living-room"]
            .map(|name| update_computer(name, Some(OLD_VERSION), UpdatePlan::Update)),
    );
    group
}

fn update_view(offer: UpdateOffer, computers: Vec<UpdateComputer>) -> UpdateView {
    UpdateView {
        current: OLD_VERSION.into(),
        auto_check: true,
        support: UpdateSupport::Yes,
        check: UpdateCheck::Available,
        offer: Some(offer),
        lead: UpdateLead::Here,
        computers,
        run: None,
    }
}

/// `stages`: how far each of `computers` is.
fn update_run(
    phase: UpdatePhase,
    mut computers: Vec<UpdateComputer>,
    stages: &[(ComputerStage, u8, Option<UpdateError>)],
) -> UpdateView {
    for (computer, (stage, percent, error)) in computers.iter_mut().zip(stages) {
        computer.in_run = true;
        computer.stage = *stage;
        computer.percent = *percent;
        computer.error = *error;
        if *stage == ComputerStage::Done {
            computer.version = Some(NEW_VERSION.into());
            computer.plan = UpdatePlan::Current;
        }
    }
    UpdateView {
        run: Some(UpdateRun {
            version: NEW_VERSION.into(),
            started_by: None,
            phase,
        }),
        ..update_view(short_notes(), computers)
    }
}

fn send_update(window: &MainWindow, view: UpdateView) {
    window.handle_event(&FrontendEvent::Update(Box::new(view)));
}

fn home_update(view: UpdateView) -> gtk::Window {
    let window = main_window_in(Role::Standby, None, test_net(10));
    send_update(&window, view);
    window.upcast()
}

/// The home screen while this computer is updated on its own.
fn home_run(
    phase: UpdatePhase,
    stage: ComputerStage,
    percent: u8,
    error: Option<UpdateError>,
) -> UpdateView {
    let this = vec![this_computer(UpdatePlan::Update)];
    update_run(phase, this, &[(stage, percent, error)])
}

fn update_home() -> gtk::Window {
    home_update(update_view(
        short_notes(),
        vec![this_computer(UpdatePlan::Update)],
    ))
}

fn update_home_notes() -> gtk::Window {
    let window = main_window_in(Role::Standby, None, test_net(10));
    let this = vec![this_computer(UpdatePlan::Update)];
    send_update(&window, update_view(long_notes(), this));
    window.update_card().expand();
    window.upcast()
}

fn update_home_linux() -> gtk::Window {
    let support = UpdateSupport::Platform;
    home_update(UpdateView {
        support,
        ..update_view(
            short_notes(),
            vec![this_computer(UpdatePlan::Manual(support))],
        )
    })
}

fn update_home_disk_image() -> gtk::Window {
    let support = UpdateSupport::DiskImage;
    home_update(UpdateView {
        support,
        ..update_view(
            short_notes(),
            vec![this_computer(UpdatePlan::Manual(support))],
        )
    })
}

fn update_with_choice() -> MainWindow {
    let window = main_window_in(Role::Standby, None, test_net(10));
    window.handle_event(&FrontendEvent::NearbyHosts {
        hosts: vec![
            host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos),
            host_info(FP_7, "sample-gaming-desktop", 22, DeviceOs::Windows),
        ],
        prompt: JoinPrompt::Choose,
    });
    let this = vec![this_computer(UpdatePlan::Update)];
    send_update(&window, update_view(short_notes(), this));
    window
}

fn update_home_prompt() -> gtk::Window {
    update_with_choice().upcast()
}

fn update_home_prompt_open() -> gtk::Window {
    let window = update_with_choice();
    window.update_card().expand();
    window.upcast()
}

fn update_home_reconnect() -> gtk::Window {
    let window = main_window_in(Role::Standby, None, test_net(10));
    window.handle_event(&FrontendEvent::NearbyHosts {
        hosts: vec![host_info(FP_6, "sample-office-imac", 21, DeviceOs::Macos)],
        prompt: JoinPrompt::Reconnect {
            fingerprint: FP_6.into(),
        },
    });
    let this = vec![this_computer(UpdatePlan::Update)];
    send_update(&window, update_view(short_notes(), this));
    window.upcast()
}

fn update_home_downloading() -> gtk::Window {
    let stage = ComputerStage::Downloading;
    home_update(home_run(UpdatePhase::Preparing, stage, 45, None))
}

fn update_home_blocked() -> gtk::Window {
    let error = Some(UpdateError::NoSpace);
    let stage = ComputerStage::Failed;
    home_update(home_run(UpdatePhase::Blocked, stage, 45, error))
}

fn update_home_countdown() -> gtk::Window {
    let phase = UpdatePhase::Countdown { secs: 7 };
    home_update(home_run(phase, ComputerStage::Ready, 100, None))
}

fn update_home_done() -> gtk::Window {
    let stage = ComputerStage::Done;
    home_update(home_run(UpdatePhase::Finished, stage, 100, None))
}

fn update_home_rolled_back() -> gtk::Window {
    let error = Some(UpdateError::DidNotStart);
    let stage = ComputerStage::RolledBack;
    home_update(home_run(UpdatePhase::Finished, stage, 100, error))
}

fn update_home_permission() -> gtk::Window {
    let mut view = home_run(UpdatePhase::Finished, ComputerStage::Done, 100, None);
    view.computers[0].needs_permission = true;
    home_update(view)
}

fn member_update(status: OwnerStatus, view: UpdateView) -> gtk::Window {
    let window = member_with(status, TakeOverStatus::Available);
    send_update(&window, view);
    window.upcast()
}

fn update_member_on_host() -> gtk::Window {
    let this = vec![this_computer(UpdatePlan::Update)];
    let lead = UpdateLead::Host {
        name: "sample-office-imac".into(),
    };
    member_update(
        OwnerStatus::Connected,
        UpdateView {
            lead,
            ..update_view(short_notes(), this)
        },
    )
}

fn update_member_alone() -> gtk::Window {
    let this = vec![this_computer(UpdatePlan::Update)];
    member_update(OwnerStatus::Offline, update_view(short_notes(), this))
}

/// A member while its host updates the group.
fn member_run(phase: UpdatePhase, stage: ComputerStage, percent: u8) -> gtk::Window {
    let mut view = home_run(phase, stage, percent, None);
    if let Some(run) = &mut view.run {
        run.started_by = Some("sample-office-imac".into());
    }
    member_update(OwnerStatus::Connected, view)
}

fn update_member_preparing() -> gtk::Window {
    member_run(UpdatePhase::Preparing, ComputerStage::Downloading, 45)
}

fn update_member_installing() -> gtk::Window {
    member_run(UpdatePhase::Installing, ComputerStage::Installing, 100)
}

fn host_update(view: UpdateView) -> MainWindow {
    let window = canvas_window(three_in_a_row());
    send_update(&window, view);
    window
}

fn update_host() -> gtk::Window {
    let this = vec![this_computer(UpdatePlan::Update)];
    host_update(update_view(short_notes(), this)).upcast()
}

fn update_host_many() -> gtk::Window {
    let mut group = update_group();
    group.truncate(3);
    group.push(update_computer(
        "sample-living-room",
        None,
        UpdatePlan::Offline,
    ));
    group.push(update_computer(
        "sample-linux-box",
        Some(OLD_VERSION),
        UpdatePlan::Manual(UpdateSupport::Platform),
    ));
    group.push(update_computer(
        "sample-meeting-room-with-a-long-name",
        Some("0.19.2"),
        UpdatePlan::TooOld,
    ));
    host_update(update_view(short_notes(), group)).upcast()
}

fn update_host_eleven() -> gtk::Window {
    let mut group = vec![this_computer(UpdatePlan::Update)];
    group.extend((1..=10).map(|n| {
        let plan = match n {
            3 => UpdatePlan::Offline,
            7 => UpdatePlan::TooOld,
            _ => UpdatePlan::Update,
        };
        update_computer(&format!("sample-computer-{n}"), Some(OLD_VERSION), plan)
    }));
    let window = host_window_with(two_waiting_devices(), Some((2, 2)));
    send_update(&window, update_view(long_notes(), group));
    window.upcast()
}

fn update_host_notes() -> gtk::Window {
    let window = host_update(update_view(long_notes(), update_group()));
    window.update_card().expand();
    window.upcast()
}

fn update_host_behind() -> gtk::Window {
    let mut this = this_computer(UpdatePlan::Current);
    this.version = Some(NEW_VERSION.into());
    let late = update_computer("sample-mac-mini", Some(OLD_VERSION), UpdatePlan::Update);
    host_update(UpdateView {
        current: NEW_VERSION.into(),
        ..update_view(short_notes(), vec![this, late])
    })
    .upcast()
}

fn update_host_linux() -> gtk::Window {
    let support = UpdateSupport::Platform;
    let this = this_computer(UpdatePlan::Manual(support));
    let other = update_computer("sample-mac-mini", Some(OLD_VERSION), UpdatePlan::Update);
    host_update(UpdateView {
        support,
        ..update_view(short_notes(), vec![this, other])
    })
    .upcast()
}

fn host_run(
    phase: UpdatePhase,
    stages: &[(ComputerStage, u8, Option<UpdateError>)],
) -> gtk::Window {
    host_update(update_run(phase, update_group(), stages)).upcast()
}

fn update_host_preparing() -> gtk::Window {
    let stages = [
        (ComputerStage::Ready, 100, None),
        (ComputerStage::Downloading, 38, None),
        (ComputerStage::Checking, 100, None),
        (ComputerStage::Idle, 0, None),
    ];
    host_run(UpdatePhase::Preparing, &stages)
}

fn update_host_files() -> gtk::Window {
    let ready = (ComputerStage::Ready, 100, None);
    host_run(UpdatePhase::WaitingForFiles, &[ready; 4])
}

fn update_host_blocked() -> gtk::Window {
    let ready = (ComputerStage::Ready, 100, None);
    let mut stages = [ready; 4];
    stages[2] = (ComputerStage::Failed, 100, Some(UpdateError::NoSpace));
    host_run(UpdatePhase::Blocked, &stages)
}

fn update_host_countdown() -> gtk::Window {
    let ready = (ComputerStage::Ready, 100, None);
    host_run(UpdatePhase::Countdown { secs: 9 }, &[ready; 4])
}

fn update_host_installing() -> gtk::Window {
    let mut stages = [(ComputerStage::Installing, 100, None); 4];
    stages[0].0 = ComputerStage::Ready;
    host_run(UpdatePhase::Installing, &stages)
}

fn update_host_done() -> gtk::Window {
    let done = (ComputerStage::Done, 100, None);
    host_run(UpdatePhase::Finished, &[done; 4])
}

fn update_host_mixed() -> gtk::Window {
    let done = (ComputerStage::Done, 100, None);
    let mut stages = [done; 4];
    stages[2] = (
        ComputerStage::RolledBack,
        100,
        Some(UpdateError::DidNotStart),
    );
    let mut view = update_run(UpdatePhase::Finished, update_group(), &stages);
    view.computers[1].needs_permission = true;
    host_update(view).upcast()
}

fn settings_update(auto_check: bool, check: UpdateCheck) -> gtk::Window {
    let window = launch_at_login_window(true);
    let this = vec![this_computer(UpdatePlan::Update)];
    let view = UpdateView {
        auto_check,
        check,
        ..update_view(short_notes(), this)
    };
    let event = FrontendEvent::Update(Box::new(view));
    dev_snapshot::dispatch_event(&MainWindow::default(), &window, event);
    window
}

fn update_settings_available() -> gtk::Window {
    settings_update(true, UpdateCheck::Available)
}

fn update_settings_current() -> gtk::Window {
    settings_update(false, UpdateCheck::UpToDate)
}

fn update_settings_checking() -> gtk::Window {
    settings_update(true, UpdateCheck::Checking)
}

fn update_settings_failed() -> gtk::Window {
    settings_update(true, UpdateCheck::Failed(UpdateError::NoInfo))
}

/// A notice of the daemon, delivered the way the application does.
fn home_toast() -> gtk::Window {
    let window = main_window_in(Role::Standby, None, test_net(10));
    let settings =
        dev_snapshot::main_window(Vec::new(), HashMap::new(), "sample-design-studio", FP_LOCAL);
    dev_snapshot::forward_requests(&settings, &window);
    when_shown(&window, {
        let settings = settings.clone();
        move |w| {
            let notice = FileTransferNotice::PeerUnsupported {
                peer: "sample-office-imac".into(),
            };
            dev_snapshot::dispatch_event(w, &settings, FrontendEvent::FileTransferNotice(notice));
        }
    });
    window.connect_unmap(move |_| settings.destroy());
    window.upcast()
}

fn settings_language() -> gtk::Window {
    let window =
        dev_snapshot::main_window(Vec::new(), HashMap::new(), "sample-design-studio", FP_LOCAL);
    window.connect_map(|window| {
        let window = window.clone();
        glib::timeout_add_local_once(Duration::from_millis(120), move || {
            let title = roamkey_i18n::translate("language-title", None);
            let row = descendants(&window)
                .into_iter()
                .filter_map(|w| w.downcast::<adw::ComboRow>().ok())
                .find(|row| row.title() == title);
            match row {
                Some(row) => ActionRowExt::activate(&row),
                None => eprintln!("ui_snapshot: no row {title:?}"),
            }
        });
    });
    window
}

fn lock_recovery_locked() -> gtk::Window {
    let addr = SocketAddr::from(([192, 0, 2, 21], 4252));
    dev_snapshot::lock_recovery_window(addr, RemoteHostState::Locked)
}

fn lock_recovery_unavailable() -> gtk::Window {
    let addr = SocketAddr::from(([0x2001, 0xdb8, 0, 0, 0, 0, 0, 0x21], 4252));
    dev_snapshot::lock_recovery_window(addr, RemoteHostState::Unavailable)
}

fn lock_recovery_unlocked() -> gtk::Window {
    let addr = SocketAddr::from(([192, 0, 2, 21], 4252));
    dev_snapshot::lock_recovery_window(addr, RemoteHostState::Unlocked)
}

fn fingerprint() -> gtk::Window {
    dev_snapshot::fingerprint_window(Some(FP_1.into()))
}

fn authorization() -> gtk::Window {
    dev_snapshot::authorization_window(FP_1)
}

fn clipboard_privacy() -> gtk::Window {
    let app = |name: &str| RunningApp {
        display_name: format!("sample-{name}"),
        identifier: format!("com.example.sample-{name}"),
        icon_png: None,
    };
    dev_snapshot::clipboard_privacy_window(
        vec![
            "com.example.sample-passwords".into(),
            "com.example.sample-notes".into(),
        ],
        ["passwords", "notes", "editor", "terminal"].map(app).into(),
    )
}

fn clipboard_privacy_empty() -> gtk::Window {
    dev_snapshot::clipboard_privacy_window(Vec::new(), Vec::new())
}

/// Expand the first descendant row whose GType name is `type_name`.
fn expand_first(root: &impl IsA<gtk::Widget>, type_name: &str) {
    let row = descendants(root)
        .into_iter()
        .filter(|w| w.type_().name() == type_name)
        .find_map(|w| w.downcast::<adw::ExpanderRow>().ok());
    if let Some(row) = row {
        row.set_expanded(true);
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

enum Mode {
    /// One picture of one screen.
    Render {
        screen: &'static Screen,
        output: PathBuf,
        size: (i32, i32),
        lang: Language,
    },
    /// `--all-langs`: `<dir>/<code>/<screen>.png`.
    RenderAll {
        dir: PathBuf,
        screens: Vec<&'static Screen>,
    },
    /// `--check-layout`.
    Check {
        langs: Vec<Language>,
        screens: Vec<&'static Screen>,
        stretch: Vec<(String, usize)>,
    },
}

struct Options {
    mode: Mode,
    dark: bool,
    scale: f32,
}

const USAGE: &str = "usage:
  ui_snapshot list
  ui_snapshot <screen> <out.png> [width height] [--dark] [--scale N] [--lang CODE]
  ui_snapshot --all-langs <dir> [screen...] [--dark] [--scale N]
  ui_snapshot --check-layout [--lang CODE|all] [screen...] [--stretch KEY=N]
  ui_snapshot measure-drag [frames]

Renders a screen with fake data to a PNG without showing a window.
--dark selects the dark style (default light); --scale sets the pixel
density of the output (default 2, i.e. Retina); --lang selects the
language: one of the 18 codes (default en), or the older zh-CN.
--all-langs writes <dir>/<code>/<screen>.png for every language; without
screen names it covers all of them.
--check-layout measures the screens (default: all, in all languages) and
prints the texts that are cut off, stick out, overlap or are not mirrored.
--stretch repeats the text of message KEY N times in every screen, to see
that the check notices it; only for messages without variables.
measure-drag drags one of 16 tiles across the arrangement canvas for a
number of frames (default 120) and prints the time spent per frame.";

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
    let result = if args.first().map(String::as_str) == Some("measure-drag") {
        let frames = args.get(1).map_or(Ok(120), |v| v.parse::<usize>());
        match frames {
            Ok(frames @ 2..=10_000) => measure_drag(frames).map(|()| true),
            _ => Err("frames must be a number from 2 to 10000".into()),
        }
    } else {
        match parse_args(&args) {
            Ok(options) => run(&options),
            Err(e) => {
                eprintln!("ui_snapshot: {e}\n\n{USAGE}");
                return ExitCode::from(2);
            }
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("ui_snapshot: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `false` when the layout check found problems.
fn run(options: &Options) -> Result<bool, String> {
    let _cache = init_ui(options.dark, Language::En)?;
    match &options.mode {
        Mode::Render {
            screen,
            output,
            size,
            lang,
        } => {
            render(screen, *lang, *size, options.scale, output)?;
            println!("{}", output.display());
            Ok(true)
        }
        Mode::RenderAll { dir, screens } => {
            for lang in Language::ALL {
                let dir = dir.join(lang.tag());
                std::fs::create_dir_all(&dir)
                    .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
                for screen in screens {
                    let output = dir.join(format!("{}.png", screen.name));
                    render(screen, lang, screen.size, options.scale, &output)
                        .map_err(|e| format!("{} {}: {e}", lang.tag(), screen.name))?;
                }
                println!("{}: {} screens", dir.display(), screens.len());
            }
            Ok(true)
        }
        Mode::Check {
            langs,
            screens,
            stretch,
        } => layout::check(langs, screens, stretch),
    }
}

fn parse_lang(value: &str) -> Result<Language, String> {
    Language::from_tag(value)
        // The code of Simplified Chinese before there were 18 languages.
        .or_else(|| (value == "zh-CN").then_some(Language::ZhHans))
        .ok_or_else(|| {
            let tags = Language::ALL.map(Language::tag).join(", ");
            format!("invalid --lang {value:?}; available: {tags}, zh-CN")
        })
}

fn find_screen(name: &str) -> Result<&'static Screen, String> {
    SCREENS.iter().find(|s| s.name == name).ok_or_else(|| {
        let names: Vec<_> = SCREENS.iter().map(|s| s.name).collect();
        format!("unknown screen {name:?}; available: {}", names.join(", "))
    })
}

/// The screens with these names, or all of them.
fn find_screens(names: &[&str]) -> Result<Vec<&'static Screen>, String> {
    if names.is_empty() {
        return Ok(SCREENS.iter().collect());
    }
    names.iter().map(|name| find_screen(name)).collect()
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut positional = Vec::new();
    let mut dark = false;
    let mut scale = 2.0_f32;
    let mut lang = None;
    let mut all_langs = None;
    let mut check = false;
    let mut stretch = Vec::new();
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
            "--lang" => lang = Some(iter.next().ok_or("--lang needs a value")?.as_str()),
            "--all-langs" => {
                let dir = iter.next().ok_or("--all-langs needs a directory")?;
                all_langs = Some(PathBuf::from(dir));
            }
            "--check-layout" => check = true,
            "--stretch" => {
                let value = iter.next().ok_or("--stretch needs KEY=N")?;
                let (key, times) = value
                    .split_once('=')
                    .and_then(|(key, n)| Some((key, n.parse::<usize>().ok()?)))
                    .filter(|(_, n)| (2..=100).contains(n))
                    .ok_or_else(|| format!("invalid --stretch {value:?} (KEY=N, N from 2)"))?;
                stretch.push((key.to_owned(), times));
            }
            "-h" | "--help" => return Err("help requested".into()),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            _ => positional.push(arg.as_str()),
        }
    }
    if !stretch.is_empty() && !check {
        return Err("--stretch only works with --check-layout".into());
    }
    let mode = if check {
        if all_langs.is_some() {
            return Err("--check-layout and --all-langs exclude each other".into());
        }
        Mode::Check {
            langs: match lang {
                None | Some("all") => Language::ALL.to_vec(),
                Some(lang) => vec![parse_lang(lang)?],
            },
            screens: find_screens(&positional)?,
            stretch,
        }
    } else if let Some(dir) = all_langs {
        if lang.is_some() {
            return Err("--all-langs already covers every --lang".into());
        }
        Mode::RenderAll {
            dir,
            screens: find_screens(&positional)?,
        }
    } else {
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
        let screen = find_screen(name)?;
        Mode::Render {
            screen,
            output: PathBuf::from(output),
            size: size.unwrap_or(screen.size),
            lang: parse_lang(lang.unwrap_or("en"))?,
        }
    };
    Ok(Options { mode, dark, scale })
}

/// SC-003: drag one of 16 tiles, all with real wallpapers, in a circle around the host, moving it on
/// every frame, and print how long the frames take. Measured from the
/// frame clock's before-paint to its after-paint: the pointer handling
/// (with the preview for each new cell), layout, and drawing.
fn measure_drag(frames: usize) -> Result<(), String> {
    let _cache = init_ui(false, Language::En)?;
    let window = many_pictures_window(15);
    window.set_default_size(900, 580);
    window.set_focusable(false);
    WidgetExt::realize(&window);
    #[cfg(target_os = "macos")]
    macos::make_invisible(window.upcast_ref())?;
    window.present();
    let clock = window.frame_clock().ok_or("window has no frame clock")?;
    let main_context = glib::MainContext::default();
    let canvas = window.arrangement_canvas();
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    let wait = |done: &dyn Fn() -> bool| {
        while !done() {
            if std::time::Instant::now() > deadline {
                return Err("timed out waiting for frames".to_owned());
            }
            clock.request_phase(gdk::FrameClockPhase::PAINT);
            main_context.iteration(true);
        }
        Ok(())
    };
    let settled = Rc::new(Cell::new(false));
    glib::timeout_add_local_once(Duration::from_millis(500), {
        let settled = settled.clone();
        move || settled.set(true)
    });
    wait(&|| settled.get())?;

    let host = canvas.host_tile_bounds().ok_or("no host tile")?;
    let key = many_devices(1)[0].key.clone();
    let start = canvas
        .tile(&key)
        .and_then(|t| t.compute_bounds(&canvas))
        .ok_or("no tile to drag")?
        .center();
    if !canvas.simulate_press((start.x().into(), start.y().into())) {
        return Err("the tile cannot be dragged".into());
    }

    let began = Rc::new(Cell::new(None));
    let times = Rc::new(RefCell::new(Vec::<Duration>::with_capacity(frames)));
    let step = Rc::new(Cell::new(0usize));
    canvas.add_tick_callback({
        let step = step.clone();
        move |canvas, _| {
            let turn = step.replace(step.get() + 1) as f64 / 60.0 * std::f64::consts::TAU;
            // Two cells out: passes over other tiles and free cells alike.
            let radius = (
                f64::from(host.width()) * 2.0,
                f64::from(host.height()) * 2.0,
            );
            let center = host.center();
            canvas.simulate_motion((
                f64::from(center.x() - start.x()) + radius.0 * turn.cos(),
                f64::from(center.y() - start.y()) + radius.1 * turn.sin(),
            ));
            glib::ControlFlow::Continue
        }
    });
    clock.connect_before_paint({
        let began = began.clone();
        move |_| began.set(Some(std::time::Instant::now()))
    });
    clock.connect_after_paint({
        let times = times.clone();
        move |_| {
            if let Some(t) = began.take() {
                times.borrow_mut().push(t.elapsed());
            }
        }
    });
    wait(&|| times.borrow().len() >= frames)?;

    let mut ms: Vec<f64> = times.borrow()[..frames]
        .iter()
        .map(|d| d.as_secs_f64() * 1000.0)
        .collect();
    let average = ms.iter().sum::<f64>() / frames as f64;
    ms.sort_by(f64::total_cmp);
    let p95 = ms[(frames * 95).div_ceil(100) - 1];
    println!(
        "tiles={} frames={frames} build={} average={average:.2}ms p95={p95:.2}ms max={:.2}ms",
        16,
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        ms[frames - 1],
    );
    canvas.simulate_release(false);
    window.destroy();
    Ok(())
}

fn render(
    screen: &Screen,
    lang: Language,
    size: (i32, i32),
    scale: f32,
    output: &Path,
) -> Result<(), String> {
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        if !parent.is_dir() {
            return Err(format!(
                "output directory {} does not exist",
                parent.display()
            ));
        }
    }
    let window = build(screen, lang);
    show(&window, size)?;
    let texture = capture(&window, scale)?;
    texture
        .save_to_png(output)
        .map_err(|e| format!("cannot write {}: {e}", output.display()))?;
    discard(window);
    check_png(output)
}

fn build(screen: &Screen, lang: Language) -> gtk::Window {
    // Also undoes the text direction the previous screen may have set.
    dev_snapshot::set_language(lang.tag());
    (screen.build)()
}

/// Destroy `window` and let that finish, so that it cannot affect the next.
fn discard(window: gtk::Window) {
    window.destroy();
    drop(window);
    let main_context = glib::MainContext::default();
    for _ in 0..100 {
        if !main_context.iteration(false) {
            break;
        }
    }
}

/// Present the window invisibly and wait until it has settled.
fn show(window: &gtk::Window, size: (i32, i32)) -> Result<(), String> {
    window.set_default_size(size.0, size.1);
    window.set_resizable(false);
    window.set_focusable(false);
    // The real pointer may be over the invisible window: no hover colours,
    // no scrollbars that show up when it moves.
    window.set_can_target(false);
    WidgetExt::realize(window);
    #[cfg(target_os = "macos")]
    macos::make_invisible(window.upcast_ref())?;
    // Popovers are native windows of their own.
    #[cfg(target_os = "macos")]
    for popover in descendants(window)
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Popover>().ok())
    {
        popover.set_can_target(false);
        popover.connect_realize(|popover| {
            if let Err(e) = macos::make_invisible(popover.upcast_ref()) {
                eprintln!("ui_snapshot: popover: {e}");
            }
        });
    }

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
    Ok(())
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

/// `--check-layout`: measures screens that are really laid out.
///
/// | rule | broken when |
/// | --- | --- |
/// | `ellipsis` | a text is cut short with "…", except names and addresses ([`may_ellipsize`]) |
/// | `outside` | a text or control sticks out of its widget, a parent or the window |
/// | `overlap` | two texts or controls cover each other |
/// | `button-wrap` | the text of a button takes more than one line |
/// | `size` | the window needs more room than it is designed for |
/// | `glyph` | the fonts lack a character |
/// | `mirror` | right-to-left: something is not mirrored, or the canvas is |
/// | `canvas` | right-to-left: a tile is not where it is in English |
mod layout {
    use std::{collections::BTreeMap, time::Instant};

    use adw::prelude::*;
    use gtk::graphene::{Point, Rect};
    use roamkey_i18n::{Language, translate_in};

    use super::{Screen, build, descendants, discard, show};

    /// Rounding of positions and font metrics.
    const TOLERANCE: f32 = 1.5;

    /// Rule, control, text, and what is wrong.
    type Problem = (&'static str, String, String, String);

    pub fn check(
        langs: &[Language],
        screens: &[&'static Screen],
        stretch: &[(String, usize)],
    ) -> Result<bool, String> {
        let mut failed = 0usize;
        for lang in langs {
            let began = Instant::now();
            // The same control is in many screens: report it once.
            let mut problems: BTreeMap<Problem, Vec<&str>> = BTreeMap::new();
            let mut passed = 0usize;
            for screen in screens {
                let found = check_screen(screen, *lang, stretch)
                    .map_err(|e| format!("{} {}: {e}", lang.tag(), screen.name))?;
                passed += usize::from(found.is_empty());
                for problem in found {
                    let names = problems.entry(problem).or_default();
                    if names.last() != Some(&screen.name) {
                        names.push(screen.name);
                    }
                }
            }
            for ((rule, path, text, detail), names) in &problems {
                println!(
                    "FAIL {} {rule} [{}] {path}: {text:?}: {detail}",
                    lang.tag(),
                    names.join(", ")
                );
            }
            println!(
                "layout {}: {passed} of {} screens passed, {:.0} s",
                lang.tag(),
                screens.len(),
                began.elapsed().as_secs_f32()
            );
            failed += screens.len() - passed;
        }
        let total = langs.len() * screens.len();
        println!("SUMMARY pass={} fail={failed}", total - failed);
        Ok(failed == 0)
    }

    fn check_screen(
        screen: &'static Screen,
        lang: Language,
        stretch: &[(String, usize)],
    ) -> Result<Vec<Problem>, String> {
        let window = build(screen, lang);
        // The size in the app, -1 where the content decides. Screenshots of
        // long windows are taller.
        let design = window.default_size();
        // `show` makes every window fixed.
        let fixed = !window.is_resizable();
        for (key, times) in stretch {
            lengthen(&window, &translate_in(lang, key, None), *times);
        }
        show(&window, screen.size)?;

        // One screen forces right-to-left on any language.
        let rtl = gtk::Widget::default_direction() == gtk::TextDirection::Rtl;
        let mut problems = Vec::new();
        if lang.is_rtl() && !rtl {
            problems.push(problem(
                "mirror",
                &window,
                "the interface runs left to right",
            ));
        }
        window_size(&window, design, fixed, &mut problems);
        let widgets: Vec<_> = descendants(&window)
            .into_iter()
            .filter(|w| w.is_mapped())
            .collect();
        for widget in &widgets {
            label_rules(widget, &mut problems);
        }
        places(&widgets, &mut problems);
        order(&widgets, rtl, &mut problems);
        let tiles = canvas_tiles(&widgets);
        discard(window);

        if lang.is_rtl() {
            let english = build(screen, Language::En);
            show(&english, screen.size)?;
            let expected = canvas_tiles(&descendants(&english));
            compare_tiles(&expected, &tiles, &mut problems);
            discard(english);
        }
        Ok(problems)
    }

    /// Stand-in for a translation that is too long.
    fn lengthen(window: &gtk::Window, text: &str, times: usize) {
        for label in labels(window) {
            if label.text() == text {
                label.set_text(&vec![text; times].join(" "));
            }
        }
    }

    fn labels(root: &impl IsA<gtk::Widget>) -> impl Iterator<Item = gtk::Label> {
        descendants(root)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Label>().ok())
    }

    // ---- Describing a control ----

    fn has_class_above(widget: &gtk::Widget, class: &str) -> bool {
        above(widget).any(|w| w.has_css_class(class))
    }

    /// `widget`, its parent, and so on.
    fn above(widget: &gtk::Widget) -> impl Iterator<Item = gtk::Widget> {
        std::iter::successors(Some(widget.clone()), |w| w.parent())
    }

    fn describe(widget: &gtk::Widget) -> String {
        let mut out = widget.type_().name().to_owned();
        if let Some(id) = widget_id(widget) {
            out.push('#');
            out.push_str(&id);
        }
        for class in widget.css_classes() {
            out.push('.');
            out.push_str(&class);
        }
        out
    }

    /// The `id` in the `.ui` file.
    fn widget_id(widget: &gtk::Widget) -> Option<String> {
        let id = widget
            .dynamic_cast_ref::<gtk::Buildable>()?
            .buildable_id()?;
        (!id.is_empty() && !id.starts_with("___")).then(|| id.to_string())
    }

    /// From the closest parent with an `id` in our own files down to
    /// `widget`, after the window.
    fn path(widget: &gtk::Widget) -> String {
        let mut parts = Vec::new();
        let mut top = widget.clone();
        let mut named = false;
        for w in above(widget) {
            if !named {
                parts.push(describe(&w));
                named = widget_id(&w).is_some() && !w.type_().name().starts_with("Gdk");
            }
            top = w;
        }
        if top != *widget {
            let name = top.type_().name().to_owned();
            if parts.last().is_none_or(|last| !last.starts_with(&name)) {
                parts.push(name);
            }
        }
        parts.reverse();
        parts.join(" > ")
    }

    /// The text of a label, or of the labels inside a control.
    fn text_of(widget: &gtk::Widget) -> String {
        if widget.is::<gtk::Window>() {
            return String::new();
        }
        let texts: Vec<String> = labels(widget)
            .filter(|l| l.is_mapped())
            .map(|l| l.text().into())
            .collect();
        texts.join(" | ")
    }

    fn problem(
        rule: &'static str,
        widget: &impl IsA<gtk::Widget>,
        detail: impl Into<String>,
    ) -> Problem {
        let widget = widget.as_ref();
        (rule, path(widget), text_of(widget), detail.into())
    }

    // ---- Window size ----

    fn window_size(
        window: &gtk::Window,
        (width, height): (i32, i32),
        fixed: bool,
        problems: &mut Vec<Problem>,
    ) {
        if width <= 0 {
            return;
        }
        let needs_width = window.measure(gtk::Orientation::Horizontal, -1).0;
        if needs_width > width {
            problems.push(problem(
                "size",
                &widest(window.upcast_ref()),
                format!("window needs a width of {needs_width}, designed for {width}"),
            ));
        }
        if height <= 0 {
            return;
        }
        let (min, natural, ..) = window.measure(gtk::Orientation::Vertical, width.max(needs_width));
        // A fixed window cannot be made larger to see the rest.
        let needs_height = if fixed { natural } else { min };
        if needs_height > height {
            problems.push(problem(
                "size",
                window,
                format!("window needs a height of {needs_height}, designed for {height}"),
            ));
        }
    }

    /// What makes `root` as wide as it is: a single control, or a row of
    /// several.
    fn widest(root: &gtk::Widget) -> gtk::Widget {
        let mut widget = root.clone();
        loop {
            let children: Vec<_> =
                std::iter::successors(widget.first_child(), |c| c.next_sibling())
                    .filter(|c| c.is_mapped() && !c.is::<gtk::Native>())
                    .collect();
            let row = widget
                .downcast_ref::<gtk::Box>()
                .is_some_and(|b| b.orientation() == gtk::Orientation::Horizontal);
            let next = children
                .into_iter()
                .max_by_key(|c| c.measure(gtk::Orientation::Horizontal, -1).0);
            match next {
                Some(next) if !row || widget.observe_children().n_items() == 1 => widget = next,
                _ => return widget,
            }
        }
    }

    // ---- Texts ----

    /// Texts that are data of the user or the system, not translations, and
    /// may be cut short:
    ///
    /// - `.tile-name`, `.tile-subtitle`: computer name; system and address
    /// - `.computer-name`: this computer's name on the home and member screens
    /// - `.update-name`: computer name in the list of the update card
    /// - `.host-choice`: computer name and address in the list of hosts
    ///   (its buttons are not exempt)
    /// - `GtkListItemWidget` and `AdwComboRow#app_picker` of the clipboard
    ///   privacy dialog: names of apps
    fn may_ellipsize(label: &gtk::Widget) -> bool {
        const NAMES: [&str; 4] = ["tile-name", "tile-subtitle", "computer-name", "update-name"];
        const ROWS: [&str; 1] = ["host-choice"];
        if NAMES.iter().any(|class| label.has_css_class(class)) {
            return true;
        }
        if button_of(label).is_some() {
            return false;
        }
        ROWS.iter().any(|class| has_class_above(label, class)) || is_app_name(label)
    }

    fn is_app_name(label: &gtk::Widget) -> bool {
        above(label).any(|w| widget_id(&w).as_deref() == Some("app_picker"))
            && !label.has_css_class("title")
    }

    fn button_of(widget: &gtk::Widget) -> Option<gtk::Widget> {
        above(widget).find(|w| w.is::<gtk::Button>() || w.type_().name() == "GtkModelButton")
    }

    /// Where the text of `label` is, in the label's coordinates.
    fn text_rect(label: &gtk::Label) -> Rect {
        let (x, y) = label.layout_offsets();
        let logical = label.layout().pixel_extents().1;
        Rect::new(
            (x + logical.x()) as f32,
            (y + logical.y()) as f32,
            logical.width() as f32,
            logical.height() as f32,
        )
    }

    fn label_rules(widget: &gtk::Widget, problems: &mut Vec<Problem>) {
        let Some(label) = widget.downcast_ref::<gtk::Label>() else {
            return;
        };
        if label.text().is_empty() {
            return;
        }
        let layout = label.layout();
        if layout.is_ellipsized() && !may_ellipsize(widget) {
            problems.push(problem("ellipsis", widget, "cut short"));
        }
        let lines = layout.line_count();
        // The one button that contains a computer name is meant to wrap.
        if lines > 1 && button_of(widget).is_some() && !has_class_above(widget, "reconnect") {
            problems.push(problem("button-wrap", widget, format!("{lines} lines")));
        }
        if layout.unknown_glyphs_count() > 0 {
            problems.push(problem("glyph", widget, "characters without a font"));
        }
    }

    // ---- Places ----

    /// `rect` of `widget` in the coordinates of `ancestor`.
    fn place(widget: &gtk::Widget, rect: &Rect, ancestor: &gtk::Widget) -> Option<Rect> {
        let corner = |x: f32, y: f32| widget.compute_point(ancestor, &Point::new(x, y));
        let a = corner(rect.x(), rect.y())?;
        let b = corner(rect.x() + rect.width(), rect.y() + rect.height())?;
        Some(Rect::new(a.x(), a.y(), b.x() - a.x(), b.y() - a.y()))
    }

    /// How far `rect` sticks out of a box of this size, horizontally and
    /// vertically.
    fn excess(rect: &Rect, width: f32, height: f32) -> (f32, f32) {
        (
            (-rect.x()).max(rect.x() + rect.width() - width),
            (-rect.y()).max(rect.y() + rect.height() - height),
        )
    }

    /// Whether the user can bring hidden parts of the content into view,
    /// horizontally and vertically.
    fn scrolls(widget: &gtk::Widget) -> (bool, bool) {
        if let Some(scroller) = widget.downcast_ref::<gtk::ScrolledWindow>() {
            let (h, v) = scroller.policy();
            return (h != gtk::PolicyType::Never, v != gtk::PolicyType::Never);
        }
        let canvas = widget.type_().name() == "RoamKeyArrangementCanvas";
        (canvas, canvas)
    }

    /// Follow `rect` up to its window or popover. Returns the part that is
    /// not scrolled away, or the parent it sticks out of.
    fn visible_part(
        widget: &gtk::Widget,
        rect: Rect,
    ) -> Result<Option<(gtk::Widget, Rect)>, (gtk::Widget, String)> {
        let mut shown = rect;
        let in_scale = widget.ancestor(gtk::Scale::static_type()).is_some();
        for ancestor in above(widget) {
            let Some(mut here) = place(widget, &shown, &ancestor) else {
                return Ok(None);
            };
            let (w, h) = (ancestor.width() as f32, ancestor.height() as f32);
            let (scroll_x, scroll_y) = scrolls(&ancestor);
            if scroll_x || scroll_y {
                let clip = Rect::new(
                    if scroll_x { 0.0 } else { here.x() },
                    if scroll_y { 0.0 } else { here.y() },
                    if scroll_x { w } else { here.width() },
                    if scroll_y { h } else { here.height() },
                );
                match here.intersection(&clip) {
                    Some(part) => here = part,
                    None => return Ok(None),
                }
                let back = ancestor.compute_point(widget, &Point::new(here.x(), here.y()));
                let end = ancestor.compute_point(
                    widget,
                    &Point::new(here.x() + here.width(), here.y() + here.height()),
                );
                let (Some(a), Some(b)) = (back, end) else {
                    return Ok(None);
                };
                shown = Rect::new(a.x(), a.y(), b.x() - a.x(), b.y() - a.y());
            }
            // GtkScale centres the texts of its first and last mark on its
            // ends, so they reach into the margin around it. That is fine
            // as long as they stay in the window and clear of others.
            let marks = in_scale && !ancestor.is::<gtk::Native>();
            // Larger than what is visible of it; its scrolled window decides.
            let scrolled = ancestor.is::<gtk::Viewport>() || ancestor.is::<gtk::ListView>();
            let (dx, dy) = excess(&here, w, h);
            if !(marks || scrolled) && dx.max(dy) > TOLERANCE {
                let side = if dx > dy { "sideways" } else { "vertically" };
                return Err((ancestor.clone(), format!("by {:.0} px {side}", dx.max(dy))));
            }
            if ancestor.is::<gtk::Native>() {
                return Ok(Some((ancestor, here)));
            }
        }
        Ok(None)
    }

    fn is_control(widget: &gtk::Widget) -> bool {
        widget.is::<gtk::Button>()
            || widget.is::<gtk::Switch>()
            || widget.is::<gtk::Entry>()
            || widget.is::<gtk::Scale>()
            || widget.is::<gtk::DropDown>()
            || widget.is::<gtk::Image>()
            || widget.type_().name() == "GtkModelButton"
    }

    /// Rules `outside` and `overlap`.
    fn places(widgets: &[gtk::Widget], problems: &mut Vec<Problem>) {
        // In a window that is too wide everything sticks out.
        let too_wide = problems.iter().any(|p| p.0 == "size");
        let mut placed = Vec::new();
        let mut outside: Vec<&gtk::Widget> = Vec::new();
        for widget in widgets {
            let rect = match widget.downcast_ref::<gtk::Label>() {
                Some(label) if label.text().is_empty() => continue,
                Some(label) => text_rect(label),
                None if is_control(widget) => {
                    Rect::new(0.0, 0.0, widget.width() as f32, widget.height() as f32)
                }
                None => continue,
            };
            match visible_part(widget, rect) {
                Ok(Some((root, rect))) => placed.push((widget, root, rect)),
                Ok(None) => {}
                // Along with a control goes what is in it.
                Err(_) if too_wide || outside.iter().any(|o| widget.is_ancestor(*o)) => {}
                Err((ancestor, how)) => {
                    outside.push(widget);
                    let detail = format!("sticks out of {} {how}", describe(&ancestor));
                    problems.push(problem("outside", widget, detail));
                }
            }
        }
        for (i, (a, root, rect)) in placed.iter().enumerate() {
            for (b, other_root, other) in &placed[i + 1..] {
                if root != other_root || b.is_ancestor(*a) || may_cover(a, b) {
                    continue;
                }
                let Some(common) = rect.intersection(other) else {
                    continue;
                };
                if common.width() > TOLERANCE && common.height() > TOLERANCE {
                    let detail = format!(
                        "covers {} {:?} by {:.0}x{:.0} px",
                        path(b),
                        text_of(b),
                        common.width(),
                        common.height()
                    );
                    problems.push(problem("overlap", *a, detail));
                }
            }
        }
    }

    /// Things that lie on top of others on purpose: a toast, on the canvas
    /// the tile being dragged and the "Fit to Window" button, the picture of
    /// a waiting card that is dragged (and the guide's copy of one), and a
    /// waiting card's round button, which only shows under the pointer.
    fn may_cover(a: &gtk::Widget, b: &gtk::Widget) -> bool {
        let on_top = |w: &gtk::Widget| {
            above(w).any(|w| {
                w.type_().name() == "AdwToastWidget"
                    || w.has_css_class("lifted")
                    || w.has_css_class("arrangement-fit")
                    || w.has_css_class("drag-ghost")
                    || w.has_css_class("pending-close")
            })
        };
        on_top(a) != on_top(b)
    }

    // ---- Right to left ----

    /// The direction `widget` has to have; `None` if it follows from the
    /// content: GTK aligns what is typed into an entry by its characters.
    fn wanted_direction(widget: &gtk::Widget, rtl: bool) -> Option<gtk::TextDirection> {
        // The canvas stands for the desk, so it is never mirrored. Keyboard
        // shortcuts are written left to right in every language.
        let shortcut = widget.is::<gtk::Label>()
            && above(widget).any(|w| widget_id(&w).as_deref() == Some("release_shortcut_button"));
        if shortcut || widget.type_().name() == "RoamKeyArrangementCanvas" {
            return rtl.then_some(gtk::TextDirection::Ltr);
        }
        if widget.is::<gtk::Text>() {
            return None;
        }
        Some(if rtl {
            gtk::TextDirection::Rtl
        } else {
            gtk::TextDirection::Ltr
        })
    }

    /// Every widget runs in the direction of the language, and the children
    /// of a horizontal box are in that order.
    fn order(widgets: &[gtk::Widget], rtl: bool, problems: &mut Vec<Problem>) {
        for widget in widgets {
            let direction = widget.direction();
            if let Some(wanted) = wanted_direction(widget, rtl) {
                if direction != wanted {
                    let detail = format!("runs {direction:?}, expected {wanted:?}");
                    problems.push(problem("mirror", widget, detail));
                }
            }
            let horizontal = widget
                .downcast_ref::<gtk::Box>()
                .is_some_and(|b| b.orientation() == gtk::Orientation::Horizontal);
            if !horizontal {
                continue;
            }
            let children: Vec<_> =
                std::iter::successors(widget.first_child(), |c| c.next_sibling())
                    .filter(|c| c.is_mapped() && c.width() > 0 && !c.is::<gtk::Native>())
                    .filter_map(|c| c.compute_bounds(widget))
                    .collect();
            let ordered = children.windows(2).all(|pair| {
                if direction == gtk::TextDirection::Rtl {
                    pair[0].x() >= pair[1].x()
                } else {
                    pair[0].x() <= pair[1].x()
                }
            });
            if !ordered {
                problems.push(problem("mirror", widget, "children in the wrong order"));
            }
        }
    }

    struct Tiles {
        canvas: (i32, i32),
        bounds: Vec<Rect>,
    }

    fn canvas_tiles(widgets: &[gtk::Widget]) -> Option<Tiles> {
        let canvas = widgets
            .iter()
            .find(|w| w.is_mapped() && w.type_().name() == "RoamKeyArrangementCanvas")?;
        let bounds = descendants(canvas)
            .iter()
            .filter(|w| w.is_mapped() && w.type_().name() == "RoamKeyDeviceTile")
            .filter_map(|w| w.compute_bounds(canvas))
            .collect();
        Some(Tiles {
            canvas: (canvas.width(), canvas.height()),
            bounds,
        })
    }

    /// Tiles come in the order of the devices in both. Texts below the
    /// canvas may take more lines and leave it less room, which moves and
    /// scales everything; then only the grid is compared.
    fn compare_tiles(english: &Option<Tiles>, other: &Option<Tiles>, problems: &mut Vec<Problem>) {
        let (Some(english), Some(other)) = (english, other) else {
            return;
        };
        let same_size = english.canvas == other.canvas;
        let place = |tiles: &Tiles, rect: &Rect| {
            if same_size {
                return (rect.x(), rect.y());
            }
            let first = &tiles.bounds[0];
            (
                (rect.x() - first.x()) / first.width() * 100.0,
                (rect.y() - first.y()) / first.height() * 100.0,
            )
        };
        let unequal = english.bounds.len() != other.bounds.len()
            || english.bounds.iter().zip(&other.bounds).any(|(a, b)| {
                let (a, b) = (place(english, a), place(other, b));
                (a.0 - b.0).abs() > 1.0 || (a.1 - b.1).abs() > 1.0
            });
        if unequal {
            let show = |tiles: &Tiles| -> Vec<(i32, i32)> {
                let round = |r: &Rect| (r.x().round() as i32, r.y().round() as i32);
                tiles.bounds.iter().map(round).collect()
            };
            problems.push((
                "canvas",
                "RoamKeyArrangementCanvas".into(),
                String::new(),
                format!("tiles at {:?}, in English {:?}", show(other), show(english)),
            ));
        }
    }
}

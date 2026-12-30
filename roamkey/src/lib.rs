pub mod autostart;
mod capture;
pub mod capture_test;
pub mod client;
pub mod config;
mod connect;
mod crypto;
#[cfg(all(unix, not(target_os = "macos")))]
pub mod desktop_install;
mod discovery;
mod dns;
mod emulation;
pub mod emulation_test;
mod exit_edges;
pub mod file_log;
mod file_transfer;
pub mod firewall;
pub mod group;
pub mod identity;
mod latency;
mod listen;
#[cfg(target_os = "macos")]
mod macos_power;
#[cfg(target_os = "macos")]
pub mod macos_session;
#[cfg(target_os = "macos")]
pub mod macos_tcc_probe;
#[cfg(target_os = "macos")]
pub mod macos_tcc_watch;
mod network;
mod notify;
pub mod panic_log;
mod pictures;
mod reliable_input;
pub mod roles;
mod route;
pub mod service;
pub mod update;
mod wallpaper;
#[cfg(windows)]
pub mod windows_console;

#[cfg(any(target_os = "macos", windows))]
pub use file_transfer::drag::native_drop;

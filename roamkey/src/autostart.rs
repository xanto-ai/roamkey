//! Start RoamKey when the user logs in (`launch_at_login`).
//!
//! - macOS: a LaunchAgent plist in `$HOME/Library/LaunchAgents` that runs
//!   `/usr/bin/open -g -a <bundle> --args --hidden`, so the system sees the
//!   same app identity (and privacy grants) as a manual launch. Only the
//!   file is written or removed; `launchctl` is never called, which would
//!   start a second instance right away.
//! - Windows: the `RoamKey` value under
//!   `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, via `reg.exe`.
//! - Linux: `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop`.
//!
//! Locations derive from `HOME` / `XDG_CONFIG_HOME`, like the config file,
//! so an instance run with its own `HOME` never touches the real login
//! items. Development builds (inside a `target` directory, or outside an
//! `.app` bundle on macOS) are never registered.
//!
//! Everything except the thin OS layer at the bottom is a pure function
//! that compiles and is tested on every system.

use std::{
    ffi::OsStr,
    fs, io,
    path::{Component, Path, PathBuf},
};

/// LaunchAgent label and Linux desktop-file stem.
pub const LABEL: &str = "com.roamkey.RoamKey";
/// Registry key holding per-user login programs.
pub const WINDOWS_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
/// Name of RoamKey's value under [`WINDOWS_RUN_KEY`].
pub const WINDOWS_VALUE_NAME: &str = "RoamKey";

/// What [`sync`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Already as desired.
    Unchanged,
    /// The login item was created or corrected.
    Written,
    /// The login item was removed.
    Removed,
    /// Registration was wanted but this is a development build.
    SkippedDevBuild,
    /// Registration was wanted but the program runs in a Flatpak sandbox:
    /// the host desktop cannot see the sandbox's config directory, nor the
    /// program path inside it, so nothing was written.
    SkippedSandbox,
}

/// `X.app/Contents/MacOS/<exe>` → `X.app`.
pub fn app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.file_name() == Some(OsStr::new("MacOS"))
        && contents.file_name() == Some(OsStr::new("Contents"))
        && bundle.extension() == Some(OsStr::new("app")))
    .then(|| bundle.to_path_buf())
}

/// Whether `exe` is a development build that must not be registered: it
/// lives below a `target` directory, or (on macOS) outside an app bundle.
pub fn is_dev_build(exe: &Path, macos: bool) -> bool {
    let in_target = exe
        .components()
        .any(|c| matches!(c, Component::Normal(name) if name == "target"));
    in_target || (macos && app_bundle(exe).is_none())
}

fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// `$HOME/Library/LaunchAgents/com.roamkey.RoamKey.plist`.
pub fn macos_plist_path(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents")
        .join(format!("{LABEL}.plist"))
}

/// LaunchAgent opening `bundle` hidden, once per login.
pub fn macos_plist(bundle: &Path) -> String {
    let args = [
        "/usr/bin/open",
        "-g",
        "-a",
        &bundle.to_string_lossy(),
        "--args",
        "--hidden",
    ]
    .iter()
    .map(|a| format!("\t\t<string>{}</string>\n", xml_escape(a)))
    .collect::<String>();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \t<key>Label</key>\n\
         \t<string>{LABEL}</string>\n\
         \t<key>ProgramArguments</key>\n\
         \t<array>\n\
         {args}\
         \t</array>\n\
         \t<key>RunAtLoad</key>\n\
         \t<true/>\n\
         </dict>\n\
         </plist>\n"
    )
}

/// `<config home>/autostart/com.roamkey.RoamKey.desktop`.
pub fn linux_desktop_path(config_home: &Path) -> PathBuf {
    config_home
        .join("autostart")
        .join(format!("{LABEL}.desktop"))
}

/// One `Exec=` argument, quoted per the Desktop Entry spec: arguments
/// with reserved characters are double-quoted with `"`, `` ` ``, `$` and
/// `\` backslash-escaped; `%` is doubled (field codes).
fn desktop_exec_arg(arg: &str) -> String {
    const RESERVED: &[char] = &[
        ' ', '\t', '\n', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(',
        ')', '`',
    ];
    let arg = arg.replace('%', "%%");
    if !arg.contains(RESERVED) {
        return arg;
    }
    let mut out = String::from("\"");
    for c in arg.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Escape a desktop-file string value (applied after the `Exec` quoting).
fn desktop_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('\r', "\\r")
}

/// Autostart desktop entry running `exe --hidden`.
pub fn linux_desktop_entry(exe: &Path) -> String {
    let exec = format!("{} --hidden", desktop_exec_arg(&exe.to_string_lossy()));
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=RoamKey\n\
         Comment=Start RoamKey in the background when you sign in\n\
         Exec={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        desktop_string(&exec)
    )
}

/// Registry value data: `"<exe>" --hidden`.
pub fn windows_run_value(exe: &Path) -> String {
    format!("\"{}\" --hidden", exe.to_string_lossy())
}

/// `reg.exe` arguments that set the value to `data`.
pub fn reg_add_args(data: &str) -> Vec<String> {
    [
        "add",
        WINDOWS_RUN_KEY,
        "/v",
        WINDOWS_VALUE_NAME,
        "/t",
        "REG_SZ",
        "/d",
        data,
        "/f",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// `reg.exe` arguments that delete the value.
pub fn reg_delete_args() -> Vec<String> {
    ["delete", WINDOWS_RUN_KEY, "/v", WINDOWS_VALUE_NAME, "/f"]
        .map(str::to_owned)
        .to_vec()
}

/// `reg.exe` arguments that print the value.
pub fn reg_query_args() -> Vec<String> {
    ["query", WINDOWS_RUN_KEY, "/v", WINDOWS_VALUE_NAME]
        .map(str::to_owned)
        .to_vec()
}

/// Extract RoamKey's value data from `reg query` output, whose data line
/// reads `    RoamKey    REG_SZ    <data>`. The value name and type are
/// not localized.
pub fn parse_reg_query(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix(WINDOWS_VALUE_NAME)?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let rest = rest.trim_start().strip_prefix("REG_")?;
        let (_, data) = rest.split_once(char::is_whitespace)?;
        Some(data.trim().to_owned())
    })
}

/// Make the file at `path` hold exactly `desired`, or not exist when
/// `desired` is `None`. Rewrites only when the content differs.
pub fn reconcile_file(path: &Path, desired: Option<&str>) -> io::Result<Change> {
    match desired {
        Some(content) => {
            if fs::read_to_string(path).is_ok_and(|current| current == content) {
                return Ok(Change::Unchanged);
            }
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(path, content)?;
            Ok(Change::Written)
        }
        None => match fs::remove_file(path) {
            Ok(()) => Ok(Change::Removed),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Change::Unchanged),
            Err(e) => Err(e),
        },
    }
}

/// Whether registering must be skipped: a Flatpak sandbox (`sandbox`, i.e.
/// `/.flatpak-info` exists) on Linux (`linux`). Disabling is never skipped.
pub fn skips_registration_in_sandbox(enabled: bool, linux: bool, sandbox: bool) -> bool {
    enabled && linux && sandbox
}

/// Bring the login item in line with `enabled` for the running program:
/// create or correct it when enabled (unless this is a development
/// build), remove it when disabled. Blocking (file I/O, `reg.exe`).
pub fn sync(enabled: bool) -> io::Result<Change> {
    let exe = std::env::current_exe()?;
    if enabled && is_dev_build(&exe, cfg!(target_os = "macos")) {
        log::debug!(
            "not registering development build {} to start at login",
            exe.display()
        );
        return Ok(Change::SkippedDevBuild);
    }
    let sandbox = Path::new("/.flatpak-info").exists();
    if skips_registration_in_sandbox(enabled, cfg!(target_os = "linux"), sandbox) {
        log::debug!("not registering to start at login inside a Flatpak sandbox");
        return Ok(Change::SkippedSandbox);
    }
    os::sync(&exe, enabled)
}

/// Whether a login item for RoamKey exists (whatever program it names).
pub fn is_registered() -> io::Result<bool> {
    os::is_registered()
}

#[cfg(target_os = "macos")]
mod os {
    use super::*;

    fn plist_path() -> io::Result<PathBuf> {
        let home = std::env::var_os("HOME")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
        Ok(macos_plist_path(Path::new(&home)))
    }

    pub(super) fn sync(exe: &Path, enabled: bool) -> io::Result<Change> {
        let desired = if enabled {
            let bundle = app_bundle(exe).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "not inside an app bundle")
            })?;
            Some(macos_plist(&bundle))
        } else {
            None
        };
        reconcile_file(&plist_path()?, desired.as_deref())
    }

    pub(super) fn is_registered() -> io::Result<bool> {
        Ok(plist_path()?.exists())
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod os {
    use super::*;

    fn desktop_path() -> io::Result<PathBuf> {
        let config_home = match std::env::var_os("XDG_CONFIG_HOME") {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => {
                let home = std::env::var_os("HOME")
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
                PathBuf::from(home).join(".config")
            }
        };
        Ok(linux_desktop_path(&config_home))
    }

    pub(super) fn sync(exe: &Path, enabled: bool) -> io::Result<Change> {
        let desired = enabled.then(|| linux_desktop_entry(exe));
        reconcile_file(&desktop_path()?, desired.as_deref())
    }

    pub(super) fn is_registered() -> io::Result<bool> {
        Ok(desktop_path()?.exists())
    }
}

#[cfg(windows)]
mod os {
    use super::*;
    use std::process::{Command, Stdio};

    /// Keeps a console window from flashing up: the app has no console.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn reg(args: &[String]) -> io::Result<std::process::Output> {
        use std::os::windows::process::CommandExt;
        Command::new("reg.exe")
            .args(args)
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    }

    fn current_value() -> io::Result<Option<String>> {
        let out = reg(&reg_query_args())?;
        // A missing value makes `reg query` fail.
        Ok(out
            .status
            .success()
            .then(|| parse_reg_query(&String::from_utf8_lossy(&out.stdout)))
            .flatten())
    }

    fn checked(out: std::process::Output, what: &str) -> io::Result<()> {
        if out.status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "reg.exe {what} failed ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )))
        }
    }

    pub(super) fn sync(exe: &Path, enabled: bool) -> io::Result<Change> {
        let current = current_value()?;
        if enabled {
            let desired = windows_run_value(exe);
            if current.as_deref() == Some(desired.as_str()) {
                return Ok(Change::Unchanged);
            }
            checked(reg(&reg_add_args(&desired))?, "add")?;
            Ok(Change::Written)
        } else if current.is_some() {
            checked(reg(&reg_delete_args())?, "delete")?;
            Ok(Change::Removed)
        } else {
            Ok(Change::Unchanged)
        }
    }

    pub(super) fn is_registered() -> io::Result<bool> {
        Ok(current_value()?.is_some())
    }
}

#[cfg(not(any(unix, windows)))]
mod os {
    use super::*;

    pub(super) fn sync(_exe: &Path, _enabled: bool) -> io::Result<Change> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "launch at login is not supported on this system",
        ))
    }

    pub(super) fn is_registered() -> io::Result<bool> {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch directory removed (by its exact path) on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "roamkey-autostart-{tag}-{}-{:016x}",
                std::process::id(),
                crate::file_transfer::tls::random_u64()
            ));
            fs::create_dir(&dir).expect("create scratch dir");
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const ODD: &str = "/Applications/R&D \"x\" 'q' 漫键/RoamKey.app";

    #[test]
    fn app_bundle_is_derived_from_the_executable() {
        assert_eq!(
            app_bundle(Path::new(
                "/Applications/RoamKey.app/Contents/MacOS/roamkey"
            )),
            Some(PathBuf::from("/Applications/RoamKey.app"))
        );
        assert_eq!(app_bundle(Path::new("/usr/local/bin/roamkey")), None);
        assert_eq!(
            app_bundle(Path::new("/Applications/RoamKey/Contents/MacOS/roamkey")),
            None
        );
    }

    #[test]
    fn development_builds_are_recognized() {
        let installed = Path::new("/Applications/RoamKey.app/Contents/MacOS/roamkey");
        assert!(!is_dev_build(installed, true));
        assert!(is_dev_build(
            Path::new("/src/roamkey/target/release/bundle/RoamKey.app/Contents/MacOS/roamkey"),
            true
        ));
        assert!(is_dev_build(
            Path::new("/src/roamkey/target/debug/roamkey"),
            false
        ));
        // Outside a bundle only counts on macOS.
        assert!(is_dev_build(Path::new("/usr/local/bin/roamkey"), true));
        assert!(!is_dev_build(Path::new("/usr/local/bin/roamkey"), false));
        // A directory merely *named* like target doesn't count.
        assert!(!is_dev_build(Path::new("/opt/targets/roamkey"), false));
    }

    #[test]
    fn flatpak_sandbox_skips_registration_only() {
        assert!(skips_registration_in_sandbox(true, true, true));
        // Removing a login item is never skipped.
        assert!(!skips_registration_in_sandbox(false, true, true));
        // Outside a sandbox, or off Linux, registration proceeds.
        assert!(!skips_registration_in_sandbox(true, true, false));
        assert!(!skips_registration_in_sandbox(true, false, true));
    }

    #[test]
    fn macos_plist_opens_the_bundle_hidden_and_escapes_xml() {
        let plist = macos_plist(Path::new(ODD));
        assert!(plist.contains("<string>com.roamkey.RoamKey</string>"));
        assert!(plist.contains(
            "<string>/usr/bin/open</string>\n\t\t<string>-g</string>\n\t\t<string>-a</string>\n"
        ));
        assert!(plist.contains(
            "<string>/Applications/R&amp;D &quot;x&quot; &apos;q&apos; 漫键/RoamKey.app</string>"
        ));
        assert!(plist.contains("<string>--args</string>\n\t\t<string>--hidden</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>\n\t<true/>"));
        assert!(!plist.contains("R&D"), "raw ampersand must not appear");
        assert_eq!(
            macos_plist_path(Path::new("/Users/me")),
            PathBuf::from("/Users/me/Library/LaunchAgents/com.roamkey.RoamKey.plist")
        );
    }

    #[test]
    fn linux_desktop_entry_quotes_exec_per_spec() {
        let plain = linux_desktop_entry(Path::new("/usr/bin/roamkey"));
        assert!(
            plain.contains("\nExec=/usr/bin/roamkey --hidden\n"),
            "{plain}"
        );

        let odd = linux_desktop_entry(Path::new("/opt/R&D \"x\" $HOME 100% 漫键/roamkey"));
        // Arg quoting: `"` and `$` escaped with `\`; then string escaping
        // doubles every backslash; `%` becomes `%%`.
        assert!(
            odd.contains(
                "\nExec=\"/opt/R&D \\\\\"x\\\\\" \\\\$HOME 100%% 漫键/roamkey\" --hidden\n"
            ),
            "{odd}"
        );
        assert_eq!(
            linux_desktop_path(Path::new("/home/me/.config")),
            PathBuf::from("/home/me/.config/autostart/com.roamkey.RoamKey.desktop")
        );
    }

    #[test]
    fn windows_run_value_and_reg_arguments() {
        let exe = Path::new(r"C:\Program Files\R&D 'x' 漫键\roamkey.exe");
        let value = windows_run_value(exe);
        assert_eq!(
            value,
            r#""C:\Program Files\R&D 'x' 漫键\roamkey.exe" --hidden"#
        );
        // Each piece is a separate argument; nothing goes through a shell.
        assert_eq!(
            reg_add_args(&value),
            vec![
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "RoamKey",
                "/t",
                "REG_SZ",
                "/d",
                value.as_str(),
                "/f",
            ]
        );
        assert_eq!(reg_delete_args()[0], "delete");
        assert_eq!(reg_query_args()[0], "query");
    }

    #[test]
    fn reg_query_output_is_parsed() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    RoamKeyOld    REG_SZ    nope\r\n    RoamKey    REG_SZ    \"C:\\Program Files\\RoamKey\\roamkey.exe\" --hidden\r\n\r\n";
        assert_eq!(
            parse_reg_query(output).as_deref(),
            Some(r#""C:\Program Files\RoamKey\roamkey.exe" --hidden"#)
        );
        assert_eq!(parse_reg_query("ERROR: not found"), None);
        assert_eq!(parse_reg_query(""), None);
    }

    #[test]
    fn file_login_item_is_written_kept_corrected_and_removed() {
        let scratch = Scratch::new("cycle");
        for (path, first, second) in [
            (
                macos_plist_path(&scratch.0),
                macos_plist(Path::new("/Applications/RoamKey.app")),
                macos_plist(Path::new("/Users/me/Apps/RoamKey.app")),
            ),
            (
                linux_desktop_path(&scratch.0.join(".config")),
                linux_desktop_entry(Path::new("/usr/bin/roamkey")),
                linux_desktop_entry(Path::new("/opt/roamkey/roamkey")),
            ),
        ] {
            // Nothing to remove yet.
            assert_eq!(reconcile_file(&path, None).unwrap(), Change::Unchanged);
            assert_eq!(
                reconcile_file(&path, Some(&first)).unwrap(),
                Change::Written
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), first);
            // Same program again: no rewrite.
            assert_eq!(
                reconcile_file(&path, Some(&first)).unwrap(),
                Change::Unchanged
            );
            // The program moved: corrected.
            assert_eq!(
                reconcile_file(&path, Some(&second)).unwrap(),
                Change::Written
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), second);
            // Turned off: removed.
            assert_eq!(reconcile_file(&path, None).unwrap(), Change::Removed);
            assert!(!path.exists());
        }
    }
}

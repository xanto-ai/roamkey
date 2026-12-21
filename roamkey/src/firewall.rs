//! `roamkey firewall` — open the roamkey UDP port in the host
//! firewall.
//!
//! roamkey's transport is DTLS over UDP on a single port. Many Linux
//! distros ship a default-deny firewall (Ubuntu's `ufw`, Fedora's
//! `firewalld`, or plain `nftables`), and Windows Firewall blocks
//! inbound UDP by default — so an *inbound* connection from a peer is
//! dropped even though outbound works. This subcommand detects the
//! active firewall and adds (or removes) the matching allow rule.
//!
//! Adding rules requires elevation, so this is meant to be run as
//! `sudo roamkey firewall` (Linux) / from an elevated shell
//! (Windows). For firewalls whose rule layout varies (nftables,
//! iptables) we *print* the exact command instead of guessing where to
//! splice it.
//!
//! On Windows the rule allows the RoamKey *program* (TCP and UDP, any
//! port), since file transfer uses TCP on the same port as DTLS and the
//! port can be changed at runtime. The GUI checks the rule before starting
//! the daemon and, once, asks for elevation to run this subcommand (see
//! [`windows`]). Command lines, the rule check and the elevation command
//! are pure functions so they are tested on every system.

use std::process::Command;

/// Name of RoamKey's Windows Firewall rules (one for TCP, one for UDP).
pub const WINDOWS_RULE_NAME: &str = "RoamKey";

/// A `netsh` `key=value` argument. Values with whitespace are wrapped in
/// double quotes, the form `netsh` expects; Windows paths cannot contain
/// `"` themselves. Passed verbatim to the process (see [`command_for`]).
pub fn netsh_arg(key: &str, value: &str) -> String {
    if value.contains(char::is_whitespace) {
        format!("{key}=\"{value}\"")
    } else {
        format!("{key}={value}")
    }
}

/// Name of the per-port UDP rule written by earlier releases.
fn legacy_windows_rule_name(port: u16) -> String {
    format!("RoamKey (UDP {port})")
}

fn netsh(args: &[String]) -> Vec<String> {
    let mut cmd = vec!["netsh".to_owned(), "advfirewall".into(), "firewall".into()];
    cmd.extend_from_slice(args);
    cmd
}

/// `netsh` commands for the Windows rules: `(cleanup, commands)`. Cleanup
/// deletions may fail harmlessly (no such rule); commands may not.
/// Adding first removes the rules of the same name and the legacy
/// per-port UDP rule, then allows `exe` for TCP and for UDP inbound.
pub fn windows_rule_commands(
    exe: &str,
    port: u16,
    remove: bool,
) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let delete = |name: &str| netsh(&["delete".into(), "rule".into(), netsh_arg("name", name)]);
    let legacy = delete(&legacy_windows_rule_name(port));
    if remove {
        return (vec![legacy], vec![delete(WINDOWS_RULE_NAME)]);
    }
    let add = |protocol: &str| {
        netsh(&[
            "add".into(),
            "rule".into(),
            netsh_arg("name", WINDOWS_RULE_NAME),
            "dir=in".into(),
            "action=allow".into(),
            netsh_arg("program", exe),
            format!("protocol={protocol}"),
            "enable=yes".into(),
        ])
    };
    (
        vec![delete(WINDOWS_RULE_NAME), legacy],
        vec![add("TCP"), add("UDP")],
    )
}

/// `netsh` arguments listing RoamKey's rules (needs no elevation).
pub fn windows_show_rule_command() -> Vec<String> {
    netsh(&[
        "show".into(),
        "rule".into(),
        netsh_arg("name", WINDOWS_RULE_NAME),
        "verbose".into(),
    ])
}

/// Whether `show rule … verbose` output (of a *successful* run) allows
/// `exe` for both TCP and UDP. `netsh` localizes its field names, so
/// nothing is matched by label: the output is split into rules at blank
/// lines, a rule counts when it mentions `exe` (case-insensitive), and its
/// protocol is the `TCP` / `UDP` token in it (protocol names are not
/// translated). Both protocols must be covered.
pub fn windows_rule_allows(output: &str, exe: &str) -> bool {
    let exe = exe.to_lowercase();
    let (mut tcp, mut udp) = (false, false);
    let normalized = output.replace("\r\n", "\n");
    for rule in normalized.split("\n\n") {
        if !rule.to_lowercase().contains(&exe) {
            continue;
        }
        for token in rule.split_whitespace() {
            tcp |= token == "TCP";
            udp |= token == "UDP";
        }
    }
    tcp && udp
}

/// Quote `text` as a PowerShell single-quoted string. PowerShell also
/// treats the typographic single quotes U+2018–U+201B as delimiters, so
/// every one of them is doubled too.
pub fn powershell_quote(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// PowerShell script that runs `exe firewall` elevated, waits, and exits
/// with the elevated process's exit code. Declining the UAC prompt makes
/// `Start-Process` throw, which the `trap` turns into exit code 1.
pub fn elevation_script(exe: &str) -> String {
    format!(
        "$ErrorActionPreference = 'Stop'; trap {{ exit 1 }}; \
         $p = Start-Process -FilePath {} -ArgumentList 'firewall' -Verb RunAs -PassThru -Wait; \
         exit $p.ExitCode",
        powershell_quote(exe)
    )
}

/// Base64 of UTF-16LE, the form `powershell -EncodedCommand` takes. The
/// script never passes through command-line parsing this way.
pub fn powershell_encode(script: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[((n >> (18 - 6 * i)) & 0x3f) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `powershell.exe` arguments for the one-time elevation prompt.
pub fn elevation_args(exe: &str) -> Vec<String> {
    vec![
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-WindowStyle".into(),
        "Hidden".into(),
        "-EncodedCommand".into(),
        powershell_encode(&elevation_script(exe)),
    ]
}

/// No console window flashes up for a console child of a windowed process.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Build the process for one planned command line. On Windows the
/// arguments go verbatim (they are already in `netsh`'s quoting, see
/// [`netsh_arg`]); elsewhere they are ordinary argv entries.
fn command_for(cmd: &[String]) -> Command {
    let mut command = Command::new(&cmd[0]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // The GUI and the elevated `roamkey firewall` have no console;
        // without this flag every console child opens its own window.
        command.creation_flags(CREATE_NO_WINDOW);
        for arg in &cmd[1..] {
            command.raw_arg(arg);
        }
    }
    #[cfg(not(windows))]
    command.args(&cmd[1..]);
    command
}

/// Windows: check the rule and ask once for elevation to add it.
#[cfg(windows)]
pub mod windows {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Stdio;

    /// Whether the rules allow `exe` for TCP and UDP. Needs no elevation.
    /// A failed `netsh` (e.g. no such rule) means "not allowed".
    pub fn is_allowed(exe: &Path) -> std::io::Result<bool> {
        let mut cmd = command_for(&windows_show_rule_command());
        // `command_for` already sets `CREATE_NO_WINDOW`.
        let out = cmd.stdin(Stdio::null()).output()?;
        Ok(out.status.success()
            && windows_rule_allows(
                &String::from_utf8_lossy(&out.stdout),
                &exe.to_string_lossy(),
            ))
    }

    /// Run `exe firewall` elevated (one UAC prompt) and wait. `Ok(false)`
    /// when the elevated `roamkey firewall` fails or the user declines the
    /// prompt (the script exits non-zero) — an expected outcome, not an
    /// error.
    pub fn request_elevation(exe: &Path) -> std::io::Result<bool> {
        let status = Command::new("powershell.exe")
            .args(elevation_args(&exe.to_string_lossy()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        Ok(status.success())
    }
}

/// One firewall backend's plan: the human label, whether we run the
/// commands ourselves or just print them for the user, and the command
/// lines (each a program + args).
struct Plan {
    backend: &'static str,
    /// What the rule allows, for messages.
    what: String,
    /// Run first; failures are ignored (e.g. deleting a missing rule).
    cleanup: Vec<Vec<String>>,
    /// Run the commands; if false, only print them (rule layout is
    /// site-specific and unsafe to auto-edit).
    apply: bool,
    commands: Vec<Vec<String>>,
    /// Extra guidance printed after the commands.
    note: Option<String>,
}

/// Entry point for the `firewall` subcommand. Returns a process exit
/// code.
pub fn run(port: u16, remove: bool, dry_run: bool) -> i32 {
    let plan = match plan_for_host(port, remove) {
        Some(p) => p,
        None => {
            eprintln!(
                "roamkey firewall: no supported firewall detected. Allow UDP port {port} \
                 inbound manually if your host blocks it."
            );
            return 0;
        }
    };

    let verb = if remove { "Removing" } else { "Adding" };
    println!("{verb} a rule for {} via {} ...", plan.what, plan.backend);

    if dry_run || !plan.apply {
        if !plan.apply && !dry_run {
            println!(
                "Your {} ruleset is site-specific, so run this yourself:",
                plan.backend
            );
        } else {
            println!("Would run:");
        }
        for cmd in plan.cleanup.iter().chain(&plan.commands) {
            println!("  {}", shell_join(cmd));
        }
        if let Some(note) = &plan.note {
            println!("{note}");
        }
        return 0;
    }

    for cmd in &plan.cleanup {
        println!("+ {}", shell_join(cmd));
        if let Ok(status) = command_for(cmd).status() {
            if !status.success() {
                println!("  (nothing to remove)");
            }
        }
    }
    for cmd in &plan.commands {
        println!("+ {}", shell_join(cmd));
        match command_for(cmd).status() {
            Ok(status) if status.success() => {}
            Ok(status) => {
                eprintln!(
                    "roamkey firewall: `{}` failed ({status}). \
                     You probably need to re-run with sudo / as administrator.",
                    shell_join(cmd)
                );
                return 1;
            }
            Err(e) => {
                eprintln!("roamkey firewall: could not run `{}`: {e}", cmd[0]);
                return 1;
            }
        }
    }
    if let Some(note) = &plan.note {
        println!("{note}");
    }
    println!("Done.");
    0
}

fn shell_join(cmd: &[String]) -> String {
    cmd.iter()
        .map(|a| {
            if a.contains(' ') && !a.contains('"') {
                format!("\"{a}\"")
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn s(v: &str) -> String {
    v.to_string()
}

#[cfg(target_os = "linux")]
fn plan_for_host(port: u16, remove: bool) -> Option<Plan> {
    let pu = format!("{port}/udp");
    // Prefer the higher-level managers (ufw, firewalld) — they own the
    // ruleset and have stable, idempotent CLIs — before touching
    // nft/iptables directly.
    if service_active("ufw") {
        let cmd = if remove {
            vec![s("ufw"), s("delete"), s("allow"), pu]
        } else {
            vec![s("ufw"), s("allow"), pu, s("comment"), s("roamkey")]
        };
        return Some(Plan {
            what: format!("UDP/{port}"),
            cleanup: vec![],
            backend: "ufw",
            apply: true,
            commands: vec![cmd],
            note: None,
        });
    }
    if service_active("firewalld") {
        let flag = if remove {
            "--remove-port"
        } else {
            "--add-port"
        };
        return Some(Plan {
            what: format!("UDP/{port}"),
            cleanup: vec![],
            backend: "firewalld",
            apply: true,
            commands: vec![
                vec![
                    s("firewall-cmd"),
                    s("--permanent"),
                    format!("{flag}={port}/udp"),
                ],
                vec![s("firewall-cmd"), s("--reload")],
            ],
            note: None,
        });
    }
    if service_active("nftables") || command_exists("nft") {
        // Chain/table names are site-specific; print rather than guess.
        let verb = if remove { "delete" } else { "add" };
        return Some(Plan {
            what: format!("UDP/{port}"),
            cleanup: vec![],
            backend: "nftables",
            apply: false,
            commands: vec![vec![
                s("nft"),
                s(verb),
                s("rule"),
                s("inet"),
                s("filter"),
                s("input"),
                s("udp"),
                s("dport"),
                port.to_string(),
                s("accept"),
            ]],
            note: Some(s(
                "  (substitute your actual table/chain — list them with `nft list ruleset`)",
            )),
        });
    }
    if command_exists("iptables") {
        let verb = if remove { "-D" } else { "-A" };
        return Some(Plan {
            what: format!("UDP/{port}"),
            cleanup: vec![],
            backend: "iptables",
            apply: false,
            commands: vec![
                vec![
                    s("iptables"),
                    s(verb),
                    s("INPUT"),
                    s("-p"),
                    s("udp"),
                    s("--dport"),
                    port.to_string(),
                    s("-j"),
                    s("ACCEPT"),
                ],
                vec![
                    s("ip6tables"),
                    s(verb),
                    s("INPUT"),
                    s("-p"),
                    s("udp"),
                    s("--dport"),
                    port.to_string(),
                    s("-j"),
                    s("ACCEPT"),
                ],
            ],
            note: Some(s(
                "  (and persist them with your distro's iptables-save mechanism)",
            )),
        });
    }
    None
}

#[cfg(target_os = "windows")]
fn plan_for_host(port: u16, remove: bool) -> Option<Plan> {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe.to_string_lossy().into_owned(),
        Err(e) => {
            eprintln!("roamkey firewall: cannot determine the program path: {e}");
            return None;
        }
    };
    let (cleanup, commands) = windows_rule_commands(&exe, port, remove);
    Some(Plan {
        backend: "Windows Firewall",
        what: format!("{exe} (TCP and UDP)"),
        apply: true,
        cleanup,
        commands,
        note: Some(s("  (run from an Administrator command prompt)")),
    })
}

#[cfg(target_os = "macos")]
fn plan_for_host(port: u16, _remove: bool) -> Option<Plan> {
    Some(Plan {
        backend: "macOS",
        what: format!("UDP/{port}"),
        cleanup: vec![],
        apply: false,
        commands: vec![],
        note: Some(format!(
            "  macOS's application firewall is per-app and off by default; a signed\n  \
             RoamKey.app needs no port rule. If you've enabled it, allow the app under\n  \
             System Settings > Network > Firewall. (UDP port {port}.)"
        )),
    })
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn plan_for_host(_port: u16, _remove: bool) -> Option<Plan> {
    None
}

#[cfg(target_os = "linux")]
fn service_active(name: &str) -> bool {
    // `systemctl is-active` needs no root and prints "active" on stdout.
    Command::new("systemctl")
        .args(["is-active", "--quiet", name])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn command_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or_else(|_| {
            // Some tools (iptables) print version to stderr / exit 0 only
            // as root; fall back to a PATH probe.
            which(name)
        })
}

#[cfg(target_os = "linux")]
fn which(name: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {name}")])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ODD_EXE: &str = r"C:\Program Files\R&D 'x' ‘y’ 漫键\roamkey.exe";

    #[test]
    fn rules_allow_the_program_for_tcp_and_udp_after_cleanup() {
        let (cleanup, commands) = windows_rule_commands(ODD_EXE, 4252, false);
        assert_eq!(
            cleanup,
            vec![
                vec![
                    "netsh",
                    "advfirewall",
                    "firewall",
                    "delete",
                    "rule",
                    "name=RoamKey"
                ],
                vec![
                    "netsh",
                    "advfirewall",
                    "firewall",
                    "delete",
                    "rule",
                    "name=\"RoamKey (UDP 4252)\"",
                ],
            ]
        );
        let program = format!("program=\"{ODD_EXE}\"");
        for (cmd, protocol) in commands.iter().zip(["protocol=TCP", "protocol=UDP"]) {
            assert_eq!(
                cmd,
                &vec![
                    "netsh",
                    "advfirewall",
                    "firewall",
                    "add",
                    "rule",
                    "name=RoamKey",
                    "dir=in",
                    "action=allow",
                    program.as_str(),
                    protocol,
                    "enable=yes",
                ]
            );
        }
        // No port: the rule follows the program, whatever port it uses.
        assert!(!commands.concat().iter().any(|a| a.starts_with("localport")));
    }

    #[test]
    fn remove_deletes_new_and_legacy_rules() {
        let (cleanup, commands) = windows_rule_commands(ODD_EXE, 4300, true);
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0][3..], ["delete", "rule", "name=RoamKey"]);
        assert_eq!(cleanup[0][5], "name=\"RoamKey (UDP 4300)\"");
    }

    #[test]
    fn netsh_arguments_quote_values_with_spaces() {
        assert_eq!(netsh_arg("name", "RoamKey"), "name=RoamKey");
        assert_eq!(
            netsh_arg("program", r"C:\Program Files\x.exe"),
            r#"program="C:\Program Files\x.exe""#
        );
        assert_eq!(
            windows_show_rule_command(),
            vec![
                "netsh",
                "advfirewall",
                "firewall",
                "show",
                "rule",
                "name=RoamKey",
                "verbose"
            ]
        );
    }

    const EXE: &str = r"C:\Program Files\RoamKey\roamkey.exe";

    fn english(program: &str, protocols: &[&str]) -> String {
        let mut out = String::from("\r\n");
        for protocol in protocols {
            out.push_str(&format!(
                "Rule Name:                            RoamKey\r\n\
                 ----------------------------------------------------------------------\r\n\
                 Enabled:                              Yes\r\n\
                 Direction:                            In\r\n\
                 Profiles:                             Domain,Private,Public\r\n\
                 LocalIP:                              Any\r\n\
                 Protocol:                             {protocol}\r\n\
                 LocalPort:                            Any\r\n\
                 Program:                              {program}\r\n\
                 Action:                               Allow\r\n\r\n"
            ));
        }
        out.push_str("Ok.\r\n\r\n");
        out
    }

    fn chinese(program: &str, protocols: &[&str]) -> String {
        let mut out = String::from("\r\n");
        for protocol in protocols {
            out.push_str(&format!(
                "规则名称:                             RoamKey\r\n\
                 ----------------------------------------------------------------------\r\n\
                 已启用:                               是\r\n\
                 方向:                                 入\r\n\
                 配置文件:                             域,专用,公用\r\n\
                 协议:                                 {protocol}\r\n\
                 本地端口:                             任何\r\n\
                 程序:                                 {program}\r\n\
                 操作:                                 允许\r\n\r\n"
            ));
        }
        out.push_str("确定。\r\n\r\n");
        out
    }

    #[test]
    fn rule_check_accepts_both_protocols_for_this_program_in_any_language() {
        for render in [english, chinese] {
            assert!(windows_rule_allows(&render(EXE, &["TCP", "UDP"]), EXE));
            // Case-insensitive path comparison (Windows paths are).
            assert!(windows_rule_allows(
                &render(&EXE.to_uppercase(), &["UDP", "TCP"]),
                EXE
            ));
        }
    }

    #[test]
    fn rule_check_rejects_missing_protocol_or_other_program() {
        for render in [english, chinese] {
            // The legacy UDP-only rule, or a TCP-only one.
            assert!(!windows_rule_allows(&render(EXE, &["UDP"]), EXE));
            assert!(!windows_rule_allows(&render(EXE, &["TCP"]), EXE));
            // Rules for a moved/other copy of the program.
            assert!(!windows_rule_allows(
                &render(r"D:\old\roamkey.exe", &["TCP", "UDP"]),
                EXE
            ));
            // TCP for this program, UDP only for another one.
            let mixed = format!(
                "{}{}",
                render(EXE, &["TCP"]),
                render(r"D:\old\roamkey.exe", &["UDP"])
            );
            assert!(!windows_rule_allows(&mixed, EXE));
        }
        // No rule at all (netsh prints a message and fails).
        assert!(!windows_rule_allows(
            "No rules match the specified criteria.\r\n",
            EXE
        ));
    }

    #[test]
    fn powershell_quoting_doubles_every_single_quote_form() {
        assert_eq!(powershell_quote("plain"), "'plain'");
        assert_eq!(powershell_quote("it's"), "'it''s'");
        assert_eq!(powershell_quote("a‘b’c‚d‛e"), "'a‘‘b’’c‚‚d‛‛e'");
        // `$(...)` and `;` stay literal inside single quotes.
        assert_eq!(powershell_quote("$(x); y"), "'$(x); y'");
        let script = elevation_script(ODD_EXE);
        assert!(
            script.contains(
                "Start-Process -FilePath 'C:\\Program Files\\R&D ''x'' ‘‘y’’ 漫键\\roamkey.exe' \
                 -ArgumentList 'firewall' -Verb RunAs -PassThru -Wait"
            ),
            "{script}"
        );
    }

    #[test]
    fn elevation_script_returns_the_exit_code_and_fails_when_declined() {
        let script = elevation_script(EXE);
        assert!(script.contains("-PassThru"), "{script}");
        assert!(script.contains("-Wait"), "{script}");
        assert!(script.ends_with("exit $p.ExitCode"), "{script}");
        // A declined UAC prompt makes Start-Process throw: stop on errors
        // and leave with a non-zero code.
        assert!(
            script.contains("$ErrorActionPreference = 'Stop'"),
            "{script}"
        );
        assert!(script.contains("trap { exit 1 }"), "{script}");
    }

    #[test]
    fn powershell_encoded_command_is_base64_of_utf16le() {
        assert_eq!(powershell_encode(""), "");
        // "a" = 61 00, "ab" = 61 00 62 00, "abc" = 61 00 62 00 63 00
        assert_eq!(powershell_encode("a"), "YQA=");
        assert_eq!(powershell_encode("ab"), "YQBiAA==");
        assert_eq!(powershell_encode("abc"), "YQBiAGMA");
        // Non-ASCII goes through UTF-16: "漫" = U+6F2B → 2B 6F.
        assert_eq!(powershell_encode("漫"), "K28=");
        let args = elevation_args(ODD_EXE);
        assert_eq!(
            args[..5],
            [
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand"
            ]
        );
        assert_eq!(args[5], powershell_encode(&elevation_script(ODD_EXE)));
    }
}

//! "Report a problem": the report goes by email, sent by the person from
//! Gmail or their own mail program. The technical details never have names or paths
//! of files, the account, the backup's name, or anything of the password
//! and keys. The log has some of those, so only the kind and the time of
//! each error are taken from it, and only for the kinds listed here.

use std::io::{Read, Seek, SeekFrom};

use xkyhold_core::{Error, Result};

use crate::update::{Install, installed};
use crate::{Settings, Target, host, xdg};

pub const SUPPORT: &str = "support@xkyhold.xkyriver.com";

/// How much of the end of the log is looked at.
const LOG_TAIL: u64 = 256 * 1024;
const MAX_PROBLEMS: usize = 10;

/// The kinds of error a log line may start with (`UiError` in the window,
/// `Error::kind` in the engine).
const KINDS: &[&str] = &[
    "busy",
    "corrupt",
    "disk-full",
    "exists",
    "format",
    "io",
    "keyring",
    "locked",
    "missing-blob",
    "needs-key",
    "network",
    "no-chosen",
    "no-client",
    "no-permission",
    "not-empty",
    "not-found",
    "other",
    "other-account",
    "outside-home",
    "power-off",
    "read",
    "read-only",
    "refused",
    "root",
    "running-here",
    "session",
    "settings",
    "systemd",
    "update-check",
    "update-download",
    "update-install",
    "update-none",
    "update-signature",
    "usage",
    "wrong-key",
];

/// Other lines worth knowing about, and what the report says for each.
const LINES: &[(&str, &str)] = &[
    ("automatic backup failed: ", "automatic backup failed"),
    ("check after the backup did not finish", "check after a backup did not finish"),
    ("check after the backup: all well", ""),
    ("check after the backup: ", "check after a backup found damage"),
    ("chosen but ", "chosen folders not saved"),
    ("config.toml: ", "settings file not read"),
    ("could not keep the key in the keyring", "key not kept in the keyring"),
    ("could not repair before the backup", "repair before a backup failed"),
    ("far fewer files than", "far fewer files than the backup before"),
    ("Google session kept in memory only", "sign-in not kept in the keyring"),
    ("notification not shown", "notification not shown"),
    ("not restored: ", "file not restored"),
    ("removing old backups failed", "removing old backups failed"),
    ("the timer could not be updated", "timer not updated"),
    ("update check: ", "update-check"),
    ("xdg-open failed", "browser not opened"),
];

/// What a log line is about, in words of this file only.
fn problem(line: &str) -> Option<String> {
    for (start, what) in LINES {
        if let Some(rest) = line.strip_prefix(start) {
            // "automatic backup failed: network (…)": its kind too.
            let kind = rest.split(' ').next().unwrap_or("");
            return match (*start, *what) {
                (_, "") => None,
                ("automatic backup failed: ", what) if KINDS.contains(&kind) => Some(format!("{what}: {kind}")),
                (_, what) => Some(what.into()),
            };
        }
    }
    let kind = line.split_once(": ")?.0;
    KINDS.contains(&kind).then(|| kind.into())
}

/// The last problems of a log, repeats joined, as lines of the report.
fn problems(log: &str) -> Vec<String> {
    let mut found: Vec<(&str, String, u32)> = Vec::new();
    for line in log.lines() {
        // "[2026-12-26T16:06:54.436Z] text": anything else, such as the
        // rest of an error of several lines, is left out.
        let Some((time, text)) = line.strip_prefix('[').and_then(|l| l.split_once("] ")) else { continue };
        if time.len() != 24 || !time.bytes().all(|b| b.is_ascii_digit() || b"-:.TZ".contains(&b)) {
            continue;
        }
        let Some(what) = problem(text) else { continue };
        match found.last_mut() {
            Some(last) if last.1 == what => (last.0, last.2) = (time, last.2 + 1),
            _ => found.push((time, what, 1)),
        }
    }
    let skip = found.len().saturating_sub(MAX_PROBLEMS);
    found[skip..]
        .iter()
        .map(|(time, what, times)| {
            let again = if *times > 1 { format!(" ({times} times)") } else { String::new() };
            format!("- {}Z {what}{again}", &time[..16])
        })
        .collect()
}

fn log_tail() -> String {
    let read = || -> Option<String> {
        let mut file = std::fs::File::open(xdg("XDG_STATE_HOME", ".local/state").ok()?.join("xkyhold-lx.log")).ok()?;
        let len = file.metadata().ok()?.len();
        file.seek(SeekFrom::Start(len.saturating_sub(LOG_TAIL))).ok()?;
        let mut bytes = Vec::new();
        file.take(LOG_TAIL).read_to_end(&mut bytes).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    };
    read().unwrap_or_default()
}

/// The name of the system, from `os-release`.
fn system() -> String {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let value = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key))
            .map(|v| v.trim_matches(['"', '\'']).to_owned())
            .filter(|v| !v.is_empty())
    };
    value("PRETTY_NAME=").or_else(|| value("ID=")).unwrap_or_else(|| "Linux".into())
}

/// The technical details, in English whatever the language, exactly as
/// they are sent.
pub fn details(version: &str, language: &str) -> String {
    let settings = Settings::load().ok();
    let package = match installed() {
        Install::AppImage { .. } => "AppImage",
        Install::AppMan { .. } => "AppImage (AppMan)",
        Install::Deb => ".deb",
        Install::Rpm => ".rpm",
        Install::Other => "other",
    };
    let session = |var: &str| std::env::var(var).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "?".into());
    let backup = match settings.as_ref().map(|s| &s.backup) {
        None => "settings file not read",
        Some(None) => "not set up",
        Some(Some(Target::Drive { .. })) => "Google Drive",
        Some(Some(Target::Local { .. })) => "local folder",
    };
    let mut lines = vec![
        format!("XkyHold-lx {version} ({package})"),
        format!("System: {}", system()),
        format!("Desktop: {}, {}", session("XDG_CURRENT_DESKTOP"), session("XDG_SESSION_TYPE")),
        format!("Language: {language}"),
        format!("Backup: {backup}"),
    ];
    if let Some(s) = &settings {
        let automatic = ["off", "hourly", "daily", "weekly"].into_iter().find(|a| *a == s.automatic);
        lines.push(format!("Automatic backup: {}", automatic.unwrap_or("other")));
    }
    let problems = problems(&log_tail());
    lines.push(if problems.is_empty() { "Recent errors: none".into() } else { "Recent errors:".into() });
    lines.extend(problems);
    lines.join("\n")
}

fn encode(text: &str) -> String {
    text.bytes().fold(String::new(), |mut out, b| {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        out
    })
}

/// The address that opens the mail program with the report written.
fn mailto(subject: &str, body: &str) -> String {
    // Mail programs expect CRLF between lines (RFC 6068).
    let body = body.replace("\r\n", "\n").replace('\n', "\r\n");
    format!("mailto:{SUPPORT}?subject={}&body={}", encode(subject), encode(&body))
}

/// The Google account this computer is signed in to, if the backup uses one.
fn google_account(settings: &Settings) -> Option<&str> {
    match settings.backup {
        Some(Target::Local { .. }) => None,
        _ => settings.account.as_deref(),
    }
}

/// The address of a new Gmail message with the report written, in `account`;
/// with none, Google asks which one to use. Gmail alone would take the one
/// signed in first. The window measures it too (`ui/src/lib/report.ts`).
fn gmail(account: Option<&str>, subject: &str, body: &str) -> String {
    let (to, subject, body) = (encode(SUPPORT), encode(subject), encode(body));
    let message = format!("view=cm&fs=1&to={to}&su={subject}&body={body}");
    match account {
        Some(account) => format!("https://mail.google.com/mail/?authuser={}&{message}", encode(account)),
        None => format!(
            "https://accounts.google.com/AccountChooser?service=mail&continue={}",
            encode(&format!("https://mail.google.com/mail/?{message}"))
        ),
    }
}

/// Opens the report as a new message, in Gmail in the browser or in the
/// person's mail program. They send it. Only Gmail is told the account: it
/// is not in the report.
pub fn open_email(in_gmail: bool, subject: &str, body: &str) -> Result<()> {
    let url = if in_gmail {
        gmail(Settings::load().ok().as_ref().and_then(google_account), subject, body)
    } else {
        mailto(subject, body)
    };
    host::command("xdg-open").arg(url).spawn().map(|_| ()).map_err(Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_personal_leaves_the_log() {
        let log = "\
[2026-12-26T10:00:00.000Z] read: /home/ana/Taxes/secret.pdf: permission denied
[2026-12-26T10:01:00.000Z] chosen but gone: Secret plans | Photos
[2026-12-26T10:02:00.000Z] 4 could not be read: Documents/secret.txt
[2026-12-26T10:03:00.000Z] not restored: secret.txt: exists
[2026-12-26T10:04:00.000Z] secret-name: something
and a second line: /home/ana/secret
[secret folder] read: x
[2026-12-26T10:05:00.000Z] automatic backup failed: network (secret.example.com)
[2026-12-26T10:06:00.000Z] automatic backup failed: secret (x)
[2026-12-26T10:07:00.000Z] other-account: ana@example.com";
        let found = problems(log);
        assert_eq!(
            found,
            [
                "- 2026-12-26T10:00Z read",
                "- 2026-12-26T10:01Z chosen folders not saved",
                "- 2026-12-26T10:03Z file not restored",
                "- 2026-12-26T10:05Z automatic backup failed: network",
                "- 2026-12-26T10:06Z automatic backup failed",
                "- 2026-12-26T10:07Z other-account",
            ]
        );
    }

    #[test]
    fn repeats_are_joined_and_only_the_last_ten_stay() {
        let line = |minute: usize, text: &str| format!("[2026-12-26T10:{minute:02}:00.000Z] {text}\n");
        let busy: String = (0..5).map(|m| line(m, "busy: a job is running")).collect();
        assert_eq!(problems(&busy), ["- 2026-12-26T10:04Z busy (5 times)"]);
        let many: String = (0..30).map(|m| line(m, if m % 2 == 0 { "network: x" } else { "io: y" })).collect();
        let found = problems(&many);
        assert_eq!(found.len(), 10);
        assert_eq!(found[9], "- 2026-12-26T10:29Z io");
        assert!(problems(&line(1, "check after the backup: all well")).is_empty());
        assert!(problems(&line(1, "aborted: cancelled")).is_empty());
    }

    #[test]
    fn the_email_is_one_encoded_address() {
        let url = mailto("XkyHold-lx 1: a", "Não & sim\n?cc=x@y.z");
        assert_eq!(
            url,
            "mailto:support@xkyhold.xkyriver.com?subject=XkyHold-lx%201%3A%20a&body=N%C3%A3o%20%26%20sim%0D%0A%3Fcc%3Dx%40y.z"
        );
        assert_eq!(
            gmail(Some("ana+x@example.com"), "a & b", "é\n&to=x"),
            "https://mail.google.com/mail/?authuser=ana%2Bx%40example.com&view=cm&fs=1&to=support%40xkyhold.xkyriver.com&su=a%20%26%20b&body=%C3%A9%0A%26to%3Dx"
        );
        assert_eq!(
            gmail(None, "a & b", "é\n&to=x"),
            "https://accounts.google.com/AccountChooser?service=mail&continue=https%3A%2F%2Fmail.google.com%2Fmail%2F%3Fview%3Dcm%26fs%3D1%26to%3Dsupport%2540xkyhold.xkyriver.com%26su%3Da%2520%2526%2520b%26body%3D%25C3%25A9%250A%2526to%253Dx"
        );
    }

    #[test]
    fn gmail_opens_in_the_account_of_the_backup() {
        let mut s = Settings::default();
        assert_eq!(google_account(&s), None);
        s.signed_in("ana@example.com");
        assert_eq!(google_account(&s), Some("ana@example.com"));
        s.backup = Some(Target::Local { path: "/media/disk".into() });
        assert_eq!(google_account(&s), None);
        s.backup = None;
        s.sign_out();
        assert_eq!(google_account(&s), None);
    }
}

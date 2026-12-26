//! `$XDG_CONFIG_HOME/xkyhold-lx/config.toml`: everything about this
//! computer's backup except secrets (PLAN.md 4.5).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xkyhold_core::{Error, Result};

use crate::xdg;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Target {
    /// The folder `XkyHold/<name>` in the connected Google Drive.
    Drive { name: String },
    /// A folder on this computer, an external disk or a mounted share.
    Local { path: PathBuf },
}

/// What goes into the backup. Paths are relative to the home folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct What {
    /// Only these items; empty means the whole home folder.
    pub only: Vec<String>,
    pub leave_out: Vec<String>,
    /// Ids of suggested exclusions switched on.
    pub presets: Vec<String>,
    pub patterns: Vec<String>,
    /// Disks mounted inside home that are backed up anyway.
    pub cross_mounts: Vec<String>,
}

/// The last backup made from this computer, shown before the backup opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastBackup {
    pub time: String,
    pub files: u64,
    pub bytes: u64,
    #[serde(default)]
    pub skipped: u64,
    /// Which ones, relative to home: the first hundred. Empty when the
    /// backup was made elsewhere or by an older version.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_paths: Vec<String>,
    /// Chosen items that were not there, relative to home.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// Folders with far fewer files than in the backup before, until the
    /// person says it is all right.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub losses: Option<Losses>,
}

/// What went missing since an earlier backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Losses {
    /// The time of the backup that still has the files.
    pub before: String,
    pub places: Vec<LostPlace>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LostPlace {
    /// Relative to home.
    pub path: String,
    pub files: u64,
}

/// The last check of this backup, by hand or after a backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastCheck {
    pub time: String,
    pub ok: bool,
    /// Every piece of data was downloaded, not only listed.
    #[serde(default)]
    pub full: bool,
    /// The newest backup is whole, even if an older one is not.
    #[serde(default)]
    pub newest_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The Google account connected on this computer.
    pub account: Option<String>,
    /// The account signed out of here, where the backup still is: the next
    /// sign-in asks Google for this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_out: Option<String>,
    pub backup: Option<Target>,
    /// The repository's id, to find its key in the keyring.
    pub repo_id: Option<String>,
    pub what: What,
    /// Days between reminders; 0 turns them off.
    pub remind_days: u32,
    /// Months of backups to keep; 0 keeps everything.
    pub keep_months: u32,
    /// "en" or "pt-PT"; unset follows the system.
    pub language: Option<String>,
    /// "system", "light" or "dark".
    pub theme: String,
    pub last_backup: Option<LastBackup>,
    /// Automatic backups: "off", "hourly", "daily" or "weekly".
    pub automatic: String,
    /// Also notify when an automatic backup goes well (problems always do).
    pub notify_success: bool,
    /// When the last reminder or problem was shown, to show each at most
    /// once a day.
    pub last_reminded: Option<String>,
    pub last_problem: Option<String>,
    pub last_check: Option<LastCheck>,
    /// When the person last typed this backup's password and it was right.
    /// The keyring opens the backup without it, so it is easy to forget.
    pub password_confirmed: Option<String>,
    /// "Not now" on being asked for it.
    pub password_later: Option<String>,
    /// Look for a new version when the window opens, at most once a day
    /// (docs/UPDATES.md 4.2, decision U1: on by default).
    pub check_updates: bool,
    /// When the last look for a new version succeeded.
    pub update_checked: Option<String>,
    /// What that look found, if it was newer than this version.
    pub update_latest: Option<crate::update::Available>,
    /// A version set aside with "Not now": not shown again.
    pub update_skipped: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            account: None,
            signed_out: None,
            backup: None,
            repo_id: None,
            what: What::default(),
            remind_days: 1,
            keep_months: 0,
            language: None,
            theme: "system".into(),
            last_backup: None,
            automatic: "off".into(),
            notify_success: false,
            last_reminded: None,
            last_problem: None,
            last_check: None,
            password_confirmed: None,
            password_later: None,
            check_updates: true,
            update_checked: None,
            update_latest: None,
            update_skipped: None,
        }
    }
}

pub fn path() -> Result<PathBuf> {
    Ok(xdg("XDG_CONFIG_HOME", ".config")?.join("config.toml"))
}

/// Serializes changes within this process: the window saves settings from
/// several threads (a choice in Settings while a backup records its end).
static UPDATING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The settings file is there, but it is not one.
pub const BROKEN_SETTINGS: &str = "the settings file (xkyhold-lx/config.toml in the config folder) is damaged: move it away and connect to the backup again";

impl Settings {
    /// The account a sign-in has to give back: the one with this computer's
    /// backup. With any other the backup would seem to be gone.
    pub fn backup_account(&self) -> Option<&str> {
        match self.backup {
            Some(Target::Drive { .. }) => self.account.as_deref().or(self.signed_out.as_deref()),
            _ => None,
        }
    }

    /// Signed in: this account is the one in use.
    pub fn signed_in(&mut self, account: &str) {
        self.account = Some(account.to_owned());
        self.signed_out = None;
    }

    /// Signed out. Returns the account that was in use.
    pub fn sign_out(&mut self) -> Option<String> {
        let account = self.account.take()?;
        self.signed_out = Some(account.clone());
        Some(account)
    }

    /// Loads, changes and saves the settings as one step.
    pub fn update(change: impl FnOnce(&mut Settings) -> Result<()>) -> Result<Settings> {
        let _guard = UPDATING.lock().unwrap_or_else(|e| e.into_inner());
        let mut settings = Self::load()?;
        change(&mut settings)?;
        settings.save()?;
        Ok(settings)
    }

    pub fn load() -> Result<Self> {
        match std::fs::read_to_string(path()?) {
            Ok(text) => toml::from_str(&text).map_err(|e| {
                crate::log(&format!("config.toml: {e}"));
                Error::Usage(BROKEN_SETTINGS.into())
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Writes atomically: a half-written settings file would lose the backup.
    pub fn save(&self) -> Result<()> {
        let path = path()?;
        let dir = path.parent().expect("has a parent");
        std::fs::create_dir_all(dir)?;
        let tmp = dir.join(".config.toml.tmp");
        let text = toml::to_string(self).map_err(|e| Error::Format(e.to_string()))?;
        // On the disk before it takes the place of the old one: a power cut
        // must not leave an empty file, which reads as "nothing set up".
        let mut file = std::fs::File::create(&tmp)?;
        std::io::Write::write_all(&mut file, text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_cli_settings_of_phase_3() {
        let s: Settings = toml::from_str("account = \"someone@example.com\"\n").unwrap();
        assert_eq!(s.account.as_deref(), Some("someone@example.com"));
        assert_eq!(s.remind_days, 1);
        assert_eq!(s.theme, "system");
        assert!(s.backup.is_none());
    }

    #[test]
    fn signing_out_remembers_where_the_backup_is() {
        let mut s = Settings { backup: Some(Target::Drive { name: "laptop".into() }), ..Default::default() };
        assert_eq!(s.backup_account(), None);
        s.signed_in("a@example.com");
        assert_eq!(s.backup_account(), Some("a@example.com"));
        assert_eq!(s.sign_out().as_deref(), Some("a@example.com"));
        assert_eq!((s.account.as_deref(), s.backup_account()), (None, Some("a@example.com")));
        assert_eq!(s.sign_out(), None);
        assert_eq!(s.backup_account(), Some("a@example.com"));
        s.signed_in("b@example.com");
        assert_eq!((s.signed_out.as_deref(), s.backup_account()), (None, Some("b@example.com")));
        // A backup in a folder is in no account.
        s.backup = Some(Target::Local { path: "/media/disk".into() });
        assert_eq!(s.backup_account(), None);
    }

    #[test]
    fn round_trips() {
        let s = Settings {
            backup: Some(Target::Local { path: "/media/disk/XkyHold".into() }),
            repo_id: Some("abc".into()),
            what: What { leave_out: vec!["Videos".into()], presets: vec!["node-modules".into()], ..Default::default() },
            keep_months: 6,
            last_backup: Some(LastBackup {
                time: "2026-11-14T10:00:00.000Z".into(),
                files: 3,
                bytes: 9,
                skipped: 1,
                skipped_paths: vec!["a/b".into()],
                missing: vec!["Photos".into()],
                losses: Some(Losses {
                    before: "t".into(),
                    places: vec![LostPlace { path: "Documents".into(), files: 150 }],
                }),
            }),
            ..Default::default()
        };
        let text = toml::to_string(&s).unwrap();
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), s);
        let drive = Settings { backup: Some(Target::Drive { name: "laptop".into() }), ..Default::default() };
        assert_eq!(toml::from_str::<Settings>(&toml::to_string(&drive).unwrap()).unwrap(), drive);
    }
}

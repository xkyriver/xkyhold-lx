//! What the window and the CLI share: where things live on this computer,
//! the settings file, opening a backup (Google Drive or a local folder)
//! with the keyring or a password, and running a backup end to end.

pub mod host;
pub mod power;
pub mod report;
pub mod scan;
pub mod schedule;
pub mod settings;
pub mod update;

use std::io::Write as _;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use xkyhold_core::backup::{BackupOptions, IssueKind, Progress, backup};
use xkyhold_core::check::{CheckReport, check, repair};
use xkyhold_core::crypto::{Credential, DEFAULT_ARGON2, unlock};
use xkyhold_core::destination::{Destination, Dir};
use xkyhold_core::lock::{Lock, LockKind};
use xkyhold_core::losses::losses;
use xkyhold_core::prune::{forget_older, prune, reachable};
use xkyhold_core::repo::{Options, Repository};
use xkyhold_core::restore::find;
use xkyhold_core::rules::{Exclusions, Matcher, PRESETS, Verdict};
use xkyhold_core::snapshot::Snapshot;
use xkyhold_core::time::{now_iso, now_ms, parse_iso};
use xkyhold_core::tree::{Entry, EntryKind};
use xkyhold_core::{Error, Result};
use xkyhold_dest_drive::{Client, Drive, DriveFolder, Http, RefreshingTokens, Ureq};
use xkyhold_dest_local::LocalFolder;
use xkyhold_secrets::{MemorySecrets, SecretService, SecretStore, google_refresh, repo_key};
use zeroize::Zeroizing;

pub use xkyhold_dest_drive::Account as GoogleAccount;

pub use settings::{LastBackup, LastCheck, Losses, LostPlace, Settings, Target, What};

pub type Repo = Repository<Arc<dyn Destination>>;

/// Average month, for "keep backups for N months".
pub const MONTH_MS: i64 = 2_629_746_000;

pub fn home() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or(Error::OutsideHome("$HOME is not set".into()))?;
    if !home.is_absolute() || home == Path::new("/") {
        return Err(Error::OutsideHome(home.display().to_string()));
    }
    Ok(home)
}

/// The computer's name, recorded in each backup.
pub fn device() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname").map(|h| h.trim().to_owned()).unwrap_or_else(|_| "linux".into())
}

/// `$XDG_<…>_HOME/xkyhold-lx`, or the usual fallback inside the home folder.
pub fn xdg(var: &str, fallback: &str) -> Result<PathBuf> {
    match std::env::var_os(var) {
        Some(dir) if Path::new(&dir).is_absolute() => Ok(PathBuf::from(dir).join("xkyhold-lx")),
        _ => Ok(home()?.join(fallback).join("xkyhold-lx")),
    }
}

/// Appends a line to `$XDG_STATE_HOME/xkyhold-lx/xkyhold-lx.log` (and stderr).
/// Raw errors go here; people see actionable sentences.
pub fn log(line: &str) {
    let stamped = format!("[{}] {line}", now_iso());
    eprintln!("{stamped}");
    if let Ok(dir) = xdg("XDG_STATE_HOME", ".local/state") {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("xkyhold-lx.log")) {
            let _ = writeln!(f, "{stamped}");
        }
    }
}

pub fn cache_options() -> Options {
    Options { cache: xdg("XDG_CACHE_HOME", ".cache").ok(), ..Options::default() }
}

pub fn secrets() -> Result<SecretService> {
    SecretService::connect().map_err(|e| Error::Usage(e.to_string()))
}

pub fn client() -> Result<Client> {
    Client::from_env().ok_or_else(|| {
        Error::Usage("this build has no Google client; set XKYHOLD_LX_CLIENT_ID and XKYHOLD_LX_CLIENT_SECRET".into())
    })
}

/// A Drive client for the account connected on this computer.
pub fn drive_client(settings: &Settings, limit_kb: Option<u64>) -> Result<Drive> {
    let account = settings.account.as_deref().ok_or_else(|| Error::Session("not connected to Google Drive".into()))?;
    let key = google_refresh(account);
    // A sign-in of this run is newer than what the keyring holds.
    let refresh = match (session_secrets().get(&key).ok().flatten(), secrets()) {
        (Some(refresh), _) => Some(refresh),
        (None, Ok(store)) => store.get(&key).map_err(|e| Error::Usage(e.to_string()))?,
        (None, Err(_)) => None,
    };
    let refresh = refresh.ok_or_else(|| Error::Session("not connected to Google Drive".into()))?;
    let refresh = String::from_utf8(refresh).map_err(|_| Error::Session("sign in to Google again".into()))?;
    let http: Arc<dyn Http> = Arc::new(Ureq::default());
    let mut drive = Drive::new(http.clone(), Arc::new(RefreshingTokens::new(http, client()?, refresh)));
    if let Some(kb) = limit_kb {
        drive.limit_uploads(kb * 1000);
    }
    Ok(drive)
}

/// Signs in to Google in the browser, keeps the refresh token in the
/// keyring (in memory for this run when there is none) and returns the account's email address. `show` gets the
/// sign-in address (to open it, or to print it).
pub fn google_sign_in(show: &mut dyn FnMut(&str)) -> Result<String> {
    let account = google_sign_in_as(GoogleAccount::Any, show, &AtomicBool::new(false))?;
    keep_sign_in(&account);
    Ok(account)
}

/// Signs in for `who` and returns the account. It stops waiting for the
/// browser once `cancel` is set. The sign-in lasts while this program runs,
/// until [`keep_sign_in`] or [`drop_sign_in`].
pub fn google_sign_in_as(who: GoogleAccount, show: &mut dyn FnMut(&str), cancel: &AtomicBool) -> Result<String> {
    let client = client()?;
    let http = Ureq::default();
    let signed = xkyhold_dest_drive::sign_in_as(&http, &client, who, show, cancel)?;
    let http: Arc<dyn Http> = Arc::new(http);
    let tokens = Arc::new(RefreshingTokens::new(http.clone(), client, signed.refresh.clone()));
    let account = Drive::new(http, tokens).about_email()?;
    let _ = session_secrets().set(&google_refresh(&account), signed.refresh.as_bytes());
    Ok(account)
}

/// Moves a sign-in of this run to the keyring.
pub fn keep_sign_in(account: &str) {
    let key = google_refresh(account);
    let Some(refresh) = session_secrets().get(&key).ok().flatten() else { return };
    match secrets().and_then(|s| s.set(&key, &refresh).map_err(|e| Error::Usage(e.to_string()))) {
        Ok(()) => drop_sign_in(account),
        // No keyring: the session lasts while this program runs.
        Err(e) => log(&format!("Google session kept in memory only: {e}")),
    }
}

/// Forgets a sign-in of this run that was not kept.
pub fn drop_sign_in(account: &str) {
    let _ = session_secrets().delete(&google_refresh(account));
}

pub fn google_sign_out(account: &str) -> Result<()> {
    let key = google_refresh(account);
    let _ = session_secrets().delete(&key);
    match secrets() {
        Ok(store) => store.delete(&key).map_err(|e| Error::Usage(e.to_string())),
        Err(_) => Ok(()),
    }
}

/// Secrets for this run only, when the computer has no keyring.
fn session_secrets() -> &'static MemorySecrets {
    static SESSION: std::sync::OnceLock<MemorySecrets> = std::sync::OnceLock::new();
    SESSION.get_or_init(MemorySecrets::default)
}

/// The destination of a backup, and its local path when it is a folder
/// on this computer (left out of the backup when it lies inside home).
/// Never creates anything: a backup that was renamed or moved to the trash
/// in Google Drive is not found, instead of replaced by an empty folder.
pub fn destination(
    target: &Target,
    settings: &Settings,
    limit_kb: Option<u64>,
) -> Result<(Arc<dyn Destination>, Option<PathBuf>)> {
    reach(target, settings, limit_kb, false)
}

/// [`destination`] for a backup about to be created.
pub fn new_destination(
    target: &Target,
    settings: &Settings,
    limit_kb: Option<u64>,
) -> Result<(Arc<dyn Destination>, Option<PathBuf>)> {
    reach(target, settings, limit_kb, true)
}

fn reach(
    target: &Target,
    settings: &Settings,
    limit_kb: Option<u64>,
    create: bool,
) -> Result<(Arc<dyn Destination>, Option<PathBuf>)> {
    match target {
        Target::Drive { name } => {
            let drive = drive_client(settings, limit_kb)?;
            let folder =
                if create { DriveFolder::open(drive, name)? } else { DriveFolder::open_existing(drive, name)? };
            let folder: Arc<dyn Destination> = Arc::new(folder);
            if !create {
                // Thousands of files, seconds to list, and only a backup or a
                // restore needs them: ready by then, without holding the rest.
                let ahead = folder.clone();
                std::thread::spawn(move || ahead.list(Dir::Packs, false).map(|_| ()));
            }
            Ok((folder, None))
        }
        Target::Local { path } => {
            let path = std::path::absolute(path)?;
            Ok((Arc::new(LocalFolder::new(&path)), Some(path)))
        }
    }
}

/// What a local folder holds, before using it for a backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderState {
    Missing,
    Empty,
    Repository,
    /// Holds other files: not used, to keep backups apart from other data.
    Other,
}

pub fn inspect_folder(path: &Path) -> FolderState {
    match std::fs::read_dir(path) {
        Err(_) => FolderState::Missing,
        Ok(mut entries) => {
            // A new repository holds only `config` until its first backup.
            if path.join("config").is_file() {
                FolderState::Repository
            } else if entries.next().is_none() {
                FolderState::Empty
            } else {
                FolderState::Other
            }
        }
    }
}

/// Opens with the key kept in the keyring, if there is one that fits.
pub fn open_with_keyring(dest: Arc<dyn Destination>) -> Result<Option<Repo>> {
    let config = Repository::read_config(&dest)?;
    let Ok(store) = SecretService::connect() else { return Ok(None) };
    let Ok(Some(master)) = store.get(&repo_key(&config.repo_id)) else { return Ok(None) };
    match Repository::open_known(dest, config, &Credential::MasterKey(Zeroizing::new(master)), cache_options()) {
        Err(Error::WrongKey) => Ok(None),
        other => other.map(Some),
    }
}

pub fn open_with(dest: Arc<dyn Destination>, credential: &Credential) -> Result<Repo> {
    Repository::open(dest, credential, cache_options())
}

/// Keeps (or removes) this backup's key in the keyring.
pub fn remember_key(repo: &Repo, remember: bool) -> Result<()> {
    let store = secrets()?;
    let key = repo_key(&repo.config.repo_id);
    let done = if remember { store.set(&key, repo.keys.master_key()) } else { store.delete(&key) };
    done.map_err(|e| Error::Usage(e.to_string()))
}

pub fn key_remembered(repo_id: &str) -> bool {
    SecretService::connect().ok().and_then(|s| s.get(&repo_key(repo_id)).ok().flatten()).is_some()
}

pub fn forget_key(repo_id: &str) -> Result<()> {
    secrets()?.delete(&repo_key(repo_id)).map_err(|e| Error::Usage(e.to_string()))
}

/// A path inside the home folder, relative to it. Refuses anything outside.
pub fn inside_home(home: &Path, path: &Path) -> Result<Vec<u8>> {
    let absolute = if path.is_absolute() { path.to_path_buf() } else { home.join(path) };
    let mut parts: Vec<&[u8]> = Vec::new();
    for c in absolute.strip_prefix(home).map_err(|_| Error::OutsideHome(path.display().to_string()))?.components() {
        match c {
            std::path::Component::Normal(name) => parts.push(name.as_bytes()),
            std::path::Component::CurDir => {}
            _ => return Err(Error::OutsideHome(path.display().to_string())),
        }
    }
    Ok(parts.join(&b'/'))
}

/// The exclusion rules for `what`, with the repository itself left out
/// when it is a folder inside home. With only some folders chosen, one that
/// was left out before is saved: the choice made later wins.
pub fn exclusions(home: &Path, what: &What, repo_path: Option<&Path>) -> Result<Exclusions> {
    let rel = |paths: &[String]| paths.iter().map(|p| inside_home(home, Path::new(p))).collect::<Result<Vec<_>>>();
    for id in &what.presets {
        if !PRESETS.iter().any(|p| p.id == id) {
            return Err(Error::Usage(format!("unknown preset \"{id}\"")));
        }
    }
    let only = rel(&what.only)?;
    let holds_chosen =
        |out: &[u8]| only.iter().any(|o| o.strip_prefix(out).is_some_and(|r| r.is_empty() || r[0] == b'/'));
    let mut paths = rel(&what.leave_out)?;
    paths.retain(|out| !holds_chosen(out));
    Ok(Exclusions {
        presets: what.presets.clone(),
        paths,
        patterns: what.patterns.iter().map(|p| pattern(home, p)).filter(|p| !p.is_empty()).collect(),
        cross_mounts: rel(&what.cross_mounts)?,
        repository: repo_path.and_then(|p| repository_inside(home, p)),
    })
}

/// A pattern as the engine wants it, from the home folder and without
/// slashes around it: people also write `~/Videos`, `/Videos` or `Videos/`.
fn pattern(home: &Path, text: &str) -> String {
    let text = text.trim();
    let home = home.to_string_lossy();
    let inside = text.strip_prefix(&*home).filter(|r| r.starts_with('/')).unwrap_or(text);
    let mut rest = inside.strip_prefix('~').filter(|r| r.starts_with('/')).unwrap_or(inside);
    while let Some(r) = rest.strip_prefix('/').or_else(|| rest.strip_prefix("./")) {
        rest = r;
    }
    rest.trim_end_matches('/').to_owned()
}

/// Where the repository is inside home, whatever links lead to either.
fn repository_inside(home: &Path, repo: &Path) -> Option<Vec<u8>> {
    let real = || inside_home(&home.canonicalize().ok()?, &repo.canonicalize().ok()?).ok();
    real().or_else(|| inside_home(home, repo).ok())
}

/// Said instead of making a backup with nothing in it.
pub const NO_CHOSEN: &str =
    "none of the chosen folders can be saved: they are not there, or another choice leaves them out";

/// The chosen items (`What::only`) that a backup would not save.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Unsaved {
    /// Not there: deleted, moved or renamed. One reached through a link
    /// counts too, as links are never followed. One that is there and cannot
    /// be read fails the backup instead.
    pub missing: Vec<String>,
    /// Left out by a suggestion, a pattern, or what is always left out.
    pub left_out: Vec<String>,
}

pub fn unsaved_chosen(home: &Path, what: &What, repo_path: Option<&Path>) -> Result<Unsaved> {
    let matcher = Matcher::new(&exclusions(home, what, repo_path)?);
    let gone =
        |e: &std::io::Error| matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory);
    let mut unsaved = Unsaved::default();
    for item in &what.only {
        let rel = PathBuf::from(std::ffi::OsString::from_vec(inside_home(home, Path::new(item))?));
        let steps: Vec<&Path> = rel.ancestors().filter(|p| !p.as_os_str().is_empty()).collect();
        let there = steps.iter().all(|p| match std::fs::symlink_metadata(home.join(p)) {
            Ok(meta) => *p == rel || meta.is_dir(),
            Err(e) => !gone(&e),
        });
        let ruled_out = |p: &&Path| {
            let dir = home.join(p.parent().unwrap_or(Path::new("")));
            let beside =
                |name: &[u8]| dir.join(std::ffi::OsStr::from_bytes(name)).symlink_metadata().is_ok_and(|m| m.is_file());
            matcher.check_beside(path_bytes(p), beside) == Verdict::LeaveOut || scan::marked_as_cache(&home.join(p))
        };
        if !there {
            unsaved.missing.push(item.clone());
        } else if steps.iter().any(ruled_out) {
            unsaved.left_out.push(item.clone());
        }
    }
    Ok(unsaved)
}

/// The outcome of [`run_backup`].
pub struct BackupDone {
    pub snapshot: Snapshot,
    /// Bytes sent by this backup.
    pub uploaded: u64,
    /// Old backups removed afterwards, by the retention setting.
    pub forgotten: usize,
    /// A failure while removing old backups; the new backup is safe.
    pub cleanup_error: Option<Error>,
    /// The first items that could not be read, relative to home.
    pub skipped_paths: Vec<String>,
    /// Chosen items that are not in this backup.
    pub unsaved: Unsaved,
    /// Folders that lost many files since the backup before.
    pub losses: Option<Losses>,
    /// The check made after this backup, if one was due: was all well?
    pub check: Option<bool>,
}

impl BackupDone {
    /// What the settings keep about this backup.
    pub fn last_backup(&self) -> LastBackup {
        let st = &self.snapshot.stats;
        LastBackup {
            time: self.snapshot.time.clone(),
            files: st.files,
            bytes: st.bytes,
            skipped: st.skipped,
            skipped_paths: self.skipped_paths.clone(),
            missing: self.unsaved.missing.clone(),
            losses: self.losses.clone(),
        }
    }
}

/// A check runs by itself after a backup when the last one is older.
const CHECK_EVERY_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// Data the next backup can still bring back is missing.
fn needs_repair(last: Option<&LastCheck>) -> bool {
    last.is_some_and(|c| !c.ok && !c.newest_ok)
}

/// Is a check due? After one that failed always: the next backup repairs,
/// and only a new check can say that it worked.
fn check_due(last: Option<&LastCheck>, now: i64) -> bool {
    needs_repair(last) || last.is_none_or(|c| parse_iso(&c.time).is_none_or(|t| now - t >= CHECK_EVERY_MS || t > now))
}

/// Keeps the result of a check the person asked for. A quick check that went
/// well does not clear damage only a full one can see (a local folder keeps no
/// checksums): that stays until the next backup repairs it.
pub fn record_check(repo: &Repo, report: &CheckReport, full: bool) -> Result<()> {
    let ok = report.ok();
    let damaged = Settings::load()?.last_check.is_some_and(|c| c.full && needs_repair(Some(&c)));
    if ok && !full && damaged {
        return Ok(());
    }
    let newest_ok = ok || (!damaged && newest_whole(repo, report, latest_of_this_computer(repo)?.as_ref()));
    save_check(repo, ok, full || damaged, newest_ok)
}

fn save_check(repo: &Repo, ok: bool, full: bool, newest_ok: bool) -> Result<()> {
    Settings::update(|s| {
        if s.repo_id.as_deref() == Some(&repo.config.repo_id) {
            s.last_check = Some(LastCheck { time: now_iso(), ok, full, newest_ok });
        }
        Ok(())
    })
    .map(|_| ())
}

/// After a check that failed: takes out of the index what is really lost,
/// so that the backup about to run uploads it again. Where the destination
/// keeps no checksums (a local folder), damage is found by reading it all.
fn repair_lost(repo: &mut Repo, dest: Arc<dyn Destination>, full: bool, cancel: Option<&AtomicBool>) -> Result<()> {
    let mut lock = Lock::acquire(dest.clone(), LockKind::Prune, &device())?;
    let done = (|| {
        repo.load_index()?;
        let mut report = check(repo, false, cancel, &mut |_| {})?;
        // Something cannot be read, but no pack is known to be at fault.
        let records = !report.damaged_index.is_empty() || !report.damaged_snapshots.is_empty();
        let unexplained =
            !report.ok() && !records && report.missing_packs.is_empty() && report.damaged_packs.is_empty();
        if (full || unexplained) && dest.list(Dir::Packs, false)?.iter().any(|p| p.sha256.is_none()) {
            report = check(repo, true, cancel, &mut |_| {})?;
        }
        repair(repo, &report)
    })();
    lock.release();
    log(&format!("repaired the backup: {} lost packs or damaged records", done?));
    Ok(())
}

/// After a check that failed: is the newest backup complete all the same,
/// because only older ones need what is gone?
fn newest_whole(repo: &Repo, report: &CheckReport, newest: Option<&Snapshot>) -> bool {
    let lost = report.missing_packs.len() + report.damaged_packs.len() + report.damaged_blobs;
    let records = report.damaged_index.len() + report.damaged_snapshots.len();
    let Some(snapshot) = newest.filter(|_| lost + records == 0) else { return false };
    reachable(repo, std::slice::from_ref(snapshot)).is_ok_and(|ids| ids.iter().all(|id| repo.locate(id).is_some()))
}

fn losses_since(repo: &Repo, before: Option<&Snapshot>, now: &Snapshot) -> Option<Losses> {
    let before = before?;
    match losses(repo, before, now) {
        Ok(found) if found.is_empty() => None,
        Ok(found) => {
            let places: Vec<_> = found.into_iter().map(|l| LostPlace { path: l.path, files: l.files }).collect();
            let list: Vec<_> = places.iter().map(|p| format!("{} -{}", p.path, p.files)).collect();
            log(&format!("far fewer files than in the backup of {}: {}", before.time, list.join(" | ")));
            Some(Losses { before: before.time.clone(), places })
        }
        // The backup is safe; only the comparison is missing.
        Err(e) => {
            log(&format!("could not compare with the backup before: {e}"));
            None
        }
    }
}

/// Backs up the home folder by `what`, under the repository lock. Before
/// it, repairs what a failed check found; after it, compares with the
/// backup before, checks the repository when that is due, and removes
/// backups older than `keep_months` (0 keeps everything) unless something
/// is wrong. `on_phase` hears "repair", "check" and "cleanup".
#[allow(clippy::too_many_arguments)]
pub fn run_backup(
    repo: &mut Repo,
    dest: Arc<dyn Destination>,
    repo_path: Option<&Path>,
    what: &What,
    keep_months: u32,
    cancel: Option<&AtomicBool>,
    on_progress: &mut dyn FnMut(&Progress),
    on_phase: &mut dyn FnMut(&'static str),
) -> Result<BackupDone> {
    let home = home()?;
    let exclusions = exclusions(&home, what, repo_path)?;
    let selection = if what.only.is_empty() {
        None
    } else {
        Some(what.only.iter().map(|p| inside_home(&home, Path::new(p))).collect::<Result<Vec<_>>>()?)
    };
    let unsaved = unsaved_chosen(&home, what, repo_path)?;
    for (why, items) in [("not there", &unsaved.missing), ("left out", &unsaved.left_out)] {
        if !items.is_empty() {
            log(&format!("chosen but {why}: {}", items.join(" | ")));
        }
    }
    if !what.only.is_empty() && unsaved.missing.len() + unsaved.left_out.len() == what.only.len() {
        return Err(Error::Usage(NO_CHOSEN.into()));
    }
    let mounts = scan::uncrossed_mounts(&home, &what.only)?;
    // One backup at a time on this computer: the window, the timer, the CLI.
    let _here = schedule::LocalLock::take()?;
    repo.confirm()?;
    let device = device();
    // Checks are kept for this computer's own backup only.
    let settings = Settings::load()?;
    let ours = settings.repo_id.as_deref() == Some(&repo.config.repo_id);
    let last_check = settings.last_check.filter(|_| ours);
    let unseen = settings.last_backup.is_some_and(|b| ours && b.losses.is_some());
    // The repository counts uploads for as long as it is open.
    let sent_before = repo.uploaded_bytes;
    let mut full_again = false;
    // A damaged index is seen on opening: no need to wait for a check.
    if !repo.damaged_index().is_empty() || needs_repair(last_check.as_ref()) {
        on_phase("repair");
        let full = last_check.as_ref().is_some_and(|c| c.full);
        match repair_lost(repo, dest.clone(), full, cancel) {
            Err(Error::Aborted) => return Err(Error::Aborted),
            // A backup now is still worth having; the check after it says
            // whether something is missing.
            Err(e) => {
                log(&format!("could not repair before the backup: {e}"));
                full_again = full;
            }
            Ok(()) => {}
        }
    }
    let mut lock = Lock::acquire(dest.clone(), LockKind::Backup, &device)?;
    let mut skipped_paths = Vec::new();
    let mut seen_issues = 0;
    let result: Result<_> = (|| {
        repo.refresh_index()?;
        let parent = latest_of(repo, &device, &home)?;
        let mut options = BackupOptions::new(device.clone(), now_iso());
        options.parent = parent.as_ref();
        options.exclusions = exclusions;
        options.selection = selection;
        options.mount_points = Some(mounts);
        options.cancel = cancel;
        let snapshot = backup(repo, &home, options, &mut |p| {
            if seen_issues != p.issues.len() {
                seen_issues = p.issues.len();
                skipped_paths =
                    p.issues.iter().filter(|i| i.kind == IssueKind::Unreadable).map(|i| i.path.clone()).collect();
            }
            on_progress(p);
        })?;
        Ok((snapshot, parent))
    })();
    lock.release();
    let (snapshot, parent) = result?;
    // Thrown away or unplugged meanwhile: then this backup is not one.
    if let Err(e @ Error::NotFound(_)) = repo.confirm() {
        return Err(e);
    }
    if !skipped_paths.is_empty() {
        log(&format!("{} could not be read: {}", snapshot.stats.skipped, skipped_paths.join(" | ")));
    }
    let uploaded = repo.uploaded_bytes - sent_before;
    let losses = losses_since(repo, parent.as_ref(), &snapshot);
    let checked = if ours && check_due(last_check.as_ref(), now_ms()) {
        on_phase("check");
        match check(repo, full_again, cancel, &mut |_| {}) {
            Ok(report) => {
                let ok = report.ok();
                let newest_ok = ok || newest_whole(repo, &report, Some(&snapshot));
                log(&format!("check after the backup: {}", if ok { "all well".into() } else { format!("{report:?}") }));
                save_check(repo, ok, full_again, newest_ok)?;
                Some(ok)
            }
            // Stopped, or the network went: it stays due.
            Err(e) => {
                log(&format!("check after the backup did not finish: {e}"));
                None
            }
        }
    } else {
        None
    };
    // Old backups are not removed while something is wrong with the new one,
    // or before the person has seen that files went missing: they may be the
    // only ones with what is gone.
    let hold = checked == Some(false) || losses.is_some() || unseen || !unsaved.missing.is_empty();
    let (forgotten, cleanup_error) = if keep_months == 0 || hold {
        (0, None)
    } else {
        on_phase("cleanup");
        match forget(repo, dest, repo_path, keep_months, false) {
            Ok(n) => (n, None),
            Err(e) => (0, Some(e)),
        }
    };
    Ok(BackupDone { snapshot, uploaded, forgotten, cleanup_error, skipped_paths, unsaved, losses, check: checked })
}

/// Keeps the backup just made as this computer's last one. Losses found by an
/// earlier backup stay until the person has seen them: the next backup has
/// nothing to compare them with.
pub fn record_backup(done: &BackupDone) -> Result<()> {
    Settings::update(|s| {
        let mut last = done.last_backup();
        if let Some(earlier) = s.last_backup.take().and_then(|b| b.losses) {
            last.losses = Some(merge_losses(earlier, last.losses));
        }
        s.last_backup = Some(last);
        s.last_problem = None;
        Ok(())
    })
    .map(|_| ())
}

fn merge_losses(mut earlier: Losses, new: Option<Losses>) -> Losses {
    for place in new.map(|n| n.places).unwrap_or_default() {
        match earlier.places.iter_mut().find(|p| p.path == place.path) {
            Some(p) => p.files += place.files,
            None => earlier.places.push(place),
        }
    }
    earlier
}

/// The keyring opens the backup, so the password is asked for now and then:
/// without it (or the recovery key) a lost computer takes the backup with it.
const PASSWORD_EVERY_MS: i64 = 90 * 24 * 60 * 60 * 1000;
const PASSWORD_LATER_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// Time to ask whether the person still knows the password?
pub fn password_due(s: &Settings, now: i64) -> bool {
    let older = |t: &Option<String>, than: i64| t.as_deref().and_then(parse_iso).is_none_or(|t| now - t >= than);
    s.backup.is_some() && older(&s.password_confirmed, PASSWORD_EVERY_MS) && older(&s.password_later, PASSWORD_LATER_MS)
}

/// Is this the backup's password? Remembers that it was right.
pub fn confirm_password(dest: &Arc<dyn Destination>, password: &str) -> Result<bool> {
    let config = Repository::read_config(dest)?;
    match unlock(&config, &Credential::Password(Zeroizing::new(password.to_owned()))) {
        Ok(_) => {
            password_known()?;
            Ok(true)
        }
        Err(Error::WrongKey) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The person has just typed the password, or chosen a new one.
pub fn password_known() -> Result<()> {
    Settings::update(|s| {
        s.password_confirmed = Some(now_iso());
        s.password_later = None;
        Ok(())
    })
    .map(|_| ())
}

/// Sets a new password from an open backup, for who forgot the old one but
/// can still open it on this computer. The recovery key stays the same.
pub fn reset_password(repo: &Repo, dest: &Arc<dyn Destination>, new: &str) -> Result<()> {
    set_password(repo, dest, new)?;
    password_known()
}

fn set_password(repo: &Repo, dest: &Arc<dyn Destination>, new: &str) -> Result<()> {
    let credential = Credential::MasterKey(Zeroizing::new(repo.keys.master_key().to_vec()));
    Repository::change_password(dest, &credential, new, DEFAULT_ARGON2)
}

/// With `leftovers`, data of backups that never finished goes even when no
/// backup is old enough.
/// Removes backups older than `keep_months` (always keeps the latest) and
/// frees their space. Returns how many were removed.
pub fn forget(
    repo: &mut Repo,
    dest: Arc<dyn Destination>,
    repo_path: Option<&Path>,
    keep_months: u32,
    leftovers: bool,
) -> Result<usize> {
    let since = now_ms() - i64::from(keep_months) * MONTH_MS;
    let mut lock = Lock::acquire(dest, LockKind::Prune, &device())?;
    let result =
        forget_older(repo, since).and_then(|n| if n > 0 || leftovers { prune(repo, 0.5).map(|_| n) } else { Ok(0) });
    lock.release();
    let n = result?;
    if let Some(path) = repo_path {
        LocalFolder::new(path).empty_old_trash()?;
    }
    Ok(n)
}

/// The listing of a folder inside a backup, given as a path of names.
/// Version 1 backups hold several folders: the first name picks one.
pub fn entries(repo: &Repo, snap: &Snapshot, path: &[&[u8]]) -> Result<Vec<Entry>> {
    let root = snap.roots.first().ok_or_else(|| Error::Format("backup without folders".into()))?;
    let mut names = path.to_vec();
    let tree = if snap.roots.len() > 1 || root.source.is_none() {
        let first = names.first().copied().unwrap_or_default();
        match snap.roots.iter().find(|r| r.name.as_bytes() == first) {
            Some(r) => {
                names.remove(0);
                r.tree.clone()
            }
            None if names.is_empty() => {
                return Ok(snap
                    .roots
                    .iter()
                    .map(|r| Entry {
                        name: r.name.as_bytes().to_vec(),
                        kind: EntryKind::Dir { subtree: r.tree.clone(), mount: false },
                        meta: Default::default(),
                    })
                    .collect());
            }
            None => return Err(Error::NotFound(String::from_utf8_lossy(first).into_owned())),
        }
    } else {
        root.tree.clone()
    };
    if names.is_empty() {
        return repo.load_tree(&tree);
    }
    match find(repo, &tree, &names)? {
        Some(Entry { kind: EntryKind::Dir { subtree, .. }, .. }) => repo.load_tree(&subtree),
        Some(entry) => Ok(vec![entry]),
        None => Err(Error::NotFound(String::from_utf8_lossy(&names.join(&b'/')).into_owned())),
    }
}

/// The latest backup this computer made of this home folder, if any.
/// Another user of the same computer has a home of their own: their
/// backups are not this one's.
pub fn latest_of_this_computer(repo: &Repo) -> Result<Option<Snapshot>> {
    latest_of(repo, &device(), &home()?)
}

fn latest_of(repo: &Repo, device: &str, home: &Path) -> Result<Option<Snapshot>> {
    let home = home.to_string_lossy();
    Ok(repo
        .list_snapshots()?
        .into_iter()
        .rev()
        .find(|s| s.device == device && s.home.as_ref().is_some_and(|h| h.path == home)))
}

/// The choices of what to save, as a backup recorded them (FORMAT-v2.md
/// 5.4), to carry them over when this computer connects to it again.
pub fn what_from_snapshot(snap: &Snapshot) -> What {
    let mut what = What::default();
    let Some(rules) = snap.roots.first().and_then(|r| r.left_out.as_ref()) else { return what };
    for rule in rules {
        match (rule.kind.as_str(), &rule.id, &rule.path) {
            ("preset", Some(id), _) => what.presets.push(id.clone()),
            ("path", _, Some(path)) => what.leave_out.push(path.clone()),
            ("cross-mount", _, Some(path)) => what.cross_mounts.push(path.clone()),
            ("pattern", _, _) => what.patterns.extend(rule.patterns.clone().unwrap_or_default()),
            _ => {}
        }
    }
    what
}

/// Picks a backup by id, the start of an id, or `latest`.
pub fn pick(repo: &Repo, wanted: &str) -> Result<Snapshot> {
    let snapshots = repo.known_snapshots()?;
    let found = if wanted == "latest" {
        snapshots.last().cloned()
    } else {
        let matching: Vec<_> = snapshots.iter().filter(|s| s.id.starts_with(wanted)).collect();
        if matching.len() > 1 {
            return Err(Error::Usage(format!("\"{wanted}\" matches more than one backup")));
        }
        matching.first().map(|s| (*s).clone())
    };
    found.ok_or_else(|| Error::NotFound(format!("backup \"{wanted}\"")))
}

/// "1.5 GB", in decimal units like the file managers.
pub fn human(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.1} {}", units[unit]) }
}

/// The path as bytes, for comparisons with snapshot paths.
pub fn path_bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 24 * 60 * 60 * 1000;

    #[test]
    fn patterns_may_be_written_as_paths() {
        let home = Path::new("/home/u");
        for text in ["Videos", "Videos/", "/Videos", "~/Videos", "./Videos", " /home/u/Videos/ "] {
            assert_eq!(pattern(home, text), "Videos", "{text}");
        }
        for text in ["**/*.iso", "~backup", "/home/user2/x", ".hidden"] {
            assert_eq!(pattern(home, text), text.trim_start_matches('/'));
        }
    }

    #[test]
    fn a_repository_reached_through_a_link_is_still_inside_home() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        std::fs::create_dir_all(home.join("Disk/backup")).unwrap();
        std::os::unix::fs::symlink("Disk", home.join("link")).unwrap();
        std::os::unix::fs::symlink("home", tmp.path().join("other")).unwrap();
        for (h, repo) in [
            (home.clone(), home.join("link/backup")),
            (tmp.path().join("other"), home.join("Disk/backup")),
            (home.clone(), tmp.path().join("other/Disk/backup")),
        ] {
            assert_eq!(repository_inside(&h, &repo).unwrap(), b"Disk/backup");
        }
        assert_eq!(repository_inside(&home, tmp.path()), None);
    }

    #[test]
    fn chosen_items_that_are_not_saved_are_named() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        for d in ["Downloads/x", "app/target", "Old", "tagged/in", ".cache", "Documents"] {
            std::fs::create_dir_all(home.join(d)).unwrap();
        }
        std::fs::write(home.join("app/Cargo.toml"), "").unwrap();
        std::fs::write(home.join("tagged/CACHEDIR.TAG"), xkyhold_core::rules::CACHEDIR_SIGNATURE).unwrap();
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let out = ["Downloads/x", "app/target", "Old", "tagged/in", ".cache"];
        let mut what = What { only: list(&["Documents", "Gone"]), ..Default::default() };
        what.only.extend(list(&out));
        what.presets = list(&["downloads", "rust-target"]);
        what.patterns = list(&["Old/"]);
        let unsaved = unsaved_chosen(home, &what, None).unwrap();
        assert_eq!(unsaved, Unsaved { missing: list(&["Gone"]), left_out: list(&out) });
    }

    #[test]
    fn a_chosen_folder_is_saved_even_if_it_was_left_out_before() {
        let home = Path::new("/home/u");
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let left_out = list(&["Videos", "Dropbox", "Documents/Old", "Docs"]);
        let mut what = What { leave_out: left_out.clone(), ..Default::default() };
        let paths = |what: &What| {
            let ex = exclusions(home, what, None).unwrap();
            ex.paths.into_iter().map(|p| String::from_utf8(p).unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(paths(&what), left_out);
        // Chosen itself, or something inside it: the choice wins. A part of
        // a chosen folder stays out, and a similar name is another folder.
        what.only = list(&["Videos", "Dropbox/Shared", "Documents"]);
        assert_eq!(paths(&what), ["Documents/Old", "Docs"]);
    }

    #[test]
    fn a_check_is_due_every_month_and_after_damage() {
        let now = parse_iso("2026-12-31T00:00:00.000Z").unwrap();
        let last = |time: &str, ok: bool, newest_ok: bool| LastCheck { time: time.into(), ok, full: false, newest_ok };
        assert!(check_due(None, now));
        assert!(!check_due(Some(&last("2026-12-30T00:00:00.000Z", true, true)), now));
        assert!(check_due(Some(&last("2026-11-30T00:00:00.000Z", true, true)), now));
        assert!(check_due(Some(&last("2026-12-30T00:00:00.000Z", false, false)), now));
        // Only an older backup is damaged: nothing left to repair.
        let old = last("2026-12-30T00:00:00.000Z", false, true);
        assert!(!needs_repair(Some(&old)) && !check_due(Some(&old), now));
    }

    #[test]
    fn asks_for_the_password_now_and_then() {
        let now = parse_iso("2026-12-31T00:00:00.000Z").unwrap();
        let at = |days: i64| Some(xkyhold_core::time::iso(now - days * DAY));
        let s = |confirmed, later| Settings {
            backup: Some(Target::Drive { name: "x".into() }),
            password_confirmed: confirmed,
            password_later: later,
            ..Default::default()
        };
        assert!(!password_due(&Settings::default(), now), "no backup, no question");
        assert!(password_due(&s(None, None), now));
        assert!(!password_due(&s(at(30), None), now));
        assert!(password_due(&s(at(91), None), now));
        assert!(!password_due(&s(None, at(2)), now));
        assert!(password_due(&s(None, at(8)), now));
    }

    #[test]
    fn a_forgotten_password_can_be_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let dest: Arc<dyn Destination> = Arc::new(LocalFolder::new(dir.path()));
        let fast = xkyhold_core::crypto::Argon2Params { memory_kib: 1024, iterations: 1, parallelism: 1 };
        let (repo, recovery) =
            Repository::create(dest.clone(), "old password", fast, now_iso(), Options::default()).unwrap();
        set_password(&repo, &dest, "new password").unwrap();
        let opens = |c: Credential| unlock(&Repository::read_config(&dest).unwrap(), &c).is_ok();
        assert!(opens(Credential::Password("new password".to_owned().into())));
        assert!(!opens(Credential::Password("old password".to_owned().into())));
        assert!(opens(Credential::RecoveryKey(recovery.to_string().into())));
    }

    #[test]
    fn unseen_losses_add_up() {
        let l = |before: &str, places: &[(&str, u64)]| Losses {
            before: before.into(),
            places: places.iter().map(|(p, n)| LostPlace { path: (*p).into(), files: *n }).collect(),
        };
        let merged = merge_losses(l("1", &[("a", 100)]), Some(l("2", &[("a", 50), ("b", 200)])));
        assert_eq!(merged, l("1", &[("a", 150), ("b", 200)]));
        assert_eq!(merge_losses(l("1", &[("a", 100)]), None), l("1", &[("a", 100)]));
    }

    #[test]
    fn inside_home_refuses_escapes() {
        let home = Path::new("/home/u");
        assert_eq!(inside_home(home, Path::new("Documents/a")).unwrap(), b"Documents/a");
        assert_eq!(inside_home(home, Path::new("/home/u/x")).unwrap(), b"x");
        assert!(inside_home(home, Path::new("../v")).is_err());
        assert!(inside_home(home, Path::new("/etc")).is_err());
        assert!(inside_home(home, Path::new("a/../../v")).is_err());
    }

    #[test]
    fn what_comes_back_from_the_rules_a_backup_recorded() {
        use xkyhold_core::rules::Matcher;
        let ex = exclusions(
            Path::new("/home/u"),
            &What {
                leave_out: vec!["Videos".into()],
                presets: vec!["node-modules".into()],
                patterns: vec!["**/*.iso".into()],
                cross_mounts: vec!["Data".into()],
                only: vec![],
            },
            Some(Path::new("/home/u/Backups/XkyHold")),
        )
        .unwrap();
        let snap = Snapshot {
            origin: None,
            format: Some(2),
            id: String::new(),
            time: String::new(),
            device: String::new(),
            home: None,
            roots: vec![xkyhold_core::snapshot::Root {
                chosen: None,
                name: "home".into(),
                tree: String::new(),
                source: None,
                meta: None,
                left_out: Some(Matcher::new(&ex).rules()),
            }],
            stats: Default::default(),
            parent: None,
        };
        let what = what_from_snapshot(&snap);
        assert_eq!(what.leave_out, ["Videos"]);
        assert_eq!(what.presets, ["node-modules"]);
        assert_eq!(what.patterns, ["**/*.iso"]);
        assert_eq!(what.cross_mounts, ["Data"]);
    }

    /// Two users of one computer share a backup: each sees only its own.
    #[test]
    fn old_backups_go_and_the_rest_still_restores() {
        use xkyhold_core::backup::{BackupOptions, backup};
        use xkyhold_core::crypto::Argon2Params;
        use xkyhold_core::destination::{Dir, MemoryDestination};
        let fast = Argon2Params { memory_kib: 1024, iterations: 1, parallelism: 1 };
        let dest: Arc<dyn Destination> = Arc::new(MemoryDestination::default());
        let (mut repo, _) = Repository::create(dest.clone(), "pw", fast, "t".into(), Options::default()).unwrap();
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("always"), "here").unwrap();
        let save = |repo: &mut Repo, days: i64| {
            std::fs::write(home.path().join("changes"), format!("{days} days ago")).unwrap();
            let mut o = BackupOptions::new("pc".into(), xkyhold_core::time::iso(now_ms() - days * 86_400_000));
            o.mount_points = Some(std::collections::HashSet::new());
            backup(repo, home.path(), o, &mut |_| {}).unwrap();
        };
        for days in [400, 200, 80, 40, 1] {
            save(&mut repo, days);
        }
        let packs = dest.list(Dir::Packs, true).unwrap().len();
        assert_eq!(forget(&mut repo, dest.clone(), None, 12, false).unwrap(), 1);
        assert_eq!(forget(&mut repo, dest.clone(), None, 12, false).unwrap(), 0);
        assert_eq!(forget(&mut repo, dest.clone(), None, 3, false).unwrap(), 1);
        assert_eq!(repo.list_snapshots().unwrap().len(), 3);
        assert!(dest.list(Dir::Packs, true).unwrap().len() < packs);
        assert!(check(&repo, true, None, &mut |_| {}).unwrap().ok());
        // Nothing old, but a pack no backup finished with.
        dest.put(Dir::Packs, &"a".repeat(64), b"half").unwrap();
        forget(&mut repo, dest.clone(), None, 3, false).unwrap();
        assert!(dest.get(Dir::Packs, &"a".repeat(64), None).is_ok());
        assert_eq!(forget(&mut repo, dest.clone(), None, 3, true).unwrap(), 0);
        assert!(dest.get(Dir::Packs, &"a".repeat(64), None).is_err());
        // The newest stays, however old.
        assert_eq!(forget(&mut repo, dest, None, 0, false).unwrap(), 2);
        assert_eq!(repo.list_snapshots().unwrap().len(), 1);
    }

    #[test]
    fn the_latest_backup_is_of_this_home() {
        use xkyhold_core::backup::{BackupOptions, backup};
        use xkyhold_core::crypto::Argon2Params;
        use xkyhold_core::destination::MemoryDestination;
        let fast = Argon2Params { memory_kib: 1024, iterations: 1, parallelism: 1 };
        let dest: Arc<dyn Destination> = Arc::new(MemoryDestination::default());
        let (mut repo, _) = Repository::create(dest, "pw", fast, "t".into(), Options::default()).unwrap();
        let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for (home, time) in [(&one, "2026-11-14T10:00:00.000Z"), (&two, "2026-11-14T11:00:00.000Z")] {
            std::fs::write(home.path().join("f"), time).unwrap();
            let mut o = BackupOptions::new("pc".into(), time.into());
            o.mount_points = Some(std::collections::HashSet::new());
            backup(&mut repo, home.path(), o, &mut |_| {}).unwrap();
        }
        let of = |home: &Path, device: &str| latest_of(&repo, device, home).unwrap().map(|s| s.time);
        assert_eq!(of(one.path(), "pc").as_deref(), Some("2026-11-14T10:00:00.000Z"));
        assert_eq!(of(two.path(), "pc").as_deref(), Some("2026-11-14T11:00:00.000Z"));
        assert_eq!(of(Path::new("/home/new"), "pc"), None);
        assert_eq!(of(one.path(), "other"), None);
    }

    #[test]
    fn folder_states() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(inspect_folder(&dir.path().join("nope")), FolderState::Missing);
        assert_eq!(inspect_folder(dir.path()), FolderState::Empty);
        std::fs::write(dir.path().join("x"), b"x").unwrap();
        assert_eq!(inspect_folder(dir.path()), FolderState::Other);
        std::fs::remove_file(dir.path().join("x")).unwrap();
        std::fs::write(dir.path().join("config"), b"{}").unwrap();
        assert_eq!(inspect_folder(dir.path()), FolderState::Repository);
    }
}

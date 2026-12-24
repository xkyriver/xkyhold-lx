//! `xkyhold-lx-cli`: back up and restore the home folder from the command
//! line. Used by the automatic backup (systemd user timer) and by people
//! who prefer a terminal.
//!
//! The password comes from `XKYHOLD_LX_PASSWORD` or is asked on the
//! terminal; it is never stored.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand, ValueEnum};
use xkyhold_app::{Settings, Target, What, human};
use xkyhold_core::check::check;
use xkyhold_core::crypto::{Credential, DEFAULT_ARGON2};
use xkyhold_core::destination::Destination;
use xkyhold_core::repo::Repository;
use xkyhold_core::restore::{Conflict, RestoreOptions, restore};
use xkyhold_core::rules::PRESETS;
use xkyhold_core::snapshot::Snapshot;
use xkyhold_core::time::now_iso;
use xkyhold_core::tree::{Entry, EntryKind};
use xkyhold_core::{Error, Result};
use xkyhold_dest_drive::DriveFolder;
use zeroize::Zeroizing;

#[derive(Parser)]
#[command(name = "xkyhold-lx-cli", version, about = "Encrypted backup of your home folder")]
struct Cli {
    /// The backup: a folder on this computer (an external disk, a NAS).
    /// Without --repo or --drive, the backup set up on this computer.
    #[arg(long, global = true, env = "XKYHOLD_LX_REPO", conflicts_with = "drive")]
    repo: Option<PathBuf>,
    /// The backup: the folder XkyHold/<NAME> in your Google Drive (see `login`).
    #[arg(long, global = true, env = "XKYHOLD_LX_DRIVE")]
    drive: Option<String>,
    /// Upload at most this many kilobytes per second to Google Drive.
    #[arg(long, global = true, value_name = "KB/s")]
    limit_upload: Option<u64>,
    /// Open with the recovery key instead of the password.
    #[arg(long, global = true)]
    recovery_key: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new backup and show its recovery key.
    Init,
    /// Back up your home folder, or only some items inside it.
    Backup {
        /// Back up only these items (paths inside your home folder).
        #[arg(long = "only")]
        only: Vec<PathBuf>,
        /// Leave out these items (paths inside your home folder).
        #[arg(long = "leave-out")]
        leave_out: Vec<PathBuf>,
        /// Switch on a suggested exclusion (see `presets`).
        #[arg(long = "preset")]
        presets: Vec<String>,
        /// Leave out what matches a pattern (`**/*.iso`).
        #[arg(long = "pattern")]
        patterns: Vec<String>,
        /// Back up a disk mounted inside your home folder.
        #[arg(long = "cross-mount")]
        cross_mounts: Vec<PathBuf>,
    },
    /// List the backups made.
    Snapshots,
    /// List what a backup holds.
    Ls {
        /// Snapshot id (or the start of it), or `latest`.
        snapshot: String,
        /// A folder inside the backup.
        path: Option<String>,
    },
    /// Restore from a backup into a folder inside your home folder.
    Restore {
        snapshot: String,
        /// Items to restore (paths inside the backup); everything by default.
        paths: Vec<String>,
        /// Where to restore: any folder you can write to, inside or outside your home
        /// folder (an external disk, for example). It is created if missing.
        #[arg(long)]
        to: PathBuf,
        #[arg(long, value_enum, default_value_t = ConflictArg::KeepBoth)]
        conflict: ConflictArg,
    },
    /// Check that the backup is complete and intact.
    Check {
        /// Also download and verify every piece of data.
        #[arg(long)]
        full: bool,
    },
    /// Remove backups older than some months (always keeps the latest) and free their space.
    Forget {
        #[arg(long)]
        keep_months: u32,
    },
    /// Show the state of the backup.
    Status,
    /// List the suggested exclusions.
    Presets,
    /// For whoever publishes: check a prepared release folder (latest.json
    /// and each package) against a public key, as the app will.
    #[command(hide = true)]
    CheckRelease {
        /// The folder scripts/release prepared.
        dir: PathBuf,
        /// The public key file (the .pub that `tauri signer generate` wrote).
        #[arg(long)]
        key: PathBuf,
    },
    /// Connect to your Google Drive (opens the browser).
    Login {
        /// Print the sign-in address instead of opening the browser.
        #[arg(long)]
        no_browser: bool,
    },
    /// Disconnect from Google Drive on this computer.
    Logout,
    /// List the backups in your Google Drive.
    Backups,
    /// Keep this backup's key in the keyring, so backups need no password.
    Remember,
    /// Remove this backup's key from the keyring.
    ForgetKey,
}

#[derive(Clone, Copy, ValueEnum)]
enum ConflictArg {
    Skip,
    Replace,
    KeepBoth,
}

type Repo = xkyhold_app::Repo;

/// The backup named by `--repo` / `--drive`, else the one set up on this
/// computer (by the window or an earlier command).
fn target(cli: &Cli, settings: &Settings) -> Result<(Target, bool)> {
    if let Some(name) = &cli.drive {
        return Ok((Target::Drive { name: name.clone() }, false));
    }
    if let Some(path) = &cli.repo {
        return Ok((Target::Local { path: std::path::absolute(path)? }, false));
    }
    match &settings.backup {
        Some(t) => Ok((t.clone(), true)),
        None => Err(Error::Usage("say where the backup is with --repo or --drive, or set it up in the window".into())),
    }
}

fn destination(cli: &Cli) -> Result<(Arc<dyn Destination>, Option<PathBuf>)> {
    let settings = Settings::load()?;
    let (target, _) = target(cli, &settings)?;
    xkyhold_app::destination(&target, &settings, cli.limit_upload)
}

/// Opens with the password (or recovery key) when given, else with the
/// key kept in the keyring, else asks for the password.
fn open_dest(cli: &Cli, dest: Arc<dyn Destination>) -> Result<Repo> {
    let explicit = cli.recovery_key || std::env::var_os("XKYHOLD_LX_PASSWORD").is_some();
    if !explicit && let Some(repo) = xkyhold_app::open_with_keyring(dest.clone())? {
        return Ok(repo);
    }
    xkyhold_app::open_with(dest, &credential(cli)?)
}

fn ask(prompt: &str, env: &str) -> Result<Zeroizing<String>> {
    if let Ok(value) = std::env::var(env) {
        return Ok(Zeroizing::new(value));
    }
    Ok(Zeroizing::new(rpassword::prompt_password(prompt)?))
}

fn credential(cli: &Cli) -> Result<Credential> {
    Ok(if cli.recovery_key {
        Credential::RecoveryKey(ask("Recovery key: ", "XKYHOLD_LX_RECOVERY_KEY")?)
    } else {
        Credential::Password(ask("Password: ", "XKYHOLD_LX_PASSWORD")?)
    })
}

fn open(cli: &Cli) -> Result<Repo> {
    let (dest, _) = destination(cli)?;
    open_dest(cli, dest)
}

/// A line on stderr every few seconds while a long backup runs.
fn ticker() -> impl FnMut(&xkyhold_core::backup::Progress) {
    let mut last = std::time::Instant::now();
    move |p| {
        if last.elapsed().as_secs() >= 5 {
            last = std::time::Instant::now();
            eprintln!("  {} files, {} read… {}", p.files, human(p.bytes), p.current);
        }
    }
}

fn split_path(path: &str) -> Vec<&[u8]> {
    path.split('/').filter(|p| !p.is_empty()).map(str::as_bytes).collect()
}

fn root_and_entries(repo: &Repo, snap: &Snapshot, path: Option<&str>) -> Result<Vec<Entry>> {
    let names = path.map(split_path).unwrap_or_default();
    xkyhold_app::entries(repo, snap, &names).map_err(|e| match e {
        Error::NotFound(_) => Error::Usage(format!("nothing at \"{}\" in this backup", path.unwrap_or_default())),
        e => e,
    })
}

fn run(cli: &Cli) -> Result<()> {
    match &cli.command {
        Command::Login { no_browser } => {
            let account = xkyhold_app::google_sign_in(&mut |url| {
                if *no_browser || std::process::Command::new("xdg-open").arg(url).status().is_err() {
                    println!("Open this address in your browser to connect XkyHold-lx:\n\n{url}\n");
                } else {
                    println!("Your browser opened Google's sign-in page. Waiting for you to finish there…");
                }
            })?;
            let mut settings = Settings::load()?;
            settings.account = Some(account.clone());
            settings.save()?;
            println!("Connected to the Google Drive of {account}.");
        }
        Command::Logout => {
            let mut settings = Settings::load()?;
            if let Some(account) = settings.account.take() {
                xkyhold_app::google_sign_out(&account)?;
                settings.save()?;
                println!("Disconnected from the Google Drive of {account} on this computer.");
            }
        }
        Command::Backups => {
            for name in DriveFolder::list_repositories(&xkyhold_app::drive_client(&Settings::load()?, None)?)? {
                println!("{name}");
            }
        }
        Command::Remember => {
            let (dest, _) = destination(cli)?;
            let repo = xkyhold_app::open_with(dest, &credential(cli)?)?;
            xkyhold_app::remember_key(&repo, true)?;
            println!("This computer now opens this backup without the password.");
        }
        Command::ForgetKey => {
            let (dest, _) = destination(cli)?;
            let config = Repository::read_config(&dest)?;
            xkyhold_app::forget_key(&config.repo_id)?;
            println!("This computer will ask for the password again.");
        }
        Command::CheckRelease { dir, key } => {
            let key = std::fs::read_to_string(key)?;
            let sig = std::fs::read_to_string(dir.join("latest.json.sig"))?;
            let latest = xkyhold_app::update::Latest::verified(&std::fs::read(dir.join("latest.json"))?, &sig, &key)?;
            for (kind, file) in &latest.files {
                let name = file.url.rsplit('/').next().unwrap_or_default();
                latest.verify_package(kind, &std::fs::read(dir.join(name))?, &key)?;
                println!("ok  {kind:16} {name}");
            }
            println!("latest.json {} is signed, and so is every package.", latest.version);
        }
        Command::Presets => {
            for p in PRESETS {
                let beside = p.beside.map(|f| format!("  (only next to {f})")).unwrap_or_default();
                println!("{:16} {}{beside}", p.id, p.patterns.join("  "));
            }
        }
        Command::Init => {
            let settings = Settings::load()?;
            let (target, _) = target(cli, &settings)?;
            let (dest, _) = xkyhold_app::new_destination(&target, &settings, cli.limit_upload)?;
            let password = ask("New password: ", "XKYHOLD_LX_PASSWORD")?;
            if std::env::var("XKYHOLD_LX_PASSWORD").is_err() && *ask("Repeat it: ", "-")? != *password {
                return Err(Error::Usage("the passwords are different".into()));
            }
            let (_, recovery) =
                Repository::create(dest, &password, DEFAULT_ARGON2, now_iso(), xkyhold_app::cache_options())?;
            println!(
                "Backup created.\n\nRecovery key (keep it away from this computer; it is shown only once):\n\n  {}\n",
                *recovery
            );
        }
        Command::Backup { only, leave_out, presets, patterns, cross_mounts } => {
            let settings = Settings::load()?;
            let (target, configured) = target(cli, &settings)?;
            let (dest, repo_path) = xkyhold_app::destination(&target, &settings, cli.limit_upload)?;
            let mut repo = open_dest(cli, dest.clone())?;
            let text = |paths: &[PathBuf]| paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>();
            let flags = What {
                only: text(only),
                leave_out: text(leave_out),
                presets: presets.clone(),
                patterns: patterns.clone(),
                cross_mounts: text(cross_mounts),
            };
            // With no choices on the command line, the configured backup
            // keeps what was chosen in the window, and its retention.
            let use_settings = configured && flags == What::default();
            let what = if use_settings { settings.what.clone() } else { flags };
            let keep = if use_settings { settings.keep_months } else { 0 };
            let started = std::time::Instant::now();
            let done = xkyhold_app::run_backup(
                &mut repo,
                dest,
                repo_path.as_deref(),
                &what,
                keep,
                None,
                &mut ticker(),
                &mut |phase| {
                    eprintln!(
                        "  {}",
                        match phase {
                            "repair" => "repairing what the last check found…",
                            "check" => "checking the backup…",
                            _ => "removing old backups…",
                        }
                    )
                },
            )?;
            let snap = &done.snapshot;
            let s = &snap.stats;
            if configured {
                xkyhold_app::record_backup(&done)?;
            }
            println!(
                "Backup {} done in {} s: {} files ({}), {} sent.",
                &snap.id[..8],
                started.elapsed().as_secs(),
                s.files,
                human(s.bytes),
                human(done.uploaded)
            );
            for path in &done.unsaved.missing {
                println!("  not there, so not saved: {path}");
            }
            for path in &done.unsaved.left_out {
                println!("  left out by another choice, so not saved: {path}");
            }
            for place in done.losses.iter().flat_map(|l| &l.places) {
                println!("  ~/{}: {} fewer files than in the backup before", place.path, place.files);
            }
            match done.check {
                Some(true) => println!("  Checked: the backup is complete."),
                Some(false) => {
                    println!("  Checked: data is damaged or missing. The next backup sends again what it can.")
                }
                None => {}
            }
            for (count, what) in [
                (s.skipped, "could not be read and were skipped"),
                (s.changed.unwrap_or(0), "changed while being read (stored as read)"),
                (s.special.unwrap_or(0), "special files (sockets, pipes, devices) are never stored"),
                (s.mounts.unwrap_or(0), "other disks inside your home folder were not backed up"),
                (done.forgotten as u64, "old backups were removed"),
            ] {
                if count > 0 {
                    println!("  {count} {what}");
                }
            }
            for path in &done.skipped_paths {
                println!("    not read: {path}");
            }
            if let Some(e) = done.cleanup_error {
                eprintln!("Old backups could not be removed this time ({e}); the new backup is safe.");
            }
        }
        Command::Snapshots => {
            let repo = open(cli)?;
            for s in repo.list_snapshots()? {
                let roots: Vec<&str> = s.roots.iter().map(|r| r.name.as_str()).collect();
                println!(
                    "{}  {}  {:12}  {:>8} files  {:>9}  {}",
                    &s.id[..8],
                    s.time,
                    s.device,
                    s.stats.files,
                    human(s.stats.bytes),
                    roots.join(", ")
                );
            }
        }
        Command::Ls { snapshot, path } => {
            let repo = open(cli)?;
            let snap = xkyhold_app::pick(&repo, snapshot)?;
            for e in root_and_entries(&repo, &snap, path.as_deref())? {
                let (kind, size, extra) = match &e.kind {
                    EntryKind::File { size, .. } => ("-", human(*size), String::new()),
                    EntryKind::Dir { mount: true, .. } => {
                        ("d", String::new(), "  (another disk, not backed up)".into())
                    }
                    EntryKind::Dir { .. } => ("d", String::new(), String::new()),
                    EntryKind::Symlink { target, .. } => {
                        ("l", String::new(), format!(" -> {}", String::from_utf8_lossy(target)))
                    }
                    EntryKind::Unknown(t) => ("?", String::new(), format!("  (unknown type {t})")),
                };
                let mode = e.meta.mode.map(|m| format!("{m:04o}")).unwrap_or_else(|| "    ".into());
                println!("{kind} {mode} {size:>9}  {}{extra}", e.display_name());
            }
        }
        Command::Restore { snapshot, paths, to, conflict } => {
            let target = std::path::absolute(to)?;
            let repo = open(cli)?;
            let snap = xkyhold_app::pick(&repo, snapshot)?;
            let mut entries = Vec::new();
            if paths.is_empty() {
                entries = root_and_entries(&repo, &snap, None)?;
            } else {
                for p in paths {
                    let names = split_path(p);
                    let (parent, last) = names.split_at(names.len().saturating_sub(1));
                    let parent = String::from_utf8_lossy(&parent.join(&b'/')).into_owned();
                    let listing = root_and_entries(&repo, &snap, (!parent.is_empty()).then_some(parent.as_str()))?;
                    let entry = listing.into_iter().find(|e| last.first().is_some_and(|l| e.name == *l));
                    entries.push(entry.ok_or_else(|| Error::Usage(format!("nothing at \"{p}\" in this backup")))?);
                }
            }
            std::fs::create_dir_all(&target)?;
            let conflict = match conflict {
                ConflictArg::Skip => Conflict::Skip,
                ConflictArg::Replace => Conflict::Replace,
                ConflictArg::KeepBoth => Conflict::KeepBoth,
            };
            let r = restore(&repo, &entries, &target, &RestoreOptions { conflict, cancel: None }, &mut |_| {})?;
            println!(
                "Restored {} files ({}), {} folders, {} links into {}.",
                r.files,
                human(r.bytes),
                r.folders,
                r.symlinks,
                target.display()
            );
            for (count, what) in [
                (r.existing, "items already existed and were left alone"),
                (r.bad_names, "items had names that cannot be created and were skipped"),
                (r.unknown, "items of a kind this version does not know were skipped"),
                (r.xattr_failures, "permissions or extended attributes could not be set here"),
                (r.failed, "items could not be restored; everything else was"),
            ] {
                if count > 0 {
                    println!("  {count} {what}");
                }
            }
            for (path, why) in &r.failures {
                println!("    not restored: {path} ({why})");
            }
            if r.failed > 0 {
                return Err(Error::Usage("the restore is not complete".into()));
            }
        }
        Command::Check { full } => {
            let repo = open(cli)?;
            let report = check(&repo, *full, None, &mut |_| {})?;
            xkyhold_app::record_check(&repo, &report, *full)?;
            if report.ok() {
                println!(
                    "The backup is complete: {} packs, {} pieces of data checked.",
                    report.packs, report.blobs_checked
                );
            } else {
                println!("Problems found: {report:?}");
                return Err(Error::Authentication("the backup is damaged"));
            }
        }
        Command::Forget { keep_months } => {
            let (dest, path) = destination(cli)?;
            let mut repo = open_dest(cli, dest.clone())?;
            let n = xkyhold_app::forget(&mut repo, dest, path.as_deref(), *keep_months, true)?;
            println!("{n} old backups removed.");
        }
        Command::Status => {
            let repo = open(cli)?;
            let snapshots = repo.list_snapshots()?;
            println!(
                "Format {}{}; {} backups.",
                repo.config.format,
                if repo.writable() { "" } else { " (made by XkyHold for the browser: restore only)" },
                snapshots.len()
            );
            if let Some(last) = snapshots.last() {
                println!(
                    "Last: {} from {}, {} files ({}).",
                    last.time,
                    last.device,
                    last.stats.files,
                    human(last.stats.bytes)
                );
                if let Some(rules) = last.roots.first().and_then(|r| r.left_out.as_ref()) {
                    let left: Vec<String> = rules
                        .iter()
                        .map(|r| {
                            let what = r.path.clone().or_else(|| r.path_bytes.as_deref().map(|b| format!("bytes:{b}")));
                            format!(
                                "{}:{}",
                                r.kind,
                                r.id.clone()
                                    .or(what)
                                    .or_else(|| r.patterns.as_ref().map(|p| p.join(",")))
                                    .unwrap_or_default()
                            )
                        })
                        .collect();
                    println!("Left out: {}", left.join("  "));
                }
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xkyhold-lx-cli: {err}");
            ExitCode::FAILURE
        }
    }
}

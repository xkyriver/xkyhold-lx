//! The command line end to end, in a temporary home folder with a local
//! repository inside it (which must leave itself out of the backup).

use std::path::Path;
use std::process::{Command, Output};

fn command(home: &Path, args: &[&str]) -> Command {
    // The local backup lock; caches are always left out of backups.
    std::fs::create_dir_all(home.join(".cache")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_xkyhold-lx-cli"));
    command
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        // Settings, cache and log stay inside the temporary home.
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("XDG_STATE_HOME")
        .env("XDG_RUNTIME_DIR", home.join(".cache"))
        .env("XKYHOLD_LX_REPO", home.join("Backups/XkyHold/test"))
        .env("XKYHOLD_LX_PASSWORD", "correct horse battery staple");
    command
}

fn cli(home: &Path, args: &[&str]) -> Output {
    let out = command(home, args).output().unwrap();
    assert!(
        out.status.success(),
        "{args:?} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn init_backup_list_restore_check_forget() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    std::fs::create_dir_all(home.join("Documents")).unwrap();
    std::fs::create_dir_all(home.join(".config/app")).unwrap();
    std::fs::write(home.join("Documents/notes.txt"), b"hello").unwrap();
    std::fs::write(home.join(".config/app/settings"), b"dark=true").unwrap();
    std::os::unix::fs::symlink("Documents/notes.txt", home.join("notes")).unwrap();

    assert!(text(&cli(&home, &["init"])).contains("Recovery key"));
    let backed = text(&cli(&home, &["backup"]));
    assert!(backed.contains("3 files") || backed.contains("2 files"), "{backed}");

    let ls = text(&cli(&home, &["ls", "latest"]));
    assert!(ls.contains(".config") && ls.contains("notes -> Documents/notes.txt"), "{ls}");
    let inside = text(&cli(&home, &["ls", "latest", "Backups/XkyHold"]));
    assert!(inside.trim().is_empty(), "the repository leaves itself out:\n{inside}");

    cli(&home, &["restore", "latest", "--to", "restored"]);
    assert_eq!(std::fs::read(home.join("restored/.config/app/settings")).unwrap(), b"dark=true");
    assert_eq!(std::fs::read_link(home.join("restored/notes")).unwrap(), Path::new("Documents/notes.txt"));

    cli(&home, &["restore", "latest", "Documents/notes.txt", "--to", "one"]);
    assert_eq!(std::fs::read(home.join("one/notes.txt")).unwrap(), b"hello");

    assert!(text(&cli(&home, &["check", "--full"])).contains("complete"));
    assert!(text(&cli(&home, &["status"])).contains("Format 2"));
    assert!(text(&cli(&home, &["forget", "--keep-months", "3"])).contains("0 old backups removed"));

    // A restore may go outside the home folder, to a folder the user chose
    // (an external disk): here, next to the temporary home.
    let elsewhere = tmp.path().join("disk/restore");
    let out = Command::new(env!("CARGO_BIN_EXE_xkyhold-lx-cli"))
        .args(["restore", "latest", "Documents", "--to"])
        .arg(&elsewhere)
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("XDG_STATE_HOME")
        .env("XDG_RUNTIME_DIR", home.join(".cache"))
        .env("XKYHOLD_LX_REPO", home.join("Backups/XkyHold/test"))
        .env("XKYHOLD_LX_PASSWORD", "correct horse battery staple")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read(elsewhere.join("Documents/notes.txt")).unwrap(), b"hello");
}

/// Without --repo, the backup set up on this computer is used, with what
/// was chosen to leave out, and the last backup is recorded.
#[test]
fn uses_the_configured_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    std::fs::create_dir_all(home.join("Documents")).unwrap();
    std::fs::create_dir_all(home.join("Videos")).unwrap();
    std::fs::write(home.join("Documents/a.txt"), b"a").unwrap();
    std::fs::write(home.join("Videos/big.mkv"), b"vvvv").unwrap();
    let repo = tmp.path().join("disk/XkyHold");
    std::fs::create_dir_all(&repo).unwrap();
    let config = home.join(".config/xkyhold-lx/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        format!("[backup]\nkind = \"local\"\npath = \"{}\"\n\n[what]\nleave_out = [\"Videos\"]\n", repo.display()),
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_xkyhold-lx-cli"))
            .args(args)
            .env("HOME", &home)
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_STATE_HOME")
            .env("XDG_RUNTIME_DIR", tmp.path())
            .env_remove("XKYHOLD_LX_REPO")
            .env_remove("XKYHOLD_LX_DRIVE")
            .env("XKYHOLD_LX_PASSWORD", "correct horse battery staple")
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run(&["init"]);
    // a.txt and the settings file itself; Videos is left out.
    assert!(run(&["backup"]).contains("2 files"));
    assert!(!run(&["ls", "latest"]).contains("Videos"));
    assert!(std::fs::read_to_string(&config).unwrap().contains("[last_backup]"));
}

/// Makes `home/Backups/XkyHold/test` this home's configured backup, and
/// returns a way to run the command on it, expecting success or failure.
fn configured(home: &Path) -> impl Fn(&[&str], bool) -> String {
    let repo = home.join("Backups/XkyHold/test");
    cli(home, &["init"]);
    let config = std::fs::read_to_string(repo.join("config")).unwrap();
    let id = config.split("\"repoId\"").nth(1).unwrap().split('"').nth(1).unwrap().to_owned();
    let settings = home.join(".config/xkyhold-lx/config.toml");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(
        &settings,
        format!("repo_id = \"{id}\"\nkeep_months = 1\n[backup]\nkind = \"local\"\npath = \"{}\"\n", repo.display()),
    )
    .unwrap();
    let home = home.to_owned();
    move |args: &[&str], ok: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_xkyhold-lx-cli"))
            .args(args)
            .env("HOME", &home)
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_STATE_HOME")
            .env_remove("XKYHOLD_LX_REPO")
            .env("XDG_RUNTIME_DIR", home.join(".cache"))
            .env("XKYHOLD_LX_PASSWORD", "correct horse battery staple")
            .output()
            .unwrap();
        let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.success(), ok, "{args:?}:\n{all}");
        all
    }
}

fn packs(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() { packs(&e.path(), found) } else { found.push(e.path()) }
    }
}

/// A configured backup: checked after the first backup, repaired after a
/// check that failed, and warning about files that disappeared.
#[test]
fn checks_repairs_and_notices_missing_files() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let repo = home.join("Backups/XkyHold/test");
    std::fs::create_dir_all(home.join("Documents")).unwrap();
    for i in 0..150 {
        std::fs::write(home.join(format!("Documents/{i}")), format!("document {i}")).unwrap();
    }
    std::fs::write(home.join("keep"), vec![7u8; 5000]).unwrap();
    let run = configured(&home);
    let settings = home.join(".config/xkyhold-lx/config.toml");
    let saved = || std::fs::read_to_string(&settings).unwrap();

    let first = run(&["backup"], true);
    assert!(first.contains("Checked: the backup is complete"), "{first}");
    assert!(saved().contains("[last_check]"), "{}", saved());
    // Not again so soon.
    let second = run(&["backup"], true);
    assert!(!second.contains("Checked"), "{second}");

    // The disk loses every pack: the check says so, the next backup repairs.
    let mut lost = Vec::new();
    packs(&repo.join("packs"), &mut lost);
    assert!(!lost.is_empty());
    for pack in lost {
        std::fs::remove_file(pack).unwrap();
    }
    run(&["check"], false);
    let third = run(&["backup"], true);
    assert!(third.contains("repairing") && third.contains("Checked"), "{third}");
    run(&["restore", "latest", "Documents", "--to", home.join("back").to_str().unwrap()], true);
    assert_eq!(std::fs::read(home.join("back/Documents/7")).unwrap(), b"document 7");
    std::fs::remove_dir_all(home.join("back")).unwrap();

    // Older backups lost what changed since; the newest is whole, so a check
    // says so and there is nothing left to repair.
    run(&["check"], false);
    assert!(saved().contains("newest_ok = true"), "{}", saved());
    assert!(!run(&["backup"], true).contains("repairing"));

    // Documents is emptied: said once, and kept until the window is told.
    std::fs::remove_dir_all(home.join("Documents")).unwrap();
    let fourth = run(&["backup"], true);
    assert!(fourth.contains("Documents: 150 fewer files"), "{fourth}");
    let fifth = run(&["backup"], true);
    assert!(!fifth.contains("fewer files") && !fifth.contains("removing old"), "{fifth}");
    assert!(saved().contains("path = \"Documents\""), "{}", saved());
}

#[test]
fn repairs_a_damaged_pack() {
    for largest in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let repo = home.join("Backups/XkyHold/test");
        std::fs::create_dir_all(&home).unwrap();
        let run = configured(&home);
        // One pack is damaged. In the largest (file data) only a full check sees
        // it, and a quick one that goes well must not hide it; in the smallest
        // (folder lists) a quick check fails without knowing which pack it is.
        let mut seed = 1u32;
        let noise = |_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        std::fs::write(home.join("noise"), (0..300_000).map(noise).collect::<Vec<u8>>()).unwrap();
        run(&["backup"], true);
        let mut all = Vec::new();
        packs(&repo.join("packs"), &mut all);
        all.sort_by_key(|p| std::fs::metadata(p).unwrap().len());
        let pack = if largest { all.pop().unwrap() } else { all.remove(0) };
        let mut data = std::fs::read(&pack).unwrap();
        // In the noise, or in the first folder list.
        let hit = if largest { data.len() / 2 } else { 20 };
        data[hit] ^= 1;
        std::fs::write(&pack, data).unwrap();
        if largest {
            run(&["check", "--full"], false);
            run(&["check"], true);
        } else {
            std::fs::remove_dir_all(home.join(".cache/xkyhold-lx")).unwrap();
            run(&["check"], false);
        }
        let repaired = run(&["backup"], true);
        assert!(repaired.contains("repairing"), "{repaired}");
        assert!(!pack.exists(), "the damaged pack is out of the way");
        std::fs::remove_dir_all(home.join("back")).ok();
        run(&["restore", "latest", "noise", "--to", home.join("back").to_str().unwrap()], true);
        assert_eq!(std::fs::read(home.join("back/noise")).unwrap(), std::fs::read(home.join("noise")).unwrap());
        std::fs::remove_dir_all(home.join("back")).unwrap();
    }
}

/// A chosen folder that is gone is said, never passed over; with none left
/// there is no backup, and the old ones stay.
#[test]
fn a_chosen_folder_that_is_gone_is_said() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    for file in ["Documents/a", "Photos/b", "Real/in/c"] {
        std::fs::create_dir_all(home.join(file).parent().unwrap()).unwrap();
        std::fs::write(home.join(file), file).unwrap();
    }
    // Links are never followed, so nothing chosen through one is saved.
    std::os::unix::fs::symlink("Real", home.join("Link")).unwrap();
    cli(&home, &["init"]);
    let all = ["backup", "--only", "Documents", "--only", "Photos"];
    assert!(!text(&cli(&home, &all)).contains("not there"));

    std::fs::rename(home.join("Photos"), home.join("Pictures")).unwrap();
    let said = text(&cli(&home, &[&all[..], &["--only", "Link/in"]].concat()));
    assert!(said.contains("not there, so not saved: Photos") && said.contains("not saved: Link/in"), "{said}");
    assert!(!said.contains("not saved: Documents"), "{said}");
    assert!(text(&cli(&home, &["ls", "latest"])).contains("Documents"));

    let before = text(&cli(&home, &["snapshots"]));
    let out = command(&home, &["backup", "--only", "Photos", "--only", "Documents/a/x"]).output().unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && error.contains("none of the chosen folders can be saved"), "{error}");
    assert_eq!(text(&cli(&home, &["snapshots"])), before, "no empty backup");
}

/// Other disks inside home are left out unless ticked, but a chosen folder on
/// one is saved. Needs to mount a disk, in a namespace of its own: skipped
/// where the system does not let a normal user do it.
#[test]
fn a_chosen_folder_on_another_disk_is_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    for d in ["Documents", "Disk"] {
        std::fs::create_dir_all(home.join(d)).unwrap();
    }
    cli(&home, &["init"]);
    let run = |script: &str| {
        let base = command(&home, &[]);
        let mut unshare = Command::new("unshare");
        unshare.args(["-Um", "--map-current-user", "--keep-caps", "sh", "-ec", script]);
        for (k, v) in base.get_envs() {
            v.map(|v| unshare.env(k, v));
        }
        unshare.env("CLI", base.get_program()).current_dir(&home).output()
    };
    if !run("mount -t tmpfs t Disk").is_ok_and(|o| o.status.success()) {
        eprintln!("skipped: no mounts for a normal user here");
        return;
    }
    let out = run("mount -t tmpfs t Disk; mkdir Disk/Photos; echo x >Disk/Photos/beach; echo y >Disk/other
        $CLI backup --only Disk/Photos; $CLI ls latest Disk; $CLI ls latest Disk/Photos
        echo ---; $CLI backup; $CLI ls latest Disk")
    .unwrap();
    let said = text(&out);
    assert!(out.status.success(), "{said}{}", String::from_utf8_lossy(&out.stderr));
    let (chosen, whole) = said.split_once("---").unwrap();
    assert!(chosen.contains("beach") && !chosen.contains("other"), "{said}");
    assert!(!whole.contains("Photos") && whole.contains("1 other disks"), "{said}");
}

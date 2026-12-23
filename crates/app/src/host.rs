//! Starting the system's own programs (`notify-send`, `xdg-open`,
//! `systemctl`…) from inside an AppImage.
//!
//! The AppImage's start script points `LD_LIBRARY_PATH`, `XDG_DATA_DIRS` and
//! others into its mount, for the libraries it carries. The system's programs
//! inherit that and load those older libraries: `notify-send` then stops
//! with "symbol lookup error", and no reminder is shown. They get the
//! environment without anything that points into the mount.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::process::Command;

/// A command for a program that is not part of this app.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut cmd = Command::new(program);
    if let Some(mount) = std::env::var_os("APPDIR").filter(|m| !m.is_empty()) {
        cmd.env_clear().envs(clean(std::env::vars_os(), &mount));
    }
    cmd
}

/// The variables without the AppImage's own, and without the parts of the
/// others that lie in its mount.
fn clean(vars: impl Iterator<Item = (OsString, OsString)>, mount: &OsStr) -> Vec<(OsString, OsString)> {
    // GTK_THEME is set by the start script too, for the GTK it carries.
    const OWN: &[&str] = &["APPDIR", "APPIMAGE", "ARGV0", "OWD", "GTK_THEME"];
    let mount = mount.as_bytes();
    let inside = |value: &[u8]| value.windows(mount.len()).any(|w| w == mount);
    vars.filter(|(key, _)| !OWN.iter().any(|own| key == own))
        .filter_map(|(key, value)| {
            if !inside(value.as_bytes()) {
                return Some((key, value));
            }
            // A list such as PATH keeps its parts outside the mount.
            let kept: Vec<&[u8]> =
                value.as_bytes().split(|b| *b == b':').filter(|p| !p.is_empty() && !inside(p)).collect();
            (!kept.is_empty()).then(|| (key, OsString::from_vec(kept.join(&b':'))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_systems_programs_do_not_see_the_appimage() {
        let vars = [
            ("HOME", "/home/u"),
            ("APPDIR", "/tmp/.mount_x"),
            ("APPIMAGE", "/home/u/Apps/xkyhold-lx"),
            ("GTK_THEME", "Adwaita:dark"),
            ("LD_LIBRARY_PATH", "/tmp/.mount_x/usr/lib:/tmp/.mount_x/usr/lib/x86_64-linux-gnu"),
            ("PATH", "/tmp/.mount_x/usr/bin:/usr/local/bin:/usr/bin"),
            ("XDG_DATA_DIRS", "/tmp/.mount_x/usr/share:/usr/share:"),
            ("GIO_MODULE_DIR", "/tmp/.mount_x//usr/lib/gio/modules"),
            ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
        ];
        let vars = vars.iter().map(|(k, v)| (OsString::from(k), OsString::from(v)));
        let kept: Vec<(String, String)> = clean(vars, OsStr::new("/tmp/.mount_x"))
            .into_iter()
            .map(|(k, v)| (k.into_string().unwrap(), v.into_string().unwrap()))
            .collect();
        let want = [
            ("HOME", "/home/u"),
            ("PATH", "/usr/local/bin:/usr/bin"),
            ("XDG_DATA_DIRS", "/usr/share"),
            ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
        ];
        assert_eq!(kept, want.map(|(k, v)| (k.to_owned(), v.to_owned())));
    }
}

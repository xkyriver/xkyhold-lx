# Changelog

## Unreleased

- "What's new", in Settings, lists what each version brought, in English and
  Portuguese. After an update, XkyHold-lx says that there is
  something new, and shows only what you have not seen yet.
- "Sign out of Google" is at the bottom of Settings, in sight, when the backup
  is in Google Drive. It is still in the account menu.
- "About", in Settings, takes the place of "Version and updates". It also says
  who makes the app, and has the links that were at the bottom of the window.
  While setting up, the words at the bottom open it.
- Dates are DD/MM/YYYY with a 24-hour clock in both languages.
- With no internet connection, the words shown while something loads stop, and
  the window says why.
- "Open in Gmail", when reporting a problem, opens in the Google account of the
  backup. With a backup on a disk, or signed out, Google asks which account to
  use.
- The technical details of a problem report say whether there is a connection.
- At the bottom of the window, only the name xkyriver has the color of the app.

## 1.0.17 (2026-12-26)

- The top of the window shows the first letter of your Google account instead
  of the whole address, or a disk for a folder. The address is one click away,
  and on Home, next to the backup. When you are signed out, "Sign in" shows
  next to the letter.

## 1.0.16 (2026-12-26)

- The bottom of the window has the same links in XkyHold, XkyHold-lx and
  XkyHold-wd: report a problem, privacy, terms and source code.

## 1.0.15 (2026-12-26)

- "Report a problem", in Settings and at the bottom of the window, prepares an
  email that you send yourself, in Gmail or another email app. Its technical details can be read first and left
  out, and never have names of files, your account or your password.

## 1.0.14 (2026-12-26)

- The top of the window always shows the Google account your backup is in, or
  its folder. Clicking the account lets you sign out or move to another one.
- "Change account…" signs in to another Google account and opens a backup
  there, or starts a new one. Until that is done nothing changes, so you can
  stop halfway and stay with the account and the backup you have.
- Signing in again with an account other than the one your backup is in says
  so, instead of the backup seeming to be gone.

## 1.0.13 (2026-12-26)

- The app is ready sooner with a backup in Google Drive, and Home shows how
  your files are at once, while the backup is still opening.
- Restore shows the list of backups much sooner, and no longer asks Google
  Drive for the whole list again every 20 seconds. While it did, opening a
  folder could fail.
- When something takes a while to load, a spinner and turning words show that
  the app is working.
- The notice of a new version lists what is new, also in the versions you
  skipped, and says how important it is and why.

## 1.0.12 (2026-12-26)

- Home answers first: how your files are, when the last backup was and the
  button for a new one. Where the backup is, automatic backups and the check
  are lines below that open their page in Settings.
- What needs you is a short list on Home, each line with its explanation.
  When files are missing, "See that backup" opens the backup that has them.
- "Turn off the computer when the backup finishes" shows once a backup runs.
- Restore lists the backups by month, with the latest first. The number
  selected, where they go and the Restore button stay in sight, however long
  the folder is; hidden files are one click away.

## 1.0.11 (2026-12-26)

- Settings is now one short list, with what each thing is set to. What to
  save, checking the backup, where it is, the password and updates have a page
  of their own, and problems show in the list itself.
- "What to save" starts with the suggestions that take the most space; the
  others are one click away, and patterns and other disks are under
  "Advanced".
- Going from "Only some folders" to the whole home folder and back brings the
  chosen folders back, while the page is open.
- A choice made while the window was reading its state could show the old
  value for some seconds, and the next choice could then undo it.

## 1.0.10 (2026-12-25)

- "Keep both" could restore two files under the same new name, so that one of
  them was lost: when an earlier "(restored)" copy was in the backup too, or
  with very long names. Each now gets its own.

## 1.0.9 (2026-12-24)

- With "Only some folders", a chosen folder that was deleted, moved or renamed
  was passed over without a word. The app now says which ones are missing,
  and keeps the old backups that may still have them.
- When none of the chosen folders is there, no backup is made and the app
  says why. Before, it made an empty one.
- "What to save" stays on "Only some folders" when the last one is taken off,
  and says that the whole home folder is saved until you choose another.
- A chosen folder that another choice leaves out (a suggestion, a pattern or a
  cache mark) was not saved, without a word. The app now says so.
- A chosen folder on another disk inside the home folder is saved. Before, the
  backup went ahead without it.
- Patterns such as `Videos/`, `/Videos` and `~/Videos` work; they did nothing.
- The folder list shows other disks and cache folders as left out, and marks a
  folder when only part of it is saved.
- If the disk with the backup is unplugged while the app is open, the backup
  stops and says so. Before, it could make a new, useless folder in the same
  place and say it was done.
- The same when the backup's folder in Google Drive was moved to the trash
  while the app was open.
- The command line can create a backup in Google Drive again (`init`).
- Restoring goes on past a file it cannot restore, and names it. Before, the
  first one stopped everything.
- Damage to one stored file no longer costs the files next to it, and a
  damaged index or backup record no longer keeps the whole backup from
  opening. The next backup repairs what it can.
- The check notices stored files that were cut short, as an unplugged disk
  can leave them.
- The warning about missing files also counts files kept loose in a folder:
  emptying a photo folder could go unnoticed.
- Automatic backups no longer wait when the clock was ahead at the last one,
  say when the settings cannot be read, and do not repeat the same warning
  about damaged data every hour.
- A full disk, a read-only place and damaged settings have their own messages.

## 1.0.8 (2026-12-24)

- With "Only some folders", a chosen folder that had been left out of the
  whole home folder before was not saved, without a word. It is saved now.
- "What to save" no longer says "In the backup" for suggestions that the
  folders leave out, and shows what is left out inside a chosen folder.

## 1.0.7 (2026-12-24)

- Data that disappears from Google Drive while the app stays open is now
  noticed: the check reports it and the next backup sends it again.

## 1.0.6 (2026-12-24)

- "What to save" now has one rule: ticked goes into the backup, unticked
  stays out. The suggestions used to work the other way round. Your choices
  are the same.
- A summary shows everything that is left out, with the size of the
  suggestions, and the list of folders shows the ones a suggestion leaves
  out.
- Suggestions this computer has nothing for are folded away.
- Repairing a backup no longer forgets data that is also stored in a
  second place, as happens when two computers back up at the same time.

## 1.0.5 (2026-12-23)

- After a backup, once a month, XkyHold-lx checks that every part of the
  backup is there, and Home shows when it last did.
- When a check finds damaged or missing data, the next backup now really
  sends it again. Before, it could say all went well and still miss it.
- Home warns when a folder has far fewer files than in the backup before,
  and keeps old backups until you say it was you.
- Every three months it asks whether you still know your password. If you
  forgot it, you can set a new one while this computer opens the backup.
- "Keep backups" never removes the latest backup of a computer, even when
  several computers share one backup.
- A backup renamed or moved to the trash in Google Drive is reported as not
  found; an empty folder is no longer created in its place.
- New suggestion: caches of other apps (Slack, VS Code, Discord…).

## 1.0.4 (2026-12-23)

- When some files could not be read, Home now shows which ones. The list
  stays on your computer.
- Reminders and other notifications show again. In the AppImage they had
  stopped appearing since 1.0.2, on systems with newer libraries.
- A reminder that could not be shown is tried again the next hour, and no
  longer says "0 days ago".

## 1.0.3 (2026-11-26)

- New option: turn off the computer when the backup finishes. It applies to
  that backup only, works only if the backup goes well, and leaves a minute
  to cancel.
- The computer no longer goes to sleep during a backup, restore or check.
  Closing a laptop's lid still puts it to sleep.

## 1.0.2 (2026-11-15)

- XkyHold-lx now tells you when a new version is out: a notice on Home with
  Update, What's new and Not now, and an About card in Settings. It looks at
  most once a day, reading a public file on GitHub; you can turn this off.
- On the AppImage (also under AppMan), Update downloads the new version,
  checks its signature and puts it in place; then Restart now. On the .deb
  and .rpm it opens the release page.
- Releases are signed; nothing unsigned, and no older version, is installed.
- New suggestion: Maven build folders (`target` next to a `pom.xml`).
- The footer says "by xkyriver on xion".

Versions 1.0.0 and 1.0.1 do not look for updates: install 1.0.2 by hand once.

## 1.0.1 (2026-11-14)

- "Rust build folders" now leaves out a `target` folder only when a
  `Cargo.toml` sits next to it. Any other folder called `target`, such as a
  photo folder or a Maven build folder, is backed up. The size shown for the
  suggestion follows the same rule.

## 1.0.0 (2026-11-14)

First release of XkyHold-lx, the Linux app of [XkyHold](https://xkyhold.xkyriver.com):
encrypted backup of your home folder to your own Google Drive or to a folder
such as an external disk.

### What it does

- Backs up everything in your home folder: hidden files, settings, keys,
  permissions, modification times and symbolic links. Caches, the trash and
  the app's own files are always left out; you choose what else to leave out,
  with the size of each folder shown.
- Encrypts on your computer before anything is saved. Google Drive and the
  disk only see ciphertext; only your password or recovery key opens it.
- Sends only what changed after the first backup.
- Restores one file or everything, to a new folder, a disk or the original
  place (never overwriting silently).
- Reminds you when a backup is due, or backs up by itself with the window
  closed (a systemd user timer, opt-in).
- Checks a backup quickly or in full.
- Repository format 2 of XkyHold: backups made here can also be restored with
  XkyHold in a web browser, even on a phone.
- English and Portuguese (Portugal).

### Install

Packages for 64-bit Intel and AMD computers:

| File | For |
|---|---|
| `xkyhold-lx_1.0.0_amd64.AppImage` | Any distribution |
| `xkyhold-lx_1.0.0_amd64.deb` | Debian, Ubuntu, Mint |
| `xkyhold-lx-1.0.0-1.x86_64.rpm` | Fedora, openSUSE |

Instructions: <https://xkyhold.xkyriver.com/linux/>. `SHA256SUMS` lists the
checksum of each file.

A desktop keyring (GNOME Keyring or KWallet) is recommended: it keeps the
Google sign-in and, if you choose, the key of your backup. Automatic backups
need it. Without one, XkyHold-lx asks for your password each time and you sign
in to Google each time you open it.

### Before you uninstall

Open Settings and choose "Remove from this computer" first. Otherwise the
hourly timer stays behind in your user's systemd folder; it skips itself
while the program is missing, and wakes up again if you reinstall.

### Known limits

- Your home folder only: not a system backup, and it never runs as root.
- Work or school Google accounts may need the administrator to approve the
  app: <https://xkyhold.xkyriver.com/privacy.html#admins-lx>.
- The `.deb` and `.rpm` were checked for content but not yet installed on
  Debian or Fedora.

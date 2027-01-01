# XkyHold-lx

Encrypted backup of your Linux home folder to your own Google Drive or to a
local folder. The Linux member of the [XkyHold](https://xkyhold.xkyriver.com)
family: same encryption, same repository format and same look, without the
limits of a browser.

XkyHold-lx backs up everything inside `$HOME` — hidden files, `~/.config`,
`~/.ssh`, permissions, modification times and symbolic links — and restores
it to where it came from or to another folder. Backups are encrypted on your
computer before they leave it; nobody else, Google included, can read them.

**Download:** get the AppImage, `.deb` or `.rpm` from the
[releases](https://github.com/xkyriver/xkyhold-lx/releases); how to install:
<https://xkyhold.xkyriver.com/linux/>.

## Scope

- Only `$HOME` and what is inside it. XkyHold-lx refuses paths outside it,
  never follows symbolic links while backing up, and never runs as root. It
  is not a system backup.
- Linux only.
- Repositories written by XkyHold-lx can be restored in the XkyHold web app.

## Layout

| Path | What |
|---|---|
| `crates/app` | What the window and the command line share: settings, opening and running a backup, timer |
| `crates/cli` | `xkyhold-lx-cli` command line |
| `src-tauri` | `xkyhold-lx` window (Tauri 2) |
| `ui` | Interface (Svelte 5, Vite, TypeScript) |
| `packaging` | systemd user units, desktop entry, icons, metainfo |
| `docs` | Plan (`PLAN.md`, in Portuguese) |

The repository format is specified in `docs/FORMAT.md` of the XkyHold
repository. The engine that implements it (crypto, packs, snapshots, backup,
restore, check, destinations) is in
[xkyhold-engine](https://github.com/xkyriver/xkyhold-engine), shared with the
Windows app.

## Development

Requires Rust (version pinned in `rust-toolchain.toml`), Node 26 and the
WebKitGTK 4.1 development libraries.

```sh
npm install
npm run dev          # the window, with the UI hot-reloading
cargo test           # engine tests
```

## Versions

One version, `major.minor.patch`: minor for something new, patch for fixes.
Each has an entry in `CHANGELOG.md` (what waits for the next one is under
"Unreleased") and notes in Portuguese in `packaging/notes/`. What people
notice also goes in `ui/src/lib/news.ts`, in both languages: the app lists it
in Settings and says once that there is something new. `npm run check` checks
that they agree.

What differs from the conventions of the XKYRIVER apps, and why, is in
[docs/DECISIONS.md](docs/DECISIONS.md).

## License

AGPL-3.0-only. See `LICENSE`.

The picture of xkyriver (`ui/public/xkyriver.webp`) is not covered by this
license: all rights reserved.

"""Writes latest.json for a release (docs/UPDATES.md 4.1); run by scripts/release.

  python3 -I scripts/latest_json.py check <version>
  python3 -I scripts/latest_json.py write <version> <release folder>

The notes come from CHANGELOG.md and packaging/notes/<version>.pt-PT.md, and
how important each version is from packaging/notes/importance.json. Earlier
versions listed there go along, for whoever skipped them.
"""
import datetime
import json
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
REPO = "https://github.com/xkyriver/xkyhold-lx"
LEVELS = ("normal", "recommended", "important")
KEPT = 10


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read().strip()


def number(version):
    return tuple(int(n) for n in version.split("."))


def english(version):
    changelog = read(os.path.join(ROOT, "CHANGELOG.md"))
    found = re.search(rf"^## {re.escape(version)} .*?\n(.*?)(?=^## |\Z)", changelog, re.M | re.S)
    if not found or not found[1].strip():
        sys.exit(f"CHANGELOG.md has no section for {version}.")
    return found[1].strip()


def release(version, about):
    if about.get("importance") not in LEVELS:
        sys.exit(f"importance.json: {version} needs one of {', '.join(LEVELS)}.")
    why = about.get("why", {})
    if about["importance"] != "normal" and not (why.get("en") and why.get("pt-PT")):
        sys.exit(f'importance.json: {version} is {about["importance"]} but does not say why in both languages.')
    notes = {"en": english(version)}
    portuguese = os.path.join(ROOT, "packaging", "notes", f"{version}.pt-PT.md")
    if os.path.exists(portuguese):
        notes["pt-PT"] = read(portuguese)
    return {"version": version, "importance": about["importance"], "why": why, "notes": notes}


def releases(version):
    known = json.loads(read(os.path.join(ROOT, "packaging", "notes", "importance.json")))
    if version not in known:
        sys.exit(f"packaging/notes/importance.json does not say how important {version} is.")
    versions = sorted((v for v in known if number(v) <= number(version)), key=number, reverse=True)
    return [release(v, known[v]) for v in versions[:KEPT]]


def main():
    action, version = sys.argv[1:3]
    listed = releases(version)
    if action == "check":
        return
    out = sys.argv[3]
    packages = {
        "appimage-x86_64": f"xkyhold-lx_{version}_amd64.AppImage",
        "deb-amd64": f"xkyhold-lx_{version}_amd64.deb",
        "rpm-x86_64": f"xkyhold-lx-{version}-1.x86_64.rpm",
    }
    latest = {
        "version": version,
        "date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        # Versions up to 1.0.12 read only these notes.
        "notes": listed[0]["notes"],
        "releases": listed,
        "page": f"{REPO}/releases/tag/v{version}",
        "files": {
            kind: {
                "url": f"{REPO}/releases/download/v{version}/{name}",
                "size": os.path.getsize(os.path.join(out, name)),
                "signature": read(os.path.join(out, name + ".sig")),
            }
            for kind, name in packages.items()
        },
    }
    with open(os.path.join(out, "latest.json"), "w", encoding="utf-8") as f:
        json.dump(latest, f, indent=2, ensure_ascii=False)
        f.write("\n")


main()

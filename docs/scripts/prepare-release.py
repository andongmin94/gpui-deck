"""Set a new release version and move the changelog's Unreleased notes under it."""

import re
import subprocess
import sys
import tomllib
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLI_INSTALL = "cargo install gpui-deck-cli --version {} --locked"

# Every place that names the current release, with how often it appears there.
# Anything else, such as "Since 0.0.6" in the README, is history and stays.
PLACES = {
    "Cargo.toml": {'[workspace.package]\nversion = "{}"\n': 1},
    "Cargo.lock": {
        f'name = "{name}"\nversion = "{{}}"\n': 1
        for name in ("gpui-deck", "gpui-deck-cli", "gpui-deck-web-preview")
    },
    "crates/cli/Cargo.toml": {'gpui-deck = {{ version = "={}", path = "../base"': 1},
    "README.md": {
        "cargo add gpui-deck@{}\n": 1,
        CLI_INSTALL: 1,
        "The library and CLI share release version {}.": 1,
    },
    "docs/src/components/create/preset-dialogs.tsx": {CLI_INSTALL: 1},
}
for language in ("", ".ja", ".ko", ".zh"):
    PLACES[f"docs/content/docs/installation{language}.mdx"] = {
        '\ngpui-deck = "{}"\n': 1,
        CLI_INSTALL: 2,
    }
    for guide in ("blocks", "recipes"):
        PLACES[f"docs/content/docs/guides/{guide}{language}.mdx"] = {CLI_INSTALL: 1}


def read(path):
    return (ROOT / path).read_bytes().decode("utf-8").replace("\r\n", "\n")


def write(path, text):
    # Keep the line endings of the checkout.
    if b"\r\n" in (ROOT / path).read_bytes():
        text = text.replace("\n", "\r\n")
    (ROOT / path).write_bytes(text.encode("utf-8"))


def release_changelog(text, new):
    if f"\n## {new} " in text:
        raise SystemExit(f"CHANGELOG.md: already has a section for {new}")
    sections = re.findall(r"^## Unreleased\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if len(sections) != 1 or not sections[0].strip():
        raise SystemExit("CHANGELOG.md: expected one Unreleased section with notes")
    heading = "\n## Unreleased\n"
    return text.replace(heading, f"{heading}\n## {new} - {date.today().isoformat()}\n", 1)


def main():
    if len(sys.argv) != 2 or not re.fullmatch(r"\d+\.\d+\.\d+", sys.argv[1]):
        raise SystemExit("usage: prepare-release.py <major.minor.patch>")
    new = sys.argv[1]
    old = tomllib.loads(read("Cargo.toml"))["workspace"]["package"]["version"]
    if tuple(map(int, new.split("."))) <= tuple(map(int, old.split("."))):
        raise SystemExit(f"{new} must be newer than the current version {old}")

    # Check every place before writing any file.
    changed = {"CHANGELOG.md": release_changelog(read("CHANGELOG.md"), new)}
    for path, places in PLACES.items():
        text = read(path)
        for place, expected in places.items():
            current = place.format(old)
            if text.count(current) != expected:
                raise SystemExit(
                    f"{path}: expected {expected} of {current.strip()!r}, "
                    f"found {text.count(current)}"
                )
            text = text.replace(current, place.format(new))
        changed[path] = text
    for path, text in changed.items():
        write(path, text)
    print(f"Set {old} to {new} in {len(changed)} files")

    # Other packages' versions in lockfiles and past changelog entries may match.
    left = subprocess.run(
        ["git", "grep", "-nF", old, "--", ".", ":!*.lock", ":!*-lock.json", ":!CHANGELOG.md"],
        cwd=ROOT, stdout=subprocess.PIPE, check=False,
    ).stdout.decode("utf-8")
    if left:
        print(f"Still naming {old}; add new places to PLACES, leave history alone:\n{left}", end="")


if __name__ == "__main__":
    main()

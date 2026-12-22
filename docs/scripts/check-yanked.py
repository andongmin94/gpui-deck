"""Fail when Cargo.lock holds a crate version that was yanked from crates.io."""

import json
import threading
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPException, HTTPSConnection
from pathlib import Path

LOCK = Path(__file__).resolve().parents[2] / "Cargo.lock"
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"


connections = threading.local()


def index_path(name):
    # https://doc.rust-lang.org/cargo/reference/registry-index.html#index-files
    name = name.lower()
    if len(name) < 3:
        return f"/{len(name)}/{name}"
    if len(name) == 3:
        return f"/3/{name[0]}/{name}"
    return f"/{name[:2]}/{name[2:4]}/{name}"


def yanked_versions(name):
    # Each thread keeps one connection open for its share of the requests.
    if not hasattr(connections, "index"):
        connections.index = HTTPSConnection("index.crates.io", timeout=20)
    for attempt in range(3):
        try:
            connections.index.request(
                "GET", index_path(name), headers={"User-Agent": "check-yanked"}
            )
            response = connections.index.getresponse()
            body = response.read()
            if response.status != 200:
                raise HTTPException(f"{name}: index.crates.io returned {response.status}")
            return {entry["vers"]: entry["yanked"] for entry in map(json.loads, body.splitlines())}
        except (OSError, HTTPException):
            connections.index.close()
            if attempt == 2:
                raise
            time.sleep(2)


if __name__ == "__main__":
    packages = [
        (package["name"], package["version"])
        for package in tomllib.loads(LOCK.read_text(encoding="utf-8"))["package"]
        if package.get("source") == CRATES_IO
    ]
    if not packages:
        raise SystemExit("Cargo.lock has no crates.io packages")
    names = sorted({name for name, _ in packages})
    with ThreadPoolExecutor(8) as pool:
        yanked = dict(zip(names, pool.map(yanked_versions, names)))
    found = [f"{name} {version}" for name, version in packages if yanked[name][version]]
    if found:
        raise SystemExit(
            "Cargo.lock contains yanked crates; run cargo update for: " + ", ".join(found)
        )
    print(f"None of the {len(packages)} crates.io packages in Cargo.lock is yanked")

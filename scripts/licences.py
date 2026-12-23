#!/usr/bin/env python3
"""Licence lists for the About section (LH-NF-11): every crate linked into the app, from
`cargo metadata`, one file per platform in crates/appcore. Run after changing dependencies;
`--check` fails when a checked-in file is out of date (CI). Needs no Windows machine.

    scripts/licences.py [--check]
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = "kontra-app"
# File, target and features of each package Kontra ships as. The Windows package is built with
# ASIO (scripts/package-windows.sh).
PLATFORMS = [
    ("crates/appcore/licences.json", "x86_64-unknown-linux-gnu", []),
    ("crates/appcore/licences-windows.json", "x86_64-pc-windows-msvc", ["kontra-drivers/asio"]),
]


def linked_packages(meta):
    """Packages reachable from the app through normal (not build or dev) dependencies."""
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    packages = {p["id"]: p for p in meta["packages"]}
    start = next(p["id"] for p in meta["packages"] if p["name"] == APP)
    seen, todo = set(), [start]
    while todo:
        node = nodes[todo.pop()]
        for dep in node["deps"]:
            normal = any(k["kind"] is None for k in dep["dep_kinds"])
            if normal and dep["pkg"] not in seen:
                seen.add(dep["pkg"])
                todo.append(dep["pkg"])
    members = set(meta["workspace_members"])
    return [packages[i] for i in seen if i not in members]


def licence_list(target, features):
    """The crates linked for `target`: their number and the list as JSON."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
    if features:
        command += ["--features", ",".join(features)]
    meta = json.loads(subprocess.check_output(command, cwd=ROOT))
    crates = sorted(
        ({"name": p["name"], "version": p["version"], "license": p.get("license") or "?"}
         for p in linked_packages(meta)),
        key=lambda c: (c["name"], c["version"]))
    # One crate per line: readable diffs when a dependency changes.
    return len(crates), "[\n" + ",\n".join(json.dumps(c) for c in crates) + "\n]\n"


def main():
    for file, target, features in PLATFORMS:
        out = ROOT / file
        count, text = licence_list(target, features)
        if "--check" not in sys.argv:
            out.write_text(text)
            print(f"licences: {count} crates -> {file}")
            continue
        if not out.exists() or out.read_text() != text:
            sys.exit(f"{file} is out of date: run scripts/licences.py")
        print(f"licences: {count} crates, {file} up to date")


main()

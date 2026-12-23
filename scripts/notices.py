#!/usr/bin/env python3
"""Writes the copyright notices of everything inside our programs that others made:
    scripts/notices.py <out.txt> [--godot <file>] <dassie-client|dassie-server> [...]
The crates are the ones Cargo.lock names, for all systems we build for; their licence texts come from their own
packages. `--godot` adds a file made with `game -- --godot-notices <file>` in front. Fails when a crate has a
licence nobody has looked at yet. Dassie Bay's own licence is another matter: see the README.
"""
import json, os, re, subprocess, sys
from collections import OrderedDict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = ["x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl", "x86_64-pc-windows-msvc", "x86_64-pc-windows-gnu",
           "x86_64-apple-darwin", "aarch64-apple-darwin"]
# Licences that allow what we do with them as long as this file comes along.
FINE = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "0BSD", "Unlicense", "CC0-1.0", "BSL-1.0",
        "Unicode-3.0", "CDLA-Permissive-2.0", "MPL-2.0", "MIT-0"}
# By the owner of Dassie Bay themselves, who declares no licence for them: used by their leave, and nobody else's until they
# say so. Only from exactly there, so that nothing else of the same name slips through.
OWN = {"lilypad": "git+https://github.com/PNRxA/lilypad?"}
RULE = "=" * 100


def crates(programs):
    """Everything compiled into `programs`: normal dependencies of normal dependencies, on any target. Procedural
    macros and build scripts run while building and leave nothing of themselves behind."""
    found = {}
    for target in TARGETS:
        out = subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target], cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout
        meta = json.loads(out)
        packages = {p["id"]: p for p in meta["packages"]}
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        todo = [i for i, p in packages.items() if p["name"] in programs and p["source"] is None]
        if len(todo) != len(programs):
            sys.exit(f"no such program among {programs}")
        seen = set()
        while todo:
            i = todo.pop()
            p = packages[i]
            if i in seen or any("proc-macro" in t["kind"] for t in p["targets"]):
                continue
            seen.add(i)
            if p["source"] is not None:
                found[i] = p
            todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return sorted(found.values(), key=lambda p: (p["name"], p["version"]))


def acceptable(expression):
    """Is there a way through `A OR B AND C` using only FINE licences?"""
    e = expression.replace("/", " OR ")
    words = re.findall(r"\(|\)|[^\s()]+(?: WITH [^\s()]+)?", e)
    code = " ".join({"OR": "or", "AND": "and", "(": "(", ")": ")"}.get(w, str(w in FINE)) for w in words)
    if not re.fullmatch(r"(?:True|False|or|and|\(|\)|\s)+", code):
        return False
    return eval(code)  # only the words above


def own(p):
    return p["name"] in OWN and p["source"].startswith(OWN[p["name"]]) and not p["license"]


def texts(p):
    home = Path(p["manifest_path"]).parent
    names = [f for f in sorted(home.iterdir()) if f.is_file() and re.match(r"(?i)(un)?licen[cs]e|copying|copyright|notice", f.name) and f.suffix not in (".rs", ".html")]
    if p.get("license_file") and (home / p["license_file"]).is_file() and home / p["license_file"] not in names:
        names.append(home / p["license_file"])
    return [f.read_text(encoding="utf-8", errors="replace").replace("\r", "").strip("\n") for f in names]


def main():
    args = sys.argv[1:]
    godot = None
    if "--godot" in args:
        i = args.index("--godot")
        godot = Path(args[i + 1]).read_text(encoding="utf-8")
        del args[i:i + 2]
    if len(args) < 2:
        sys.exit(__doc__)
    out, programs = Path(args[0]), args[1:]
    used = crates(programs)
    ours = [p for p in used if own(p)]
    used = [p for p in used if not own(p)]
    bad = [f"{p['name']} {p['version']}: {p['license']}" for p in used if not acceptable(p["license"] or "?")]
    if bad:
        sys.exit("look at these licences, then add them to FINE in scripts/notices.py or drop the crate:\n  " + "\n  ".join(bad))
    by_text, bare = OrderedDict(), []
    for p in used:
        found = texts(p)
        if not found:
            bare.append(p)
        for t in found:
            # The same text up to line breaks is printed once.
            by_text.setdefault(" ".join(t.split()), (t, []))[1].append(f"{p['name']} {p['version']}")
    here = Path(__file__).resolve().parent / "licences"
    for p in bare:
        # Some packages forgot the file. The standard text of a licence they offer, with the names they give.
        choice = next((l for l in ("MIT", "Apache-2.0", "Zlib", "MPL-2.0") if re.search(rf"(?<![\w-]){re.escape(l)}(?![\w-])", p["license"])), None)
        if choice is None or not (here / f"{choice}.txt").is_file():
            sys.exit(f"{p['name']} {p['version']} ({p['license']}) carries no licence text; add scripts/licences/{choice}.txt")
        who = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in p["authors"]) or f"The {p['name']} developers"
        t = (here / f"{choice}.txt").read_text(encoding="utf-8").strip("\n").replace("<copyright holders>", who)
        by_text.setdefault(" ".join(t.split()), (t, []))[1].append(f"{p['name']} {p['version']}")

    o = ["Dassie Bay contains work by other people, who ask that these notices come with it. They cover that work only,", "not Dassie Bay itself.", ""]
    o += [RULE, "Rust crates", RULE, "", "The source of each, unchanged by us, is at the address given. Those under the Mozilla Public License 2.0 may be",
          "had there under the terms of that licence.", ""]
    for p in used:
        o.append(f"{p['name']} {p['version']}  ({p['license']})\n    https://crates.io/crates/{p['name']}/{p['version']}" + (f"  {p['repository']}" if p["repository"] else ""))
    for p in ours:
        at, rev = p["source"].removeprefix("git+").split("?")[0], p["source"].rsplit("#", 1)[1]
        o += ["", f"{p['name']} {p['version']}  (by the owner of Dassie Bay, who has declared no licence for it)\n    {at}/tree/{rev}"]
    o += ["", "The Rust standard library  (MIT OR Apache-2.0)\n    https://github.com/rust-lang/rust",
          "SQLite  (public domain)\n    https://sqlite.org/copyright.html"]
    if "dassie-server" in programs and "dassie-client" not in programs:
        o.append("musl libc, in the Linux server image  (MIT, copyright 2005-2020 Rich Felker, et al.)\n    https://musl.libc.org")
    for t, who in by_text.values():
        o += ["", RULE, "The licence of " + ", ".join(who) + ":", RULE, "", t]
    if godot:
        o += ["", godot.strip("\n")]
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(o) + "\n", encoding="utf-8", newline="\n")
    print(f"{out}: {len(used)} crates, {len(by_text)} texts" + (", Godot" if godot else ""), file=sys.stderr)


main()

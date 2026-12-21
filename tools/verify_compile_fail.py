#!/usr/bin/env python3
"""Verify that every `compile_fail,EXXXX` doctest fails for the right reason.

Stable rustdoc accepts any compile error for a `compile_fail` doctest and
ignores the error code. A doctest that fails for the wrong reason would
therefore pass, which Mr. Darcy regards as worse than failing. This script
compiles each block against the real crate and checks that the compiler
emits exactly the error code the block promises.

Usage: tools/verify_compile_fail.py [FILE ...]   (default: every .rs file in src/)
"""
import os, pathlib, re, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
FENCE = re.compile(r"^\s*//[/!]\s?```compile_fail,(E\d{4})\s*$")
END = re.compile(r"^\s*//[/!]\s?```\s*$")


def blocks(path):
    lines = path.read_text().splitlines()
    i = 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m:
            start, code, body = i + 1, m.group(1), []
            i += 1
            while not END.match(lines[i]):
                line = re.sub(r"^\s*//[/!] ?", "", lines[i])
                if line.startswith("# ") or line == "#":
                    line = line[2:]  # rustdoc hidden line
                body.append(line)
                i += 1
            yield start, code, "\n".join(body)
        i += 1


def main():
    files = [pathlib.Path(a) for a in sys.argv[1:]] or sorted((ROOT / "src").rglob("*.rs"))
    work = pathlib.Path(tempfile.mkdtemp(prefix="verify_cf_"))
    (work / "src").mkdir()
    (work / "examples").mkdir()
    (work / "Cargo.toml").write_text(
        '[package]\nname = "verify_cf"\nversion = "0.0.0"\nedition = "2024"\n'
        f'[dependencies]\npride_and_prejudice = {{ path = "{ROOT}" }}\n'
    )
    (work / "src/lib.rs").write_text("")
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target/verify_cf"))
    subprocess.run(["cargo", "build", "--quiet"], cwd=work, env=env, check=True)
    total = bad = 0
    for f in files:
        for line, code, body in blocks(f):
            total += 1
            if "fn main" not in body:
                body = "fn main() {\n" + body + "\n}\n"
            name = f"cf{total}"
            (work / f"examples/{name}.rs").write_text("#![allow(unused)]\n" + body)
            r = subprocess.run(["cargo", "build", "--quiet", "--example", name],
                               cwd=work, env=env, capture_output=True, text=True)
            got = sorted(set(re.findall(r"error\[(E\d{4})\]", r.stderr)))
            ok = r.returncode != 0 and got == [code]
            rel = f.relative_to(ROOT)
            print(f"{'ok  ' if ok else 'FAIL'} {rel}:{line}  expected {code}, got {got or ['(compiled)']}")
            if not ok:
                bad += 1
                print("     " + "\n     ".join(r.stderr.strip().splitlines()[:12]))
    shutil.rmtree(work)
    print(f"\n{total - bad}/{total} compile_fail doctests fail for the right reason")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()

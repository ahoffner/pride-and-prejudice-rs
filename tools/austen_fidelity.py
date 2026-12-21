#!/usr/bin/env python3
"""Austen Fidelity Index (AFI).

Measures how much of Austen's original 1813 implementation survives in each
rewritten chapter. Like any respectable migration, we preserve backwards
compatibility wherever possible.

Usage: tools/austen_fidelity.py [CHAPTER ...]     (default: all chapters)

Reports, per chapter:
  austen    % of the rewritten chapter that is Austen's words, in order
            (target: 70-90%; under 70 is fan fiction, over 90 is a no-op)
  retained  % of the original's words kept, in order (target: >= 80%)
  length    rewritten length as % of the original   (target: 95-140%)
"""
import difflib, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

def words(text):
    text = re.sub(r"^#.*$", "", text, flags=re.M)
    return re.findall(r"[A-Za-z0-9']+", text.replace("_", ""))

def score(n):
    orig = words((ROOT / f"tools/original/chapter_{n:02d}.txt").read_text().split("\n", 1)[1])
    new = words((ROOT / f"book/chapter_{n:02d}.md").read_text())
    sm = difflib.SequenceMatcher(None, orig, new, autojunk=False)
    kept = sum(b.size for b in sm.get_matching_blocks())
    return 100 * kept / len(new), 100 * kept / len(orig), 100 * len(new) / len(orig)

def main():
    chapters = [int(a) for a in sys.argv[1:]] or range(1, 62)
    bad = 0
    for n in chapters:
        a, r, l = score(n)
        flag = "" if (70 <= a <= 90 and r >= 80 and 95 <= l <= 140) else "  <-- out of range"
        if a == 100: flag = "  (not yet rewritten)"
        bad += bool(flag)
        print(f"chapter {n:2d}  austen {a:5.1f}%  retained {r:5.1f}%  length {l:5.1f}%{flag}")
    sys.exit(1 if bad else 0)

if __name__ == "__main__":
    main()

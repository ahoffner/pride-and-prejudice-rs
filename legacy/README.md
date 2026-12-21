# legacy/: the 1813 implementation

This is *Pride and Prejudice* 1.0.0 as originally implemented, in C, preserved
so that the rewrite has something honest to be benchmarked against. It prints
Austen's original text, unmodified, with the same command-line interface as
the rewrite:

```sh
make                                   # builds build/pride_and_prejudice
build/pride_and_prejudice              # the whole novel
build/pride_and_prejudice --chapter 34 # one chapter
build/pride_and_prejudice --toc        # table of contents (opening words; Austen gave no titles)
build/pride_and_prejudice --stats      # word count
make check                             # chapter 1 matches tools/original/chapter_01.txt
```

## How the text gets in

At build time, `gen_manuscript.sh` reads `../tools/original/chapter_NN.txt`
and writes `build/manuscript.h`: one NUL-terminated `unsigned char` array per
chapter, plus a length table. This is what `xxd -i` produces; we use `od`
because it is in POSIX and `xxd` is not always installed. Nothing is read
from disk at runtime, which matches the rewrite (which uses `include_str!`)
and keeps the benchmark fair.

## Known behaviour

It builds with one warning (`g_olive_branch` is unused). It has always built
with warnings.

It leaks. Under `valgrind --leak-check=full`:

| Path | Definitely lost |
|---|---|
| whole novel | 443,012 bytes in 34 blocks (every chapter that mentions Mr. Wickham) |
| `--chapter N` | the chapter (the `free` was commented out in 1797) |
| `--stats` | 128 bytes (the ledger, an heirloom) |
| `--toc` | nothing (the `free` was added in 1802; the household celebrated) |

There are no invalid reads or writes on any of these paths; valgrind reports
leaks only. The fixed-size buffers are fixed-size because Mr. Bennet's
grandfather did the arithmetic in 1771, and it has held.

Do not fix the leaks. They are part of the benchmark.

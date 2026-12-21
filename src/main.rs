//! `pride-and-prejudice`: read the novel at native speed.

use std::io::{self, Write};
use std::process::ExitCode;

use pride_and_prejudice::{chapter, run_all_scenes, word_count, CHAPTERS};

const USAGE: &str = "\
pride-and-prejudice 1.8.13
A memory-safe, blazingly fast rewrite of Pride and Prejudice (1813)

USAGE:
    pride-and-prejudice [OPTIONS]

OPTIONS:
    (none)           Print the complete novel to stdout
    --chapter <N>    Print a single chapter (1-61)
    --toc            Print the table of contents
    --scenes         Execute every scene and report plot holes
    --stats          Print word counts
    -h, --help       Print this help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => CHAPTERS.iter().try_for_each(|c| writeln!(out, "{}\n", c.text)),
        ["--chapter", n] => {
            match n.parse::<u8>().ok().and_then(chapter) {
                Some(c) => writeln!(out, "{}", c.text),
                None => {
                    eprintln!("error: no such chapter `{n}` (the novel has 61; Lydia has asked about a 62nd)");
                    return ExitCode::FAILURE;
                }
            }
        }
        ["--toc"] => CHAPTERS.iter().try_for_each(|c| {
            writeln!(
                out,
                "Vol. {:<3} Chapter {:>2}  {}",
                format!("{:?}", c.volume),
                c.number,
                c.title
            )
        }),
        ["--scenes"] => {
            let n = run_all_scenes();
            writeln!(out, "executed {n}/61 scenes: 0 plot holes, 0 undefined behaviour, 0 elopements without a borrow")
        }
        ["--stats"] => writeln!(out, "chapters: {}\nwords: {}", CHAPTERS.len(), word_count()),
        ["-h" | "--help"] => write!(out, "{USAGE}"),
        _ => {
            eprint!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match result.and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

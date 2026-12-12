//! esa CLI: translate one Erlang source file to SLA.
//! Mirrors Python translator/erl2sla.py emit() + main().
//!
//! The CLI never compiles: it only emits .sa and uses no cache. Per the
//! no-cache contract §4.2, receiving --no-cache is therefore a loud
//! refusal (rc=1, error line + usage), never silently ignored.
//!
//! The whole run executes on a dedicated big-stack thread (G11
//! Item 4): lowering evaluates main/0 on the calling thread too
//! (@test replay, static tails), and deep-recursion programs
//! (build(1000, []) is 1000 levels) overflow the default 8 MiB
//! main-thread stack — measured 2026-12-01 18:2x CST. The size is
//! esa-eval's EVAL_STACK_SIZE (8 GiB, shared with the trace
//! thread); if the thread cannot spawn, fall back to the inline
//! run (old behaviour).
use esa_ast::Refusal;
use esa_emit::EVAL_STACK_SIZE;
use esa_emit::Translator;
use esa_parser::parse_source;
use std::env;
use std::fs;
use std::process::exit;

#[derive(Clone, Copy)]
enum EntryMode {
    Ordinary,
    Count,
    Match,
    StdinLine,
}

fn emit(src_path: &str, out_path: &str, mode: EntryMode) -> Result<String, Refusal> {
    let src = fs::read_to_string(src_path)
        .map_err(|e| Refusal::new("4012", format!("cannot read {}: {}", src_path, e)))?;
    if matches!(mode, EntryMode::Match | EntryMode::StdinLine) {
        // The normal lexer simplifies some Erlang escapes. Do not let a
        // lossy escape turn a CLI flag or a search needle into different bytes.
        let mut bytes = src.bytes();
        while let Some(b) = bytes.next() {
            if b == b'\\' && !matches!(bytes.next(), Some(b'\\' | b'"')) {
                let opt = if matches!(mode, EntryMode::StdinLine) {
                    "--stdin-line-exit"
                } else {
                    "--argv-match-exit"
                };
                return Err(Refusal::new("4010", format!("{opt}: unsupported escape")));
            }
        }
    }
    let module = parse_source(&src)?;
    let basename = src_path.rsplit('/').next().unwrap_or(src_path);
    let text = if matches!(mode, EntryMode::StdinLine) {
        Translator::emit_stdin_line_exit(module, basename.to_string())?
    } else if matches!(mode, EntryMode::Match) {
        Translator::emit_argv_match_exit(module, basename.to_string())?
    } else if matches!(mode, EntryMode::Count) {
        Translator::emit_argc_exit(module, basename.to_string())?
    } else {
        let mut tr = Translator::new(module, basename.to_string())?;
        // Python emit() calls tr._infer() a second time; mirror it.
        tr.infer()?;
        tr.lower()?
    };
    fs::write(out_path, &text)
        .map_err(|e| Refusal::new("4012", format!("cannot write {}: {}", out_path, e)))?;
    Ok(text)
}

fn main() {
    let code = match std::thread::Builder::new()
        .stack_size(EVAL_STACK_SIZE)
        .spawn(real_main)
    {
        Ok(handle) => handle.join().unwrap_or(1),
        Err(_) => real_main(),
    };
    exit(code);
}

fn real_main() -> i32 {
    let argv: Vec<String> = env::args().collect();
    // No-cache contract §4.2: --no-cache only applies to commands that
    // compile; esa-cli only emits .sa and uses no cache. Refuse loudly
    // (rc=1) with the template wording, then print this command's help.
    // Checked before argv[1] is treated as a source file, so the flag is
    // refused in any position, never mistaken for a filename.
    if argv[1..].iter().any(|a| a == "--no-cache") {
        eprintln!("Error: --no-cache only applies to commands that compile; esa-cli only emits .sa and uses no cache");
        eprintln!("usage: esa <file.esa> [-o <file.sla>]");
        return 1;
    }
    if argv.len() < 2 {
        eprintln!("usage: esa <file.esa> [-o <file.sla>]");
        return 1;
    }
    let src = argv[1].clone();
    let mut out: Option<String> = None;
    let mut mode = EntryMode::Ordinary;
    let mut i = 2;
    while i < argv.len() {
        if argv[i] == "-o" && i + 1 < argv.len() {
            out = Some(argv[i + 1].clone());
            i += 2;
        } else if argv[i] == "--argc-exit" && matches!(mode, EntryMode::Ordinary) {
            mode = EntryMode::Count;
            i += 1;
        } else if argv[i] == "--argv-match-exit" && matches!(mode, EntryMode::Ordinary) {
            mode = EntryMode::Match;
            i += 1;
        } else if argv[i] == "--stdin-line-exit" && matches!(mode, EntryMode::Ordinary) {
            mode = EntryMode::StdinLine;
            i += 1;
        } else {
            eprintln!("unknown option {}", argv[i]);
            return 1;
        }
    }
    let out = match out {
        Some(o) => o,
        None => match src.rfind('.') {
            Some(pos) => format!("{}.sla", &src[..pos]),
            None => format!("{}.sla", src),
        },
    };
    match emit(&src, &out, mode) {
        Ok(_) => {
            println!("wrote {}", out);
            0
        }
        Err(r) => {
            eprintln!("[ERLSA-{}] {}", r.code, r.msg);
            2
        }
    }
}

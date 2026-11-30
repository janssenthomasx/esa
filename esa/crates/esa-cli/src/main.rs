//! esa CLI: translate one Erlang source file to SLA.
//! Mirrors Python translator/erl2sla.py emit() + main().
use esa_ast::Refusal;
use esa_emit::Translator;
use esa_parser::parse_source;
use std::env;
use std::fs;
use std::process::exit;

fn emit(src_path: &str, out_path: &str) -> Result<String, Refusal> {
    let src = fs::read_to_string(src_path)
        .map_err(|e| Refusal::new("4012", format!("cannot read {}: {}", src_path, e)))?;
    let module = parse_source(&src)?;
    let basename = src_path.rsplit('/').next().unwrap_or(src_path);
    let mut tr = Translator::new(module, basename.to_string())?;
    // Python emit() calls tr._infer() a second time; mirror it.
    tr.infer()?;
    let text = tr.lower()?;
    fs::write(out_path, &text)
        .map_err(|e| Refusal::new("4012", format!("cannot write {}: {}", out_path, e)))?;
    Ok(text)
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.len() < 2 {
        eprintln!("usage: esa <file.esa> [-o <file.sla>]");
        exit(1);
    }
    let src = argv[1].clone();
    let mut out: Option<String> = None;
    let mut i = 2;
    while i < argv.len() {
        if argv[i] == "-o" && i + 1 < argv.len() {
            out = Some(argv[i + 1].clone());
            i += 2;
        } else {
            eprintln!("unknown option {}", argv[i]);
            exit(1);
        }
    }
    let out = match out {
        Some(o) => o,
        None => match src.rfind('.') {
            Some(pos) => format!("{}.sla", &src[..pos]),
            None => format!("{}.sla", src),
        },
    };
    match emit(&src, &out) {
        Ok(_) => {
            println!("wrote {}", out);
        }
        Err(r) => {
            eprintln!("[ERLSA-{}] {}", r.code, r.msg);
            exit(2);
        }
    }
}

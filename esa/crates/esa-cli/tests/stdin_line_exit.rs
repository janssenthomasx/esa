//! Check admission and emission. Actual OTP/native stream comparisons
//! are recorded separately in harness/probes/sagrep-stdin.
use esa_emit::Translator;
use esa_parser::parse_source;

const LINE: &str = include_str!("../../../../harness/probes/sagrep-stdin/lineprobe.esa");

fn emit(text: &str) -> Result<String, esa_ast::Refusal> {
    Translator::emit_stdin_line_exit(parse_source(text)?, "lineprobe.esa".into())
}

#[test]
fn stdin_is_opt_in_and_borrowed() {
    let mut tr = Translator::new(parse_source(LINE).unwrap(), "lineprobe.esa".into()).unwrap();
    tr.infer().unwrap();
    assert_eq!(tr.lower().unwrap_err().code, "4010");
    let sla = emit(LINE).unwrap();
    assert_eq!(sla.matches("sla_io_stdin()").count(), 1);
    assert_eq!(sla.matches("sla_io_read(h, &byte, 1, &n)").count(), 1);
    for step in ["if rc != 0", "if n > 1", "if n == 0", "if count >= 64", "if previous != 13"] {
        assert!(sla.contains(step), "{step}");
    }
    for absent in ["@test", "sla_io_close", "sla_io_read_line", "sa_env_", "sa_fs_"] {
        assert!(!sla.contains(absent), "{absent}");
    }
}

#[test]
fn byte_literals_are_numbers_and_bound_variables_may_be_renamed() {
    let renamed = LINE.replace("Line", "Row").replace('B', "Code");
    assert_eq!(emit(&renamed).unwrap(), emit(LINE).unwrap());
    for key in ["A", "aba", "~{|}0123"] {
        let sla = emit(&LINE.replace("needle", key)).unwrap();
        let val = key.bytes().fold(0u64, |a, b| a * 256 + b as u64);
        assert!(sla.contains(&format!("let key: u64 = {val};")));
        assert!(sla.contains(&format!("let width: u64 = {};", key.len())));
    }
}

#[test]
fn line_limit_ascii_and_error_branches_are_not_implicit() {
    for (from, to) in [
        (" when erlang:length(Line) =< 64", ""),
        ("=< 64", "=< 65"),
        ("B > 0", "B >= 0"),
        ("B < 128", "B < 256"),
        ("andalso", "orelse"),
        ("B < 128", "Line < 128"),
        ("end, Line)", "end, \"constant\")"),
        ("eof -> erlang:halt(1)", "eof -> erlang:halt(0)"),
        ("{error, _} -> erlang:halt(2)", "{error, _} -> erlang:halt(1)"),
        ("false -> erlang:halt(2)", "false -> erlang:halt(1)"),
    ] {
        let s = LINE.replace(from, to);
        assert_ne!(s, LINE);
        assert_eq!(emit(&s).unwrap_err().code, "4010", "{from}");
    }
}

#[test]
fn reject_other_io_needles_and_effects() {
    for (from, to) in [
        ("io:get_line(\"\")", "io:get_line(\"> \")"),
        ("io:get_line(\"\")", "io:get_chars(\"\", 64)"),
        ("needle", ""),
        ("needle", "123456789"),
        ("needle", "é"),
        ("\"needle\"", "Line"),
        ("main() ->", "main() -> io:format(\"before\"),"),
        ("case string:str", "io:format(\"body\"), case string:str"),
        ("fun(B) ->", "fun(B) -> io:format(\"read\"),"),
        ("_ -> erlang:halt(0)", "_ when false -> erlang:halt(0)"),
    ] {
        let s = LINE.replace(from, to);
        assert_ne!(s, LINE);
        assert_eq!(emit(&s).unwrap_err().code, "4010", "{from}");
    }
}

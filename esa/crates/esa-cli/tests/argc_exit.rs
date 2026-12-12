//! Explicit count/exit profile only. Runtime verification uses the actual OTP
//! -extra command line and a normally compiled executable, not a mock argc.
use esa_emit::Translator;
use esa_parser::parse_source;
use std::fs;
use std::path::Path;

const BODY: &str =
    "case length(init:get_plain_arguments()) of 0 -> erlang:halt(2); _ -> erlang:halt(0) end";

fn source(body: &str) -> String {
    format!("-module(probe).\n-export([main/0]).\nmain() -> {body}.\n")
}

#[test]
fn count_profile_is_opt_in_and_does_not_synthesize_static_assertions() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../harness/probes/sagrep-argc");
    for name in ["sagrep_count", "sagrep_two", "sagrep_order"] {
        let text = fs::read_to_string(fixtures.join(format!("{name}.esa"))).unwrap();
        let ast = parse_source(&text).unwrap();
        let mut plain = Translator::new(ast.clone(), "probe.esa".into()).unwrap();
        plain.infer().unwrap();
        assert_eq!(plain.lower().unwrap_err().code, "4010");
        let output = Translator::emit_argc_exit(ast, "probe.esa".into()).unwrap();
        assert_eq!(output.matches("sa_env_argc()").count(), 1);
        let check = output.find("if argc == 0 { return 2; }").unwrap();
        assert!(check < output.find("let plain = argc - 1;").unwrap());
        for forbidden in ["@test", "sa_env_args_json", "sa_fs_", "sa_io_", "sa_process_"] {
            assert!(!output.contains(forbidden), "{name}: {forbidden}");
        }
    }
}

#[test]
fn only_complete_distinct_literal_count_cases_with_terminal_statuses() {
    let base = source(BODY);
    for (bad, why) in [
        (base.replace("0 ->", "64 ->"), "distinct counts"),
        (base.replace("0 ->", "0 -> erlang:halt(1); 0 ->"), "distinct counts"),
        (base.replace("0 ->", "_ ->"), "distinct counts"),
        (base.replace("_ ->", "1 ->"), "wildcard"),
        (base.replace("_ ->", "N ->"), "wildcard"),
        (base.replace("0 ->", "0 when true ->"), "unguarded"),
        (base.replace("halt(2)", "halt(3)"), "literal"),
        (base.replace("halt(2)", "halt(1 + 1)"), "literal"),
        (base.replace("erlang:halt(2)", "halt(2)"), "erlang:halt"),
        (base.replace("erlang:halt(2)", "io:format(\"x\"), erlang:halt(2)"), "erlang:halt"),
        (base.replace("length(init:get_plain_arguments())", "init:get_plain_arguments()"), "length"),
        (base.replace("init:get_plain_arguments()", "other:get_plain_arguments()"), "length"),
        (base.replace("init:get_plain_arguments()", "init:get_plain_arguments(1)"), "length"),
        (base.replace("main() ->", "main() -> io:format(\"x\"),"), "only main/0 expression"),
        (base.replace("end.", "end, ok."), "only main/0 expression"),
        (format!("{base}helper() -> erlang:halt(2)."), "without helpers"),
        (base.replace("-export", "-compile(export_all).\n-export"), "other attributes"),
    ] {
        let ast = parse_source(&bad).unwrap();
        let error = Translator::emit_argc_exit(ast, "probe.esa".into()).unwrap_err();
        assert_eq!(error.code, "4010", "{bad}");
        assert!(error.msg.contains(why), "{}: {bad}", error.msg);
    }
}

#[test]
fn count_case_limits_are_inclusive() {
    let mut arms = vec!["63 -> erlang:halt(2)".to_string()];
    for n in 0..7 {
        arms.push(format!("{n} -> erlang:halt({})", n % 3));
    }
    let count_case = |v: &[String]| {
        source(&format!("case length(init:get_plain_arguments()) of {}; _ -> erlang:halt(0) end", v.join("; ")))
    };
    for valid in [source(BODY), count_case(&arms)] {
        let ast = parse_source(&valid).unwrap();
        Translator::emit_argc_exit(ast, "probe.esa".into()).unwrap();
    }
    arms.push("8 -> erlang:halt(2)".into());
    let ast = parse_source(&count_case(&arms)).unwrap();
    let error = Translator::emit_argc_exit(ast, "probe.esa".into()).unwrap_err();
    assert!(error.msg.contains("1 to 8 exact counts"));
}

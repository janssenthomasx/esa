//! Checks the narrowed syntax and ownership surface. Real OTP and target
//! processes, not compiler-generated assertions, are the CLI oracle.
use esa_emit::Translator;
use esa_parser::parse_source;
use std::fs;
use std::path::Path;

const BODY: &str = r#"case init:get_plain_arguments() of
    [] -> erlang:halt(0); ["-F"] -> erlang:halt(1); _ -> erlang:halt(2) end"#;

fn source(body: &str) -> String {
    format!("-module(probe).\n-export([main/0]).\nmain() -> {body}.\n")
}

#[test]
fn opted_in_and_strictly_terminal() {
    let ast = parse_source(&source(BODY)).unwrap();
    let mut default = Translator::new(ast.clone(), "probe.esa".into()).unwrap();
    default.infer().unwrap();
    assert_eq!(default.lower().unwrap_err().code, "4010");
    assert_eq!(Translator::emit_argc_exit(ast.clone(), "probe.esa".into()).unwrap_err().code, "4010");
    let text = Translator::emit_argv_match_exit(ast, "probe.esa".into()).unwrap();
    assert!(text.contains("key0: [u8; 2] = [45, 70]"));
    assert!(!text.contains("-F"));
    for name in ["@test", "sa_io_", "sa_fs_", "sa_process_", "sa_env_vars_json"] {
        assert!(!text.contains(name), "{name}");
    }
}

#[test]
fn count_before_index_and_release_after_last_use() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../harness/probes/sagrep-argv");
    for name in ["sagrep_flags", "sagrep_text", "sagrep_token_bounds", "sagrep_one"] {
        let input = fs::read_to_string(dir.join(format!("{name}.esa"))).unwrap();
        let ast = parse_source(&input).unwrap();
        let text = Translator::emit_argv_match_exit(ast, "probe.esa".into()).unwrap();
        for call in ["sa_env_argc()", "sa_env_args_json()", "sa_env_buffer_free(buf)",
                     "sa_json_parse(", "sa_json_array_get(", "sa_json_free(child)",
                     "sa_json_free(doc)", "sa_json_string_ptr("] {
            assert_eq!(text.matches(call).count(), 1, "{name}: {call}");
        }
        for (a, b) in [
            ("if argc != 2", "sa_env_args_json()"),
            ("if count != 2", "sa_json_array_get("),
            ("= classify(child)", "sa_json_free(child)"),
            ("= inspect_doc(doc)", "sa_json_free(doc)"),
            ("= inspect_buf(buf)", "sa_env_buffer_free(buf)"),
        ] {
            assert!(text.find(a).unwrap() < text.find(b).unwrap());
        }
        assert_eq!(text.matches("match release").count(), 2);
    }
}

#[test]
fn requires_distinct_nonempty_ascii_literals_and_status_two_fallback() {
    let pattern = r#"["-F"]"#;
    let mut invalid = vec![
        BODY.replace("init:get_plain_arguments()", "init:get_arguments()"),
        BODY.replace("[] ->", "_ ->"),
        BODY.replace("_ -> erlang:halt(2)", "_ -> erlang:halt(0)"),
        BODY.replace("halt(1)", "halt(3)"),
        BODY.replace("halt(1)", "halt(0 + 1)"),
        BODY.replace("[] ->", "[] when true ->"),
        BODY.replace("_ ->", r#"["-F"] -> erlang:halt(1); _ ->"#),
        BODY.replace("erlang:halt(1)", "io:format(\"x\"), erlang:halt(1)"),
        format!("{BODY}, ok"),
        BODY.replace(pattern, &format!("[\"{}\"]", "x".repeat(33))),
    ];
    for other in [r#"[""]"#, r#"["é"]"#, r#"["x","y"]"#, r#"["a"|_]"#, "[X]", "[]"] {
        invalid.push(BODY.replace(pattern, other));
    }
    for bad in invalid {
        let ast = parse_source(&source(&bad)).unwrap();
        let e = Translator::emit_argv_match_exit(ast, "probe.esa".into()).unwrap_err();
        assert_eq!(e.code, "4010", "{bad}");
    }
}

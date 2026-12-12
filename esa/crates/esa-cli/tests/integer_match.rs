use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        loop {
            let dir = std::env::temp_dir().join(format!(
                "esa-int-match-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create scratch: {e}"),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn emit(case: &str) -> String {
    emit_fixture("integer-match", case)
}

fn fixture_path(suite: &str, case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../harness/probes")
        .join(suite)
        .join(format!("{case}.esa"))
}

fn emit_fixture(suite: &str, case: &str) -> String {
    let input = fixture_path(suite, case);
    let scratch = Scratch::new();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa"))
        .arg(input)
        .arg("-o")
        .arg(&out)
        .current_dir(&scratch.0)
        .output()
        .expect("run ESA");
    assert!(
        result.status.success(),
        "{case}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::read_to_string(out).expect("read emitted SLA")
}

fn main_body(text: &str) -> &str {
    let (_, after) = text.split_once("fn main() -> i32 {").unwrap();
    after.split_once("\n}").unwrap().0
}

#[test]
fn matching_literal_has_no_failure_check() {
    let sla = emit("q_match_equal");
    let body = main_body(&sla);
    assert!(body.contains("kept"));
    assert!(!body.contains("badmatch"));
}

#[test]
fn wrong_integer_or_float_does_not_fall_through_silently() {
    for case in ["q_match_fail", "q_match_float"] {
        let sla = emit(case);
        let body = main_body(&sla);
        let failure = body.find("panic(").expect("runtime failure path");
        let after = body.find("continued").expect("later statement emitted");
        assert!(failure < after);
    }
}

#[test]
fn runtime_rhs_is_checked_once_and_match_produces_its_value() {
    let sla = emit("q_match_once");
    let (_, checked) = sla.split_once("fn checked(").unwrap();
    let body = checked.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("amount(").count(), 1, "{body}");
    assert!(body.contains("!= 1 { panic("), "{body}");
    assert!(body.contains("return "), "{body}");
}

#[test]
fn repeated_binding_checks_match_without_overwriting_original() {
    let bad = emit_fixture("repeated-match", "q_rebind_bad");
    let body = main_body(&bad);
    assert!(body.contains("if 1 != 2 { panic("));
    assert!(body.contains("println(\"continued {}\", 1)"));
    let equal = emit_fixture("repeated-match", "q_rebind_exact");
    assert!(!main_body(&equal).contains("badmatch"));
}

#[test]
fn repeated_float_literals_check_exact_kind_and_sign() {
    for case in ["q_rebind_wrong_number_kind", "q_rebind_signed_zero"] {
        let sla = emit_fixture("repeated-match", case);
        assert!(main_body(&sla).contains("// badmatch"), "{case}");
        assert!(!sla.contains("@test"), "{case}: no positive replay after known failure");
    }
}

#[test]
fn repeated_dynamic_rhs_is_materialized_before_matching() {
    let sla = emit_fixture("repeated-match", "q_rebind_rhs_once");
    let (_, checked) = sla.split_once("fn checked(").unwrap();
    let body = checked.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("observe(").count(), 1, "{body}");
    assert!(body.find("observe(").unwrap() < body.find("// badmatch").unwrap());
}

fn literal_boolean_branches(body: &str) -> Vec<bool> {
    body.lines()
        .filter_map(|line| match line.trim() {
            "if true {" => Some(true),
            "if false {" => Some(false),
            _ => None,
        })
        .collect()
}

#[test]
fn array_storage_is_not_an_erlang_list_tag() {
    let binary = emit_fixture("binary-kind", "q_binary_bound_predicates");
    assert_eq!(
        literal_boolean_branches(main_body(&binary)),
        [true, false, false, true]
    );
    let converted = emit_fixture("binary-kind", "q_binary_conversion");
    assert_eq!(
        literal_boolean_branches(main_body(&converted)),
        [false, true]
    );
}

#[test]
fn bound_and_empty_binary_byte_sizes_are_supported() {
    let sla = emit_fixture("binary-kind", "q_binary_byte_size");
    assert!(main_body(&sla).contains("println(\"{} {}\", 2, 0);"));
}

#[test]
fn bound_nonprintable_binary_uses_binary_argument_slot() {
    let sla = emit_fixture("binary-kind", "q_binary_guard_order");
    let body = main_body(&sla);
    assert!(body.contains("classify(false,"));
    assert!(body.contains("classify(true,"));
    assert!(body.contains(", 255u8);"));
}

#[test]
fn dynamic_float_match_checks_numeric_value_then_signed_zero() {
    let sla = emit_fixture("repeated-float", "q_rebind_float_equal");
    assert!(sla.contains(r#"@import "sa_std/core/num/math.sai""#));
    let (_, checked) = sla.split_once("fn checked(").unwrap();
    let body = checked.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("observe(").count(), 1, "{body}");
    let rhs = body.find("observe(").unwrap();
    let compare = body.find("if a !=").unwrap();
    let zero_branch = body.find("else if a == 0.0").unwrap();
    let sign_check = body.find("sa_math_atan2(a, -1.0)").unwrap();
    assert!(rhs < compare && compare < zero_branch && zero_branch < sign_check);
    assert_eq!(body.matches("sa_math_atan2(").count(), 2, "{body}");
    assert!(sign_check < body.find("return ").unwrap());
}

#[test]
fn float_match_with_known_nonzero_operand_needs_no_math_contract() {
    let sla = emit_fixture("repeated-float", "q_rebind_float_nonzero_literal");
    assert!(sla.contains("if a != 2.5 { panic("));
    assert!(!sla.contains("sa_math_atan2"));
    assert!(!sla.contains("core/num/math.sai"));
}

#[test]
fn dynamic_float_match_does_not_call_a_shadowing_source_function() {
    let scratch = Scratch::new();
    let input = scratch.0.join("q_float_shadow.esa");
    fs::write(&input, r#"
-module(q_float_shadow).
-export([main/0]).
sa_math_atan2() -> 7.
checked(A, B) -> A = B.
main() -> checked(0.0, 0.0), sa_math_atan2().
"#).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_esa"))
        .arg(input)
        .arg("-o")
        .arg(scratch.0.join("case.sla"))
        .current_dir(&scratch.0)
        .output()
        .expect("run ESA");
    assert_eq!(result.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("[ERLSA-4012] source function sa_math_atan2 conflicts with exact float match"),
        "{:?}", result.stderr
    );
}

#[test]
fn format_arguments_finish_in_order_before_printing() {
    for (case, markers) in [
        ("q_format_direct", &["mark(1)", "mark(2)", "println(\"outer:"] as &[_]),
        ("q_format_late_prelude", &["mark(2)", "items(5)", "println(\"values:"]),
        ("q_format_nested", &["mark(1)", "mark(2)", "mark(3)", "mark(4)", "combine(", "println("]),
        ("q_fmt_atom_call", &["mark(3)", "announce()", "println("]),
        ("q_fmt_tuple_call", &["pair(8)", "println("]),
        ("q_format_folded_predicate", &["mark(1)", "mark(2)", "println("]),
        ("q_format_static_chars", &["label(65)", "label(66)", "label(67)", "text()", "println("]),
    ] {
        let sla = emit_fixture("format-order", case);
        let main = main_body(&sla);
        let mut previous = 0;
        for marker in markers {
            assert_eq!(main.matches(marker).count(), 1, "{case}: {main}");
            let position = main.find(marker).unwrap();
            assert!(previous <= position, "{case}: {main}");
            previous = position;
        }
    }
}

#[test]
fn format_reads_a_bound_scalar_without_repeating_its_call() {
    let sla = emit_fixture("format-order", "q_format_binding");
    let main = main_body(&sla);
    let first = main.find("mark(3)").unwrap();
    let between = main.find("println(\"between\")").unwrap();
    let second = main.find("mark(4)").unwrap();
    let outer = main.find("println(\"bound:").unwrap();
    assert!(first < between && between < second && second < outer, "{main}");
    assert_eq!(main.matches("mark(3)").count(), 1, "{main}");
    assert_eq!(main.matches("mark(4)").count(), 1, "{main}");
}

#[test]
fn format_does_not_start_before_a_failing_argument() {
    let sla = emit_fixture("format-order", "q_format_failed_arg");
    let main = main_body(&sla);
    let first = main.find("mark(1)").unwrap();
    let second = main.find("check(2)").unwrap();
    let outer = main.find("println(\"outer:").unwrap();
    assert!(first < second && second < outer, "{main}");
}

#[test]
fn write_format_uses_numeric_slots_for_known_charlists() {
    let sla = emit_fixture("format-write", "q_fmt_charlist_w");
    let main = main_body(&sla);
    assert!(main.contains("println(\"p=\\\"ab\\\"\");"), "{main}");
    assert!(main.contains("println(\"w=[{},{}]\""), "{main}");
    assert!(main.contains("println(\"s=ab\");"), "{main}");
}

#[test]
fn write_format_prepares_effectful_charlists_once_and_in_order() {
    let sla = emit_fixture("format-write", "q_fmt_charlist_write_effects");
    let main = main_body(&sla);
    let mut previous = 0;
    for marker in ["first()", "second()", "mark(69)", "mark(70)", "mark(71)", "println(\"outer"] {
        assert_eq!(main.matches(marker).count(), 1, "{main}");
        let position = main.find(marker).unwrap();
        assert!(previous <= position, "{main}");
        previous = position;
    }
}

#[test]
fn literal_and_bound_charlists_have_known_write_shape_in_local_functions() {
    let sla = emit_fixture("format-write", "q_fmt_charlist_in_fn");
    let (_, render) = sla.split_once("fn render(").unwrap();
    let body = render.split_once("\n}").unwrap().0;
    assert!(body.contains("println(\"inner [{},{}] [{}]\""), "{body}");
}

#[test]
fn write_format_keeps_numeric_charlists_inside_literal_tuples() {
    let sla = emit_fixture("format-write-tuple", "q_fmt_write_tuple_literals");
    let main = main_body(&sla);
    assert!(main.contains("println(\"p={tag,\\\"ab\\\",\\\"CD\\\"}\");"), "{main}");
    assert!(main.contains("println(\"w={tag,[{},{}],[{},{}]}\""), "{main}");
    assert!(main.contains("println(\"s=ab\");"), "{main}");
}

#[test]
fn write_format_keeps_effect_order_inside_literal_tuples() {
    let sla = emit_fixture("format-write-tuple", "q_fmt_write_tuple_effects");
    let main = main_body(&sla);
    let mut previous = 0;
    for marker in ["word()", "mark(67)", "mark(68)", "mark(3)", "println(\"outer:"] {
        assert_eq!(main.matches(marker).count(), 1, "{main}");
        let position = main.find(marker).unwrap();
        assert!(previous <= position, "{main}");
        previous = position;
    }
}

#[test]
fn a_closed_display_only_tuple_binding_preserves_each_print_style() {
    let sla = emit_fixture("format-write-bound-tuple", "q_fmt_write_bound_tuple");
    let main = main_body(&sla);
    assert!(main.contains("println(\"p={wrap,\\\"ab\\\"}\");"), "{main}");
    assert!(main.contains("println(\"w={wrap,[{},{}]}\""), "{main}");
}

#[test]
fn the_bound_tuple_display_does_not_add_an_unrequested_newline() {
    let sla = emit_fixture("format-write-bound-tuple", "q_fmt_exact_bound_no_newline");
    let main = main_body(&sla);
    assert!(main.contains("= format(\"{wrap,[{},{}]}\""), "{main}");
    assert!(main.contains("sa_print_bytes("), "{main}");
    assert!(!main.contains("println("), "{main}");
}

#[test]
fn a_display_only_tuple_does_not_repeat_effectful_format_operands() {
    let sla = emit_fixture("format-write-bound-tuple", "q_fmt_write_bound_tuple_no_nl_effects");
    let main = main_body(&sla);
    let mut previous = 0;
    for marker in ["mark(5)", "mark(6)", "format(\"outer:", "sa_print_bytes(", "println(\"|p="] {
        assert_eq!(main.matches(marker).count(), 1, "{main}");
        let position = main.find(marker).unwrap();
        assert!(previous <= position, "{main}");
        previous = position;
    }
}

#[test]
fn a_tuple_with_effectful_initialization_or_an_escape_still_needs_a_layout() {
    for case in ["q_fmt_write_bound_tuple_effect_rhs", "q_fmt_write_bound_tuple_escape"] {
        let input = fixture_path("format-write-bound-tuple-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa"))
            .arg(input)
            .arg("-o")
            .arg(&out)
            .current_dir(&scratch.0)
            .output()
            .expect("run ESA");
        assert_eq!(result.status.code(), Some(2), "{case}");
        assert_eq!(
            String::from_utf8_lossy(&result.stderr),
            "[ERLSA-4012] tuple literal without a target struct\n",
            "{case}"
        );
        assert!(!out.exists(), "{case}: emitted a partial tuple lowering");
    }
}

#[test]
fn a_literal_map_atom_result_keeps_its_tag_for_runtime_consumers() {
    let sla = emit_fixture("lists-map-literal", "q_lists_map_int_atom_branch");
    let main = main_body(&sla);
    assert!(main.contains("if true {\n        println(\"atom\");"), "{main}");
    assert!(main.contains("[1, 1, 1][0] == 1"), "{main}");
}

#[test]
fn literal_map_uses_each_result_type_in_the_existing_list_layout() {
    let uniform = emit_fixture("lists-map-literal", "q_lists_map_atom_int_capture");
    assert!(main_body(&uniform).contains("= [7, 7, 7];"), "{uniform}");
    let mixed = emit_fixture("lists-map-literal", "q_lists_map_atom_int_case_literal");
    let main = main_body(&mixed);
    assert!(main.contains("println(\"[{},two,{}]\""), "{main}");
    assert!(main.contains("println(\"atom-higher\");"), "{main}");
}

#[test]
fn unproven_map_shapes_and_flat_heterogeneous_equality_are_still_refused() {
    for (case, reason) in [
        ("q_lists_map_value_mix_original", "fun body return type depends on element value"),
        ("q_lists_map_atom_int_mix", "mixed result shapes for describe/1"),
        ("q_lists_map_atom_int_local", "lists:map/2 result type not supported"),
        ("q_lists_map_nonliteral_source", "case in expression position is only supported"),
        ("q_lists_map_hetero_exact_boundary", "equality comparison on lists not supported"),
    ] {
        let input = fixture_path("lists-map-literal-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa"))
            .arg(input)
            .arg("-o")
            .arg(&out)
            .current_dir(&scratch.0)
            .output()
            .expect("run ESA");
        assert_eq!(result.status.code(), Some(2), "{case}");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.starts_with("[ERLSA-4012] ") && stderr.contains(reason), "{case}: {stderr}");
        assert!(!out.exists(), "{case}: emitted a partial map lowering");
    }
}

#[test]
fn ordinary_exact_atom_and_boolean_matches_keep_the_success_path() {
    let sla = emit_fixture("atom-match", "q_atom_match_literal_ok");
    assert!(main_body(&sla).contains("println(\"kept\");"));
    assert!(!main_body(&sla).contains("badmatch"));
}

#[test]
fn mismatched_literal_atoms_and_booleans_stop_before_later_effects() {
    for case in [
        "q_atom_match_literal_fail", "q_bool_match_literal_fail",
        "q_atom_match_bool_class", "q_bool_match_atom_class",
    ] {
        let sla = emit_fixture("atom-match", case);
        let main = main_body(&sla);
        assert!(main.find("// badmatch").unwrap() < main.find("continued").unwrap(), "{main}");
        assert!(!sla.contains("@test"), "{case}: no positive replay after known failure");
    }
}

#[test]
fn dynamic_bool_rhs_is_run_once_before_check_and_return() {
    for case in ["q_bool_match_rhs_order", "q_bool_match_return"] {
        let sla = emit_fixture("atom-match", case);
        let (_, checked) = sla.split_once("fn checked(").unwrap();
        let body = checked.split_once("\n}").unwrap().0;
        assert_eq!(body.matches("observe(").count(), 1, "{body}");
        let effect = body.find("observe(").unwrap();
        let check = body.find("!= true { panic(").unwrap();
        assert!(effect < check && check < body.find("return ").unwrap(), "{body}");
    }
}

#[test]
fn a_wrong_numeric_rhs_class_does_not_discard_evaluation() {
    let sla = emit_fixture("atom-match", "q_atom_match_numeric_class");
    let main = main_body(&sla);
    assert_eq!(main.matches("observe()").count(), 1, "{main}");
    assert!(main.find("observe()").unwrap() < main.find("// badmatch").unwrap(), "{main}");
}

#[test]
fn an_unproven_runtime_atom_encoding_does_not_bypass_the_match() {
    for case in ["q_atom_match_dynamic_layout", "q_bool_match_encoded_rhs_boundary"] {
        let input = fixture_path("atom-match-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa"))
            .arg(input)
            .arg("-o")
            .arg(&out)
            .current_dir(&scratch.0)
            .output()
            .expect("run ESA");
        assert_eq!(result.status.code(), Some(2), "{case}");
        assert_eq!(
            String::from_utf8_lossy(&result.stderr),
            "[ERLSA-4012] atom literal match requires proven atom identity for RHS\n",
            "{case}",
        );
        assert!(!out.exists(), "{case}: must not emit an unchecked runtime atom match");
    }
}

#[test]
fn direct_closed_inline_tuple_write_omits_the_unrequested_newline() {
    let sla = emit_fixture("format-write-inline-exact", "q_fmt_inline_tuple_no_newline");
    let main = main_body(&sla);
    assert!(main.contains("= format(\"{wrap,[{},{}]}\""), "{main}");
    assert_eq!(main.matches("sa_print_bytes(").count(), 1, "{main}");
    assert!(!main.contains("println("), "{main}");

    let sla = emit_fixture("format-write-inline-exact", "q_fmt_inline_tuple_blank_fields");
    let main = main_body(&sla);
    assert!(main.contains("format(\"{}\", \"{}\")"), "{main}");
    assert_eq!(main.matches("sa_print_bytes(").count(), 2, "{main}");
    assert!(!main.contains("println("), "{main}");
}

#[test]
fn direct_literal_tuple_write_preserves_neighboring_newlines_and_effects() {
    let sla = emit_fixture("format-write-inline-exact", "q_fmt_inline_tuple_order");
    let main = main_body(&sla);
    let mut previous = 0;
    for marker in [
        "println(\"{ready,", "mark(5)", "println(\"before ", "= format(\"{wrap,[{},{}]}",
        "sa_print_bytes(", "mark(6)", "println(\"|after ",
    ] {
        assert_eq!(main.matches(marker).count(), 1, "{main}");
        let position = main.find(marker).unwrap();
        assert!(previous <= position, "{main}");
        previous = position;
    }
}

#[test]
fn inline_tuple_exact_output_does_not_reach_unproven_sites_or_shadowed_helpers() {
    let sla = emit_fixture("format-write-inline-boundaries", "q_fmt_inline_tuple_scope");
    let main = main_body(&sla);
    assert_eq!(main.matches("println(").count(), 3, "{main}");
    assert!(sla.contains("println(\"{{},[{},{}]}\""), "{sla}");
    assert!(!sla.contains("sa_print_bytes("), "{sla}");

    let sla = emit_fixture("format-write-inline-boundaries", "q_fmt_inline_tuple_shadowing");
    let main = main_body(&sla);
    assert!(main.contains("println(\"{wrap,[{},{}]}\""), "{main}");
    assert!(main.contains("sa_print_bytes(2)"), "{main}");
    assert!(!main.contains(".as_ptr()"), "{main}");
    assert!(!main.contains("= format(\"{wrap"), "{main}");
}

#[test]
fn bare_float_literals_enforce_exact_value_and_zero_sign() {
    for case in ["q_bare_float_literal_ok", "q_bare_float_literal_zero_same"] {
        let sla = emit_fixture("bare-float-match", case);
        assert!(!main_body(&sla).contains("badmatch"), "{case}: {sla}");
        assert!(!sla.contains("math.sai"), "{case}: {sla}");
    }
    for case in ["q_bare_float_literal_bad", "q_bare_float_literal_zero_other",
                 "q_bare_float_literal_atom", "q_bare_float_literal_bool"] {
        let sla = emit_fixture("bare-float-match", case);
        let main = main_body(&sla);
        assert!(main.find("println(\"before").unwrap() < main.find("// badmatch").unwrap(), "{main}");
        assert!(!sla.contains("math.sai"), "{case}: {sla}");
        assert!(!sla.contains("@test"), "{case}: no positive replay of a known mismatch");
    }
}

#[test]
fn bare_float_literal_does_not_discard_the_rhs_of_a_different_scalar_class() {
    let sla = emit_fixture("bare-float-match", "q_bare_float_literal_integer");
    let main = main_body(&sla);
    assert_eq!(main.matches("observe(1)").count(), 1, "{main}");
    let observe = main.find("observe(1)").unwrap();
    let check = main.find("// badmatch").unwrap();
    let later = main.find("continued").unwrap();
    assert!(observe < check && check < later, "{main}");
    assert!(!sla.contains("@test"), "coercion must not turn this into a positive replay");
}

#[test]
fn bare_float_literal_signed_zero_check_keeps_runtime_effects_once() {
    let sla = emit_fixture("bare-float-match", "q_bare_float_literal_once_bad");
    let main = main_body(&sla);
    assert_eq!(main.matches("observe(").count(), 2, "{main}");
    let middle = main.find("println(\"checked").unwrap();
    assert!(main[..middle].contains("observe(-0.0)") && main[..middle].contains("sa_math_atan2("), "{main}");
    assert!(main[middle..].contains("observe(0.0)") && main[middle..].contains("sa_math_atan2("), "{main}");
    assert!(!sla.contains("@test"), "opposite runtime zeros must not produce a positive replay");

    let sla = emit_fixture("bare-float-match", "q_bare_float_literal_once");
    let (_, checked) = sla.split_once("fn checked(").unwrap();
    let body = checked.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("observe(").count(), 1, "{body}");
    assert!(body.find("observe(").unwrap() < body.find("sa_math_atan2(").unwrap(), "{body}");
    assert!(body.find("sa_math_atan2(").unwrap() < body.find("return ").unwrap(), "{body}");
}

#[test]
fn integer_case_scrutinee_runs_once_in_statements_and_known_result_shapes() {
    for (case, call) in [
        ("q_case_scalar_stmt", "pick(2)"),
        ("q_case_scalar_list_value", "pick(2)"),
        ("q_case_scalar_value", "pick(7)"),
    ] {
        let sla = emit_fixture("case-scalar-scrutinee", case);
        let main = main_body(&sla);
        assert_eq!(main.matches(call).count(), 1, "{case}: {main}");
        let init = main.find(&format!("= {};", call)).unwrap();
        let dispatch = main.find("if ").unwrap();
        assert!(init < dispatch, "{case}: {main}");
    }
}

#[test]
fn integer_case_guard_and_body_share_the_same_return_position_scrutinee() {
    let sla = emit_fixture("case-scalar-scrutinee", "q_case_scalar_return");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let body = choose.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("pick(n)").count(), 1, "{body}");
    let init = body.lines().find(|line| line.contains("= pick(n);")).unwrap();
    let name = init.trim().strip_prefix("let ").unwrap().split_once(" =").unwrap().0;
    assert!(body.find(init).unwrap() < body.find("if ").unwrap(), "{body}");
    assert!(body.contains(&format!("if {} == 1", name)), "{body}");
    assert!(body.contains(&format!("else if ({} == 2)", name)), "{body}");
    assert!(body.contains(&format!("return ({} + 20)", name)), "{body}");
}

#[test]
fn integer_case_keeps_plain_values_and_literal_controls_in_place() {
    let sla = emit_fixture("case-scalar-scrutinee", "q_case_scalar_guard_control");
    let main = main_body(&sla);
    assert_eq!(main.matches("let ").count(), 1, "{main}");
    assert!(main.contains("= pick(4);"), "{main}");
    assert!(main.contains("if 1 == 1"), "{main}");
}

#[test]
fn bound_integer_case_pattern_checks_exact_sign_before_its_arm() {
    let sla = emit_fixture("case-bound-integer", "q_case_bound_int_stmt");
    let body = main_body(&sla);
    assert!(body.contains("if (-2 == -2)"), "{body}");
    let pattern = body.find("if (2 == -2)").unwrap();
    let wrong_arm = body.find("println(\"unexpected=").unwrap();
    let fallback = body.find("println(\"fallback=").unwrap();
    assert!(pattern < wrong_arm && wrong_arm < fallback, "{body}");
}

#[test]
fn bound_integer_case_reuses_one_evaluated_input_and_keeps_the_original_guard_binding() {
    let sla = emit_fixture("case-bound-integer", "q_case_bound_int_guard_value");
    let body = main_body(&sla);
    assert_eq!(body.matches("seen(5)").count(), 1, "{body}");
    let evaluated = body.lines().find(|line| line.contains("= seen(5);")).unwrap().trim();
    let actual = evaluated.strip_prefix("let ").unwrap().split_once(" =").unwrap().0;
    let bound_pattern = format!("if ({} == 3) && (3 < 9)", actual);
    let new_guard = format!("else if ({} == 5)", actual);
    assert!(body.find(evaluated).unwrap() < body.find(&bound_pattern).unwrap(), "{body}");
    assert!(body.find(&bound_pattern).unwrap() < body.find(&new_guard).unwrap(), "{body}");
}

#[test]
fn equal_prebound_case_can_fall_through_a_false_guard_without_rebinding() {
    let sla = emit_fixture("case-bound-integer", "q_case_bound_int_equal_guard");
    let body = main_body(&sla);
    let names: Vec<_> = body.lines().filter_map(|line| {
        if !line.contains("= seen(-2);") { return None; }
        line.trim().strip_prefix("let ").and_then(|line| line.split_once(" =")).map(|(name, _)| name)
    }).collect();
    assert_eq!(names.len(), 2, "{body}");
    let cond = format!("({} == {})", names[1], names[0]);
    assert!(body.contains(&format!("if {} && ({} > 0)", cond, names[0])), "{body}");
    assert!(body.contains(&format!("else if {} && ({} < 0)", cond, names[0])), "{body}");
}

#[test]
fn exact_guards_never_coerce_proven_unlike_numeric_classes() {
    for case in ["q_guard_exact_mixed_literals", "q_guard_exact_mixed_reverse"] {
        let sla = emit_fixture("guard-exact-mixed", case);
        let (_, same) = sla.split_once("fn same(").unwrap();
        let same = same.split_once("\n}").unwrap().0;
        let (_, different) = sla.split_once("fn different(").unwrap();
        let different = different.split_once("\n}").unwrap().0;
        assert!(same.contains("if false {"), "{case}: {same}");
        assert!(different.contains("if true {"), "{case}: {different}");
        assert!(!same.contains("as f64") && !different.contains("as f64"), "{sla}");
    }
}

#[test]
fn mixed_guard_distinguishes_exact_from_loose_in_the_same_case() {
    let sla = emit_fixture("guard-exact-mixed", "q_guard_exact_mixed_case");
    let body = main_body(&sla);
    assert_eq!(body.matches("seen(1)").count(), 1, "{body}");
    assert!(body.find("seen(1)").unwrap() < body.find("if false").unwrap(), "{body}");
    let later = body.find("else if").unwrap();
    assert!(body[later..].contains("as f64") && body[later..].contains("== 1.0"), "{body}");
}

#[test]
fn differently_typed_bound_guard_values_keep_evaluation_and_short_circuit_structure() {
    let sla = emit_fixture("guard-exact-mixed", "q_guard_exact_mixed_bound");
    let body = main_body(&sla);
    let mut last = 0;
    for marker in ["integer_value(6)", "float_value(6.0)", "integer_value(0)", "if (false ||", "else if (true &&"] {
        assert_eq!(body.matches(marker).count(), 1, "{body}");
        let index = body.find(marker).unwrap();
        assert!(last <= index, "{body}");
        last = index;
    }
}

#[test]
fn direct_fixed_tuple_element_reads_the_existing_integer_slot() {
    let sla = emit_fixture("ordinary-fixed-tuple-element", "q_fixed_tuple_element_settled");
    let body = main_body(&sla);
    let call = body.lines().find(|line| line.contains(" = observe(9);")).unwrap();
    let slot = call.trim().strip_prefix("let ").unwrap().split_once(" = ").unwrap().0;
    assert_eq!(body.matches("observe(9)").count(), 1, "{body}");
    assert!(body.contains(&format!("println(\"picked={{}}\", {slot});")), "{body}");
    assert!(!body.contains(".f0") && !body.contains(".f1"), "{body}");
}

#[test]
fn bounded_print_prefix_keeps_existing_callee_and_short_circuit_effects() {
    let sla = emit_fixture("ordinary-printed-bool-short", "q_short_bool_body_dynamic_case");
    let (_, function) = sla.split_once("fn tap(n: i64, v: i64) -> i64 {").unwrap();
    let function = function.split_once("\n}").unwrap().0;
    assert_eq!(function.trim(), "println(\"body={}\", n);\n    println(\"tail={}\", n);\n    return v;");
    let body = main_body(&sla);
    assert!(body.contains("println(\"after={},{}\"") && !body.contains("println(\"after=0,1\""));
    assert_eq!(body.matches("tap(").count(), 4);
    assert!(body.find("if (").unwrap() < body.find("tap(2,").unwrap());

    let historical = emit_fixture("ordinary-c02-scalar", "q_c02_short_circuit_effects");
    assert!(historical.contains("fn tap(n: i64, v: i64) -> i64 {\n    println(\"tap={}\", n);\n    return v;"));
}

#[test]
fn private_bool_short_circuit_reads_the_actual_scalar_return() {
    let sla = emit_fixture("ordinary-private-bool-short", "q_short_bool_pure_arg_effect");
    assert!(sla.contains("fn identity(_tag: i64, v: i64) -> i64 {\n    return v;"));
    let body = main_body(&sla);
    for n in 1..=8 {
        assert_eq!(body.matches(&format!("observe({n})")).count(), 1, "{body}");
    }
    assert!(body.contains("println(\"ordered={},{},{},{}\""), "{body}");
    assert!(body.find("if (").unwrap() < body.find("observe(2)").unwrap(), "{body}");

    let sla = emit_fixture("ordinary-private-bool-short", "q_short_bool_pure_prior_atom");
    let body = main_body(&sla);
    for (literal, operator) in [(2, "!="), (3, "==")] {
        let call = format!(" = identity({literal});");
        let line = body.lines().find(|line| line.contains(&call)).unwrap();
        let slot = line.trim().strip_prefix("let ").unwrap().split_once(" = ").unwrap().0;
        assert!(body.contains(&format!("({slot} {operator} {literal})")), "{body}");
    }
}

#[test]
fn generated_signed_integer_arithmetic_assertions_use_erlang_quotients_and_remainders() {
    let sla = emit_fixture("ordinary-c02-scalar", "q_c02_signed_arithmetic");
    let body = main_body(&sla);
    assert!(body.contains("(-7 / 3)") && body.contains("(-7 % 3)"), "{body}");
    let (_, assertions) = sla.split_once("@test ").unwrap();
    for expectation in ["(-7 / 3) != -2", "(-7 % 3) != -1", "(7 / -3) != -2", "(7 % -3) != 1"] {
        assert!(assertions.contains(expectation), "{assertions}");
    }
    assert!(!assertions.contains("(-7 / 3) != -3") && !assertions.contains("(-7 % 3) != 2"));
}

#[test]
fn private_case_guard_exact_parameter_classes_do_not_change_loose_numeric_comparison() {
    let sla = emit_fixture("ordinary-c02-scalar", "q_c02_integer_float_guards");
    for name in ["integer_side", "float_side"] {
        let (_, fn_rest) = sla.split_once(&format!("fn {name}(")).unwrap();
        let body = fn_rest.split_once("\n}").unwrap().0;
        assert!(body.contains("if false {") && body.contains("else if true &&"), "{body}");
        assert_eq!(body.matches("as f64").count(), 1, "{body}");
    }

    let sla = emit_fixture("ordinary-mixed-numeric-case-guards", "q_mixed_guard_wide_exact");
    assert!(!sla.contains("as f64"), "{sla}");
}

#[test]
fn mixed_exact_value_comparison_preserves_numeric_source_kinds() {
    let sla = emit_fixture("value-exact-mixed", "q_value_exact_mixed_literals");
    let body = main_body(&sla);
    assert!(body.contains("if false {") && body.contains("if true {"), "{body}");
    assert!(!body.contains("as f64"), "{body}");

    let sla = emit_fixture("value-exact-mixed", "q_value_exact_mixed_return");
    let (_, select) = sla.split_once("fn choose_number(").unwrap();
    assert!(select.split_once("\n}").unwrap().0.contains("if false {"), "{sla}");
}

#[test]
fn mixed_exact_value_comparison_reuses_operands_in_evaluation_order() {
    let sla = emit_fixture("value-exact-mixed", "q_value_exact_mixed_bound");
    let body = main_body(&sla);
    let mut last = 0;
    for marker in ["integer_value(6)", "float_value(6.0)", "if false", "if true"] {
        assert_eq!(body.matches(marker).count(), 1, "{body}");
        let index = body.find(marker).unwrap();
        assert!(last <= index, "{body}");
        last = index;
    }
}

#[test]
fn exact_value_result_does_not_hoist_a_short_circuit_rhs() {
    for (case, first, second, call1, call2) in [
        ("q_value_exact_mixed_short_skip", "if (false)", "if ((!true))", "right(1)", "right(2)"),
        ("q_value_exact_mixed_short_take", "if (true)", "if ((!false))", "right(3)", "right(4)"),
    ] {
        let sla = emit_fixture("value-exact-mixed", case);
        let body = main_body(&sla);
        let first_cond = body.find(first).unwrap();
        let second_cond = body.find(second).unwrap();
        assert_eq!(body.matches(call1).count(), 1, "{body}");
        assert_eq!(body.matches(call2).count(), 1, "{body}");
        let first_call = body.find(call1).unwrap();
        let second_call = body.find(call2).unwrap();
        assert!(first_cond < first_call && first_call < second_cond && second_cond < second_call,
                "{body}");
    }
}


#[test]
fn opposite_float_zero_literals_are_never_exact_in_values_or_guards() {
    let sla = emit_fixture("exact-signed-zero", "q_exact_zero_value");
    let body = main_body(&sla);
    assert_eq!(body.matches("if false {").count(), 2, "{body}");
    assert_eq!(body.matches("if true {").count(), 1, "{body}");
    let sla = emit_fixture("exact-signed-zero", "q_exact_zero_guard");
    let (_, equal) = sla.split_once("fn zero_equal(").unwrap();
    assert!(equal.split_once("\n}").unwrap().0.contains("if false {"), "{sla}");
    let (_, unequal) = sla.split_once("fn zero_unequal(").unwrap();
    assert!(unequal.split_once("\n}").unwrap().0.contains("if true {"), "{sla}");
}

#[test]
fn zero_sign_fix_preserves_loose_equality_and_deferred_effects() {
    let sla = emit_fixture("exact-signed-zero", "q_exact_zero_control");
    assert!(sla.contains("0.0 == -0.0") && sla.contains("0.0 != -0.0"), "{sla}");
    let sla = emit_fixture("exact-signed-zero", "q_exact_zero_short_circuit");
    let body = main_body(&sla);
    let mut previous = 0;
    for (condition, call) in [
        ("if (false)", "mark(1)"),
        ("if ((!true))", "mark(2)"),
        ("if (true)", "mark(3)"),
        ("if ((!false))", "mark(4)"),
    ] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
        let position = body[previous..].find(condition).unwrap() + previous;
        let call = body.find(call).unwrap();
        assert!(position < call, "{body}");
        previous = call;
    }
}


#[test]
fn private_select_uses_one_target_symbol_for_declaration_and_call() {
    let sla = emit_fixture("private-function-name", "q_private_select");
    assert!(sla.contains("fn __erlsa_private_select_0() -> i64"), "{sla}");
    assert!(!sla.contains("fn select("), "{sla}");
    assert!(sla.contains("fn main("), "{sla}");
    let body = main_body(&sla);
    assert_eq!(body.matches("__erlsa_private_select_0()").count(), 1, "{body}");
}

#[test]
fn private_select_leaves_source_functions_and_parameters_unshadowed() {
    let sla = emit_fixture("private-function-name", "q_private_select_collision");
    for decl in [
        "fn __erlsa_private_select_2() -> i64",
        "fn __erlsa_private_select_0() -> i64",
        "fn select_() -> i64",
        "fn retained(__erlsa_private_select_1: i64) -> i64",
    ] {
        assert!(sla.contains(decl), "{sla}");
    }
    let (_, retained) = sla.split_once("fn retained(").unwrap();
    let retained = retained.split_once("\n}").unwrap().0;
    assert!(retained.contains("__erlsa_private_select_2()"), "{retained}");
    let body = main_body(&sla);
    assert!(body.contains("retained(5)") && body.contains("select_()")
            && body.contains("__erlsa_private_select_0()"), "{body}");
}

#[test]
fn explicit_or_possible_indirect_exports_are_not_renamed() {
    for case in ["q_public_select_explicit", "q_public_select_export_all"] {
        let sla = emit_fixture("private-function-name-boundaries", case);
        assert!(sla.contains("fn select() -> i64"), "{case}: {sla}");
        assert!(main_body(&sla).contains("select()"), "{case}: {sla}");
        assert!(!sla.contains("__erlsa_private_select_"), "{case}: {sla}");
    }
}


#[test]
fn exact_stored_floats_read_signs_only_behind_both_runtime_zero_checks() {
    let sla = emit_fixture("exact-stored-zero", "q_exact_zero_bound_boundary");
    assert_eq!(sla.matches("@import \"sa_std/core/num/math.sai\"").count(), 1, "{sla}");
    let body = main_body(&sla);
    for call in ["float_value(0.0)", "float_value(-0.0)"] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
    }
    assert!(body.contains("((t1 == t2) && ((t1 != 0.0) || (sa_math_atan2(t1, -1.0) == sa_math_atan2(t2, -1.0))))"), "{body}");
    assert!(body.contains("((t2 != t1) || ((t2 == 0.0) && (t1 == 0.0) && (sa_math_atan2(t2, -1.0) != sa_math_atan2(t1, -1.0))))"), "{body}");
}

#[test]
fn stored_zero_guards_do_not_use_trace_signs_or_change_loose_comparisons() {
    let sla = emit_fixture("exact-stored-zero", "q_exact_stored_zero_scalar");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let body = choose.split_once("\n}").unwrap().0;
    assert!(body.contains("let t1 = identity(-0.0);") && body.contains("let t2 = identity(0.0);"), "{body}");
    assert!(body.contains("if ((t1 == t2) &&") && body.contains("else if ((t2 != t1) ||"), "{body}");
    let sla = emit_fixture("exact-stored-zero", "q_exact_stored_zero_control");
    let body = main_body(&sla);
    assert!(body.contains("(t1 == t3)") && body.contains("(t1 != t3)"), "{body}");
    assert!(!body.contains("sa_math_atan2(float_value"), "{body}");
}

#[test]
fn stored_zero_comparison_never_introduces_a_shadowed_math_import() {
    for case in ["q_exact_stored_zero_shadow", "q_exact_stored_zero_param"] {
        let sla = emit_fixture("exact-stored-zero", case);
        assert!(!sla.contains("sa_std/core/num/math.sai") && !sla.contains(", -1.0)"), "{sla}");
    }
}


#[test]
fn unary_plus_preserves_native_numeric_literals_and_monomorphic_parameter_slots() {
    let sla = emit_fixture("unary-plus", "q_unary_plus_parameter");
    assert!(sla.contains("fn keep_integer(n: i64) -> i64 {\n    return n;"), "{sla}");
    assert!(sla.contains("fn literal_float() -> f64 {\n    return -0.0;"), "{sla}");
    let sla = emit_fixture("unary-plus", "q_unary_plus_literals");
    let body = main_body(&sla);
    assert!(body.contains("if ((-0.0 == -0.0) && true)") && body.contains("if false {"), "{body}");
}

#[test]
fn checked_plus_retains_exact_comparison_and_single_evaluation() {
    let sla = emit_fixture("unary-plus", "q_unary_plus_exact_integer");
    let body = main_body(&sla);
    for call in ["integer_value(0)", "float_value(0.0)"] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
    }
    assert!(body.contains("if false {") && body.contains("if true {"), "{body}");
    let sla = emit_fixture("unary-plus", "q_unary_plus_effect");
    let body = main_body(&sla);
    for call in ["observe_int(5)", "observe_int(-8)", "observe_int(1)", "observe_int(2)"] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
    }
}

#[test]
fn unary_plus_refuses_nonnumeric_unproven_and_nonliteral_float_operands() {
    for case in ["q_unary_plus_atom", "q_unary_plus_boolean", "q_unary_plus_unproved_step", "q_unary_plus_exact"] {
        let input = fixture_path("unary-plus-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        let diagnostic = if case == "q_unary_plus_exact" {
            "nonliteral float unary plus is outside the proven subset"
        } else {
            "nonliteral unary plus requires a proven integer operand"
        };
        assert!(stderr.contains(diagnostic), "{case}: {stderr}");
        assert!(!out.exists(), "{case}: emitted SLA for unsupported unary plus");
    }
}


#[test]
fn closed_unary_plus_keeps_the_checked_integer_kind() {
    let sla = emit_fixture("unary-plus-checked", "q_unary_plus_unproved");
    let body = main_body(&sla);
    assert!(body.contains("6") && !body.contains("2 * 3"), "{body}");
    let sla = emit_fixture("unary-plus-checked", "q_unary_plus_closed");
    let body = main_body(&sla);
    assert!(body.contains("13") && body.contains("-6") && body.contains("if false {"), "{body}");
}

#[test]
fn neutral_unary_plus_keeps_the_lowered_typed_expression_and_order() {
    let sla = emit_fixture("unary-plus-checked", "q_unary_plus_raw_identity");
    assert!(sla.contains("return (0 + ((n - 0) * 1));") && sla.contains("if ((n + 0) > 0)"), "{sla}");
    let body = main_body(&sla);
    let mut prior = 0;
    for call in ["observe(-5)", "observe(8)", "observe(4)", "observe(-4)"] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
        let offset = body.find(call).unwrap();
        assert!(offset >= prior, "{body}");
        prior = offset;
    }
}


#[test]
fn closed_list_subtraction_uses_the_literal_layout_and_right_grouping() {
    let sla = emit_fixture("list-subtract", "q_list_subtract_occurrences");
    let body = main_body(&sla);
    assert!(body.contains("[2, 3, 1]") && body.contains("[3, -2, 0]"), "{body}");
    let sla = emit_fixture("list-subtract", "q_list_subtract_grouping");
    let body = main_body(&sla);
    for surviving in ["[1, 2, 1]", "[2]", "[1, 2]"] {
        assert!(body.contains(surviving), "{body}");
    }
}

#[test]
fn folded_list_subtraction_preserves_zero_length_and_existing_argument_padding() {
    let sla = emit_fixture("list-subtract", "q_list_subtract_empty");
    assert!(main_body(&sla).contains("[0; 0]"), "{sla}");
    let sla = emit_fixture("list-subtract", "q_list_subtract_argument");
    let body = main_body(&sla);
    for call in ["consume([1, 3], 2)", "consume([1, 0], 1)", "consume([0, 0], 0)"] {
        assert!(body.contains(call), "{body}");
    }
}

#[test]
fn unproved_list_subtraction_never_reaches_target_or_static_formatting() {
    for (suite, cases) in [
        ("list-subtract-boundaries", [
            "q_list_subtract_mixed_text", "q_list_subtract_variable", "q_list_subtract_effectful",
            "q_list_subtract_wide",
        ]),
        ("list-subtract-concat-boundaries", [
            "q_list_subtract_concat_mixed", "q_list_subtract_concat_variable", "q_list_subtract_concat_effect",
            "q_list_subtract_concat_wide",
        ]),
    ] {
        for case in cases {
            let input = fixture_path(suite, case);
            let scratch = Scratch::new();
            let out = scratch.0.join("case.sla");
            let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
                .current_dir(&scratch.0).output().expect("run ESA");
            let stderr = String::from_utf8_lossy(&result.stderr);
            assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
            assert!(stderr.contains("-- requires bounded proper integer literal lists"), "{case}: {stderr}");
            assert!(!out.exists(), "{case}: emitted SLA for unsupported subtraction");
        }
    }
}


#[test]
fn subtraction_proves_closed_concat_on_either_side_and_preserves_grouping() {
    let left = emit_fixture("list-subtract-concat", "q_list_subtract_concat_left");
    let body = main_body(&left);
    assert!(body.contains("[2]") && body.contains("[2, 3, 1]"), "{body}");
    let right = emit_fixture("list-subtract-concat", "q_list_subtract_concat_right");
    let body = main_body(&right);
    assert!(body.contains("[1]") && body.contains("[2, 1, 2]") && body.contains("[0; 0]"), "{body}");
}

#[test]
fn nested_closed_list_operands_use_the_existing_typed_literal_paths() {
    let sla = emit_fixture("list-subtract-concat", "q_list_subtract_concat_nested");
    let body = main_body(&sla);
    for fragment in ["[3, 2]", "[-1]", "sum([1, 3], 2)", "sum([0, 0], 0)"] {
        assert!(body.contains(fragment), "{body}");
    }
}


#[test]
fn strict_boolean_commits_both_operands_in_source_order_before_branching() {
    for case in ["q_strict_boolean_inline", "q_strict_boolean_prelude"] {
        let sla = emit_fixture("strict-boolean", case);
        let body = main_body(&sla);
        let position = |n| {
            let call = format!("observe({n})");
            assert_eq!(body.matches(&call).count(), 1, "{case}: {body}");
            body.find(&call).unwrap()
        };
        let and_branch = body.find(" && ").unwrap();
        let or_branch = body.find(" || ").unwrap();
        assert!(position(1) < position(2) && position(2) < and_branch,
                "{case}: {body}");
        assert!(position(3) < position(4) && position(4) < or_branch,
                "{case}: {body}");
        assert_eq!(body.matches(": bool =").count(), 4, "{case}: {body}");
    }
}

#[test]
fn strict_boolean_rejects_non_boolean_results_before_emitting_target() {
    for case in [
        "q_strict_boolean_integer", "q_strict_boolean_atom",
        "q_strict_boolean_unknown", "q_strict_boolean_list",
    ] {
        let input = fixture_path("strict-boolean-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains("strict Boolean operator requires proven Boolean operands"), "{case}: {stderr}");
        assert!(!out.exists(), "{case}: produced target for an unsupported operand");
    }
}


#[test]
fn strict_boolean_value_lowering_does_not_emit_statements_into_guards() {
    let sla = emit_fixture("strict-boolean", "q_strict_boolean_guard_control");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let body = choose.split_once("\n}").unwrap().0;
    assert!(body.contains("&&") && body.contains("== true"), "{body}");
    assert!(!body.contains(": bool ="), "{body}");
}

#[test]
fn xor_stores_each_proven_boolean_once_before_its_inequality() {
    let sla = emit_fixture("strict-xor", "q_strict_xor_effects");
    let body = main_body(&sla);
    let calls: Vec<_> = (1..=4).map(|n| {
        let call = format!("observe({n})");
        assert_eq!(body.matches(&call).count(), 1, "{body}");
        body.find(&call).unwrap()
    }).collect();
    let compares: Vec<_> = body.match_indices(" != ").map(|(index, _)| index).collect();
    assert_eq!(compares.len(), 2, "{body}");
    assert!(calls[0] < calls[1] && calls[1] < compares[0], "{body}");
    assert!(compares[0] < calls[2] && calls[2] < calls[3] && calls[3] < compares[1], "{body}");
    assert_eq!(body.matches(": bool =").count(), 4, "{body}");

    let helper = emit_fixture("strict-xor", "q_strict_xor_helper_branch");
    let (_, pick) = helper.split_once("fn pick(").unwrap();
    let pick = pick.split_once("\n}").unwrap().0;
    assert_eq!(pick.matches(": bool =").count(), 2, "{pick}");
    assert_eq!(pick.matches("flag(a)").count(), 1, "{pick}");
    assert_eq!(pick.matches("flag(b)").count(), 1, "{pick}");
    assert!(pick.find("flag(a)").unwrap() < pick.find("flag(b)").unwrap());
    assert!(pick.find("flag(b)").unwrap() < pick.find(" != ").unwrap());
}

#[test]
fn xor_refuses_unproved_truthiness_and_unsupported_syntax() {
    for (case, expected) in [
        ("q_strict_xor_integer", "strict Boolean operator requires proven Boolean operands"),
        ("q_strict_xor_helper", "strict Boolean operator requires proven Boolean operands"),
        ("q_strict_xor_uncertain", "strict Boolean operator requires proven Boolean operands"),
        ("q_strict_xor_guard", "xor requires an ordinary Boolean value position"),
    ] {
        let input = fixture_path("strict-xor-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(expected), "{case}: {stderr}");
        assert!(!out.exists(), "{case}: emitted SLA for unsupported xor");
    }
}

#[test]
fn mixed_strict_boolean_does_not_skip_or_repeat_native_calls() {
    let sla = emit_fixture("mixed-strict-boolean", "q_strict_mixed_effects");
    let body = main_body(&sla);
    let locations: Vec<_> = [3, 4, 5, 6, 7, 1].into_iter().map(|n| {
        let call = format!("flag({n})");
        assert_eq!(body.matches(&call).count(), 1, "{body}");
        body.find(&call).unwrap()
    }).collect();
    assert!(locations.windows(2).all(|pair| pair[0] < pair[1]), "{body}");
    assert_eq!(body.matches(" || ").count(), 1, "{body}");
    assert_eq!(body.matches(" && ").count(), 1, "{body}");
    assert_eq!(body.matches(" != ").count(), 2, "{body}");
    assert!(body.contains("additive=false") && body.contains("strong-and=true"), "{body}");
}

#[test]
fn mixed_boolean_keeps_guard_comparison_and_type_proof_boundaries() {
    for (case, needle) in [
        ("q_strict_mixed_guard", "parenthesize xor when mixing it with and/or"),
        ("q_strict_mixed_comparison", "parenthesize xor when mixing it with and/or"),
        ("q_strict_mixed_nonbool_short", "parenthesize xor when mixing it with and/or"),
        ("q_strict_mixed_nonboolean", "strict Boolean operator requires proven Boolean operands"),
    ] {
        let input = fixture_path("mixed-strict-boolean-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn proper_integer_cons_uses_the_same_typed_length_and_padding_as_flat_literals() {
    let sla = emit_fixture("closed-integer-cons", "q_closed_integer_cons_consumers");
    let body = main_body(&sla);
    for literal in ["total([2, 3, 1], 3)", "total([4, 0, 0], 1)"] {
        assert!(body.contains(literal), "{body}");
    }
    let sla = emit_fixture("closed-integer-cons", "q_closed_integer_cons_diff");
    let body = main_body(&sla);
    assert!(body.contains("[2, 3, 1]") && body.contains("text=BAC")
        && body.contains("[0; 0]"), "{body}");
}

#[test]
fn explicit_cons_does_not_widen_unknown_tails_or_literal_proof_limits() {
    for (case, needle) in [
        ("q_closed_integer_cons_unproved", "-- requires bounded proper integer literal lists"),
        ("q_closed_integer_cons_concat_tail", "-- requires bounded proper integer literal lists"),
        ("q_closed_integer_cons_over_bound", "type conflict I64 vs List"),
    ] {
        let input = fixture_path("closed-integer-cons-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn ordinary_if_keeps_ordered_guard_clauses_without_an_implicit_panic() {
    let sla = emit_fixture("guarded-if", "q_guarded_if_return");
    let (_, rest) = sla.split_once("fn choose(").unwrap();
    let function = rest.split_once("\n}").unwrap().0;
    let first = function.find("(n >= 2) && (n < 5)").unwrap();
    let second = function.find("(n >= 0)").unwrap();
    assert!(first < second && function.contains("else"), "{function}");
    assert!(!function.contains("panic("), "{function}");
}

#[test]
fn ordinary_if_refuses_nonproven_guards_or_value_carriers() {
    for (case, needle) in [
        ("q_guarded_if_missing_default", "final true fallback"),
        ("q_guarded_if_arithmetic_guard", "simple integer comparisons"),
        ("q_guarded_if_atom_result", "integer literal or proven local result"),
        ("q_guarded_if_float_input", "proven integer operands"),
    ] {
        let input = fixture_path("guarded-if-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn if_reads_a_proved_integer_local_after_only_its_branch_prefix() {
    let sla = emit_fixture("if-local-result", "q_if_local_return");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    assert!(choose.contains("return n;") && !choose.contains(" as "), "{choose}");
    let sla = emit_fixture("if-local-result", "q_if_local_bound_effect");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    let otherwise = choose.find("else").unwrap();
    assert!(choose.find("observe(31)").unwrap() < otherwise);
    assert!(choose.find("observe(42)").unwrap() > otherwise);
    for call in ["observe(31)", "observe(42)"] {
        assert_eq!(choose.matches(call).count(), 1, "{choose}");
    }
}

#[test]
fn if_local_results_never_guess_an_unsupported_carrier() {
    for (case, needle) in [
        ("q_if_local_atom", "if local result requires a proven integer"),
        ("q_if_local_unchosen_float", "if local result requires a proven integer"),
        ("q_if_local_direct_helper", "integer literal or proven local result"),
        ("q_if_local_mixed_return", "if local result requires an integer return carrier"),
    ] {
        let input = fixture_path("if-local-result-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn ordinary_if_guard_uses_only_settled_integer_slots_or_checked_constants() {
    let sla = emit_fixture("if-safe-arithmetic", "q_if_arith_neutral");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    assert!(choose.contains("(n == m)") && choose.contains("(n > m)"), "{choose}");
    assert!(!choose.contains(" + ") && !choose.contains(" * ") && !choose.contains(" - "), "{choose}");

    let sla = emit_fixture("if-safe-arithmetic", "q_if_arith_adjacent");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    assert!(choose.contains("(n > 9007199254740992)"), "{choose}");
}

#[test]
fn ordinary_if_arithmetic_does_not_widen_unknown_range_or_value_type() {
    for (case, needle) in [
        ("q_if_arith_unproved_range", "proved integer arithmetic"),
        ("q_if_arith_intermediate_wide", "proved integer arithmetic"),
        ("q_if_arith_float_neutral", "proven integer operands"),
        ("q_if_arith_noninteger_neutral", "proven integer operands"),
    ] {
        let input = fixture_path("if-safe-arithmetic-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn ordinary_if_alternatives_emit_ordered_conjunctions_in_one_clause() {
    let sla = emit_fixture("if-guard-alternatives", "q_if_alt_precedence");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    assert!(choose.contains("((n >= 2) && (m >= 2)) || ((n < 0) && (m == 0))"), "{choose}");
    assert_eq!(choose.matches("return 11;").count(), 1, "{choose}");
    assert!(!choose.contains("panic("), "{choose}");
}

#[test]
fn if_alternatives_do_not_widen_types_or_absent_defaults() {
    for (case, needle) in [
        ("q_if_alt_missing_default", "final true fallback"),
        ("q_if_alt_unchosen_float", "proven integer operands"),
        ("q_if_alt_unproved_arithmetic", "proved integer arithmetic"),
    ] {
        let input = fixture_path("if-guard-alternatives-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn direct_tuple_statement_reuses_settled_integer_values_without_projections() {
    let sla = emit_fixture("ordinary-tuple-destructure", "q_static_tuple_settled");
    let body = main_body(&sla);
    assert_eq!(body.matches("observe(8)").count(), 1, "{body}");
    assert_eq!(body.matches("observe(6)").count(), 1, "{body}");
    assert!(body.find("observe(8)").unwrap() < body.find("observe(6)").unwrap(), "{body}");
    assert!(!body.contains(".f0") && !body.contains(".f1"), "{body}");

    let sla = emit_fixture("ordinary-tuple-destructure", "q_static_tuple_parameter");
    let (_, diff) = sla.split_once("fn diff(").unwrap();
    let diff = diff.split_once("\n}").unwrap().0;
    assert!(diff.contains("return (right - left);"), "{diff}");
    assert!(!diff.contains(".f0") && !diff.contains(".f1"), "{diff}");
}

#[test]
fn direct_tuple_does_not_bind_unproved_names_discard_calls_or_replace_a_tuple_result() {
    for (case, needle) in [
        ("q_static_tuple_prior_case", "tuple literal without a target struct"),
        ("q_static_tuple_rhs_calls", "tuple literal without a target struct"),
        ("q_static_tuple_value_result", "cannot render type TupleVal"),
    ] {
        let input = fixture_path("ordinary-tuple-destructure-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn closed_list_tail_passes_the_existing_flat_integer_suffix_and_logical_length() {
    let sla = emit_fixture("ordinary-closed-list-tail", "q_closed_list_tail_arg");
    let body = main_body(&sla);
    assert!(body.contains("sum_tail([2, 3], 2)"), "{body}");
}

#[test]
fn closed_list_tail_does_not_expand_ownership_runtime_sources_or_results() {
    for case in [
        "q_closed_list_tail_alias",
        "q_closed_list_tail_prebound",
        "q_closed_list_tail_rhs_call",
        "q_closed_list_tail_value_result",
        "q_closed_list_tail_prior_case",
        "q_closed_list_tail_overwide",
    ] {
        let input = fixture_path("ordinary-closed-list-tail-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains("list tail binding not supported here") && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn integer_bnot_reads_existing_integer_slots_and_never_replays_a_settled_call() {
    let sla = emit_fixture("ordinary-integer-bnot", "q_integer_bnot_parameter");
    let (_, flip) = sla.split_once("fn flip(").unwrap();
    let flip = flip.split_once("\n}").unwrap().0;
    assert!(flip.contains("return ((-1) - (n));"), "{flip}");

    let edges = emit_fixture("ordinary-integer-bnot", "q_integer_bnot_edges");
    assert!(edges.contains("!= (-9223372036854775807 - 1) { panic("), "{edges}");
    assert!(!edges.contains("-9223372036854775808"), "{edges}");

    let sla = emit_fixture("ordinary-integer-bnot", "q_integer_bnot_local");
    let body = main_body(&sla);
    assert_eq!(body.matches("observe(12)").count(), 1, "{body}");
    assert!(body.find("observe(12)").unwrap() < body.find("((-1) - (").unwrap(), "{body}");
}

#[test]
fn integer_bnot_refuses_unproved_calls_and_guards_without_writing_target() {
    for (case, needle) in [
        ("q_integer_bnot_call_boundary", "bnot requires a literal or a proven settled integer operand"),
        ("q_integer_bnot_guard_boundary", "bnot in guards is outside the proven subset"),
    ] {
        let input = fixture_path("ordinary-integer-bnot", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn integer_band_uses_native_bits_and_reads_two_settled_values_in_source_order() {
    let sla = emit_fixture("ordinary-integer-band", "q_integer_band_groups");
    let (_, mask) = sla.split_once("fn mask(").unwrap();
    let mask = mask.split_once("\n}").unwrap().0;
    assert!(mask.contains("return ((n) & (m));"), "{mask}");

    let sla = emit_fixture("ordinary-integer-band", "q_integer_band_settled");
    let body = main_body(&sla);
    for call in ["observe(1, 0)", "observe(2, -7)"] {
        assert_eq!(body.matches(call).count(), 1, "{body}");
    }
    assert!(body.find("observe(1, 0)").unwrap() < body.find("observe(2, -7)").unwrap(), "{body}");
    assert!(body.find("observe(2, -7)").unwrap() < body.find(" & ").unwrap(), "{body}");
}

#[test]
fn integer_band_refuses_every_unproved_or_out_of_scope_shape_before_writing_target() {
    for (case, needle) in [
        ("q_integer_band_bool_boundary", "parenthesize band"),
        ("q_integer_band_calls_boundary", "settled integers"),
        ("q_integer_band_guard_boundary", "band in guards"),
        ("q_integer_band_mixed_boundary", "two proven settled integer operands"),
        ("q_integer_band_range_boundary", "bounded closed integer arithmetic"),
        ("q_integer_band_shift_boundary", "bsl"),
    ] {
        let input = fixture_path("ordinary-integer-band", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn function_guard_alternatives_promote_the_archived_case_and_keep_group_order() {
    let old_case = emit_fixture("if-guard-alternatives-boundaries", "q_if_alt_function_guard");
    assert!(old_case.contains("((n == 1) || (n == 2))"), "{old_case}");

    let sla = emit_fixture("ordinary-function-guard-alternatives", "q_fn_guard_precedence");
    let (_, choose) = sla.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    assert!(choose.contains("((n >= 2) && (m >= 2)) || ((n < 0) && (m == 0))"), "{choose}");
    assert_eq!(choose.matches("return 11;").count(), 1, "{choose}");
    assert!(!choose.contains("panic("), "{choose}");

    let sla = emit_fixture("ordinary-function-guard-alternatives", "q_fn_guard_wide");
    assert!(sla.contains("(n > 9007199254740992)") && sla.contains("return n;"), "{sla}");
}

#[test]
fn function_guard_alternatives_require_private_simple_total_functions() {
    for (case, needle) in [
        ("q_fn_guard_float_test", "require simple integer comparisons"),
        ("q_fn_guard_mixed", "literal arguments at every direct call site"),
        ("q_fn_guard_no_fallback", "final unguarded catch-all"),
        ("q_fn_guard_public", "ordinary private local function"),
        ("q_fn_guard_recursive", "nonrecursive scalar bodies"),
    ] {
        let input = fixture_path("ordinary-function-guard-alternatives", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn ordinary_case_guard_alternatives_keep_first_match_and_final_wildcard() {
    let sla = emit_fixture("ordinary-function-guard-alternatives", "q_fn_guard_case_boundary");
    let body = main_body(&sla);
    assert!(body.contains(" || ") && body.contains("else"), "{body}");
    assert!(body.contains("= 11;") && body.contains("= 22;"), "{body}");
    assert!(!body.contains("panic("), "{body}");

    let sla = emit_fixture("ordinary-case-guard-alternatives", "q_case_alt_second_group");
    let body = main_body(&sla);
    assert!(body.contains(" && ") && body.contains(" || "), "{body}");
    assert!(body.find("= 31;").unwrap() < body.find("= 12;").unwrap(), "{body}");
}

#[test]
fn ordinary_case_guard_alternatives_keep_scope_scalar_and_fallback_boundaries() {
    for (case, needle) in [
        ("q_case_alt_atom_result_boundary", "one direct integer result"),
        ("q_case_alt_float_boundary", "literal-backed scrutinee"),
        ("q_case_alt_function_boundary", "direct main/0 result binding"),
        ("q_case_alt_helper_value_boundary", "literal-backed scrutinee"),
        ("q_case_alt_nested_boundary", "direct main/0 result binding"),
        ("q_case_alt_no_wildcard_boundary", "final unguarded wildcard"),
        ("q_case_alt_prebound_boundary", "fresh simple variable"),
        ("q_case_alt_tuple_boundary", "literal-backed scrutinee"),
    ] {
        let input = fixture_path("case-guard-alternatives-boundaries", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn function_guard_source_proof_checks_unselected_call_sites_before_tracing() {
    let scratch = Scratch::new();
    let input = scratch.0.join("q_guard_unchosen.esa");
    fs::write(&input, r#"
-module(q_guard_unchosen).
-export([main/0]).
choose(N) when N =:= 1; N =:= 2 -> 11;
choose(_) -> 22.
main() ->
    N = 1,
    R = case N of
        1 -> choose(1);
        _ -> choose(1.0)
    end,
    io:format("unchosen=~p~n", [R]).
"#).unwrap();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(&input).arg("-o").arg(&out)
        .current_dir(&scratch.0).output().expect("run ESA");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("literal arguments at every direct call site"));
    assert!(!out.exists());
}

#[test]
fn function_guard_calls_reuse_literal_backed_locals_in_their_own_sequential_scope() {
    let archived = emit_fixture("ordinary-function-guard-alternatives", "q_fn_guard_alias");
    assert!(main_body(&archived).contains("choose(2)"), "{archived}");

    let chain = emit_fixture("ordinary-function-guard-settled-args", "q_fn_settled_chain");
    assert!(main_body(&chain).contains("choose(-9007199254740993)"), "{chain}");

    let scopes = emit_fixture("ordinary-function-guard-settled-args", "q_fn_settled_scopes");
    for (helper, expected) in [("left", "choose(2)"), ("right", "choose(8)")] {
        let (_, code) = scopes.split_once(&format!("fn {helper}(")).unwrap();
        let code = code.split_once("\n}").unwrap().0;
        assert!(code.contains(expected), "{code}");
    }
    assert!(main_body(&scopes).contains("choose(4)"), "{scopes}");

    let effects = emit_fixture("ordinary-function-guard-settled-args", "q_fn_settled_effects");
    let main = main_body(&effects);
    for call in ["choose(2)", "choose(0)"] {
        assert_eq!(main.matches(call).count(), 1, "{main}");
    }
    let order = ["println(\"before\")", "choose(2)", "println(\"between\")", "choose(0)"];
    assert!(order.windows(2).all(|pair| main.find(pair[0]).unwrap() < main.find(pair[1]).unwrap()), "{main}");
}

#[test]
fn function_guard_calls_never_infer_aliases_from_repeated_patterns_formals_or_a_trace() {
    for case in [
        "q_fn_settled_call_rhs",
        "q_fn_settled_case_alias",
        "q_fn_settled_float_alias",
        "q_fn_settled_parameter",
        "q_fn_settled_pattern",
        "q_fn_settled_pattern_rebind",
        "q_fn_settled_repeated",
        "q_fn_settled_unchosen_branch",
    ] {
        let input = fixture_path("ordinary-function-guard-settled-args", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains("dominating fresh i64 local") && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn static_integer_tuple_proves_prebound_and_repeated_owners_without_tuple_storage() {
    for (case, expected) in [
        ("q_static_tuple_prebound", "println(\"prebound={},{}\", 1, 2)"),
        ("q_static_tuple_repeat", "println(\"repeat={}\", 7)"),
    ] {
        let sla = emit_fixture("ordinary-tuple-destructure-boundaries", case);
        let body = main_body(&sla);
        assert!(body.contains(expected), "{body}");
        assert!(!body.contains(".f0") && !body.contains("panic("), "{body}");
    }
    let sla = emit_fixture("ordinary-tuple-equality", "q_tuple_equal_settled");
    let (_, check) = sla.split_once("fn check(").unwrap();
    let check = check.split_once("\n}").unwrap().0;
    assert!(check.contains("return (n + 4);") && !check.contains(".f0") && !check.contains("panic("), "{check}");
    assert_eq!(main_body(&sla).matches("observe(9)").count(), 1);
}

#[test]
fn static_integer_tuple_equality_never_uses_runtime_values_or_widens_layout() {
    for (case, needle) in [
        ("q_tuple_equal_call_boundary", "tuple literal without a target struct"),
        ("q_tuple_equal_owner_boundary", "requires proven equal i64 operands"),
        ("q_tuple_equal_parameter_boundary", "requires proven equal i64 operands"),
        ("q_tuple_equal_two_slots_boundary", "requires proven equal i64 operands"),
        ("q_tuple_equal_type_boundary", "tuple literal without a target struct"),
        ("q_tuple_equal_value_boundary", "cannot render type TupleVal"),
    ] {
        let input = fixture_path("ordinary-tuple-equality", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn static_tuple_mismatch_is_refused_instead_of_emitting_a_badmatch_envelope() {
    // Compile-only: no target or source exception is executed.
    for statement in [
        "{A,A} = {9007199254740992,9007199254740993}",
        "A = 9007199254740992, {A,B} = {9007199254740993,1}",
    ] {
        let scratch = Scratch::new();
        let input = scratch.0.join("q_c03_frontend_only.esa");
        fs::write(&input, format!(
            "-module(q_c03_frontend_only).\n-export([main/0]).\nmain() -> {statement}, io:format(\"after=~p~n\", [A]).\n"
        )).unwrap();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(&input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{stderr}");
        assert!(stderr.contains("proven integer tuple mismatch") && !out.exists(), "{stderr}");
    }
}

#[test]
fn static_closed_list_can_check_equal_fresh_heads_and_keep_existing_suffix() {
    let sla = emit_fixture("ordinary-closed-list-tail-boundaries", "q_closed_list_tail_same_head");
    let body = main_body(&sla);
    assert!(body.contains("repeated=") && !body.contains("panic("), "{body}");

    let sla = emit_fixture("ordinary-list-head-equality", "q_list_head_equal_nested");
    let body = main_body(&sla);
    assert!(body.contains("sum_tail([3, 4], 2, 2)"), "{body}");
    assert!(!body.contains("panic("), "{body}");

    let sla = emit_fixture("ordinary-list-head-equality", "q_list_head_equal_discard");
    assert_eq!(main_body(&sla).matches("same()").count(), 1);
    let (_, same) = sla.split_once("fn same(").unwrap();
    let same = same.split_once("\n}").unwrap().0;
    assert!(same.find("before").unwrap() < same.find("matched").unwrap(), "{same}");
}

#[test]
fn static_list_head_equality_does_not_admit_existing_owners_or_mixed_data() {
    for (case, needle) in [
        ("q_list_head_equal_alias_boundary", "list tail binding not supported here"),
        ("q_list_head_equal_atom_boundary", "list pattern on non-list value"),
        ("q_list_head_equal_call_boundary", "list tail binding not supported here"),
        ("q_list_head_equal_float_boundary", "list tail binding not supported here"),
        ("q_list_head_equal_hetero_tail_boundary", "list pattern on non-list value"),
        ("q_list_head_equal_prebound_boundary", "list tail binding not supported here"),
    ] {
        let input = fixture_path("ordinary-list-head-equality", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn static_list_head_equality_refuses_a_known_mismatch_before_generating_target() {
    // Compile-only; no source or target exception is executed.
    let scratch = Scratch::new();
    let input = scratch.0.join("q_c07_frontend_only.esa");
    fs::write(&input, r#"
-module(q_c07_frontend_only).
-export([main/0]).
main() ->
    [A,A|T] = [9007199254740992,9007199254740993,5],
    io:format("after=~p,~w~n", [A,T]).
"#).unwrap();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(&input).arg("-o").arg(&out)
        .current_dir(&scratch.0).output().expect("run ESA");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("proven integer list-head mismatch") && !out.exists(), "{stderr}");
}

#[test]
fn proved_private_integer_functions_mix_plain_and_alternative_guards_in_clause_order() {
    let archived = emit_fixture("ordinary-function-guard-alternatives", "q_fn_guard_plain_mixed");
    let (_, choose) = archived.split_once("fn choose(").unwrap();
    let choose = choose.split_once("\n}").unwrap().0;
    let a = choose.find("(n == 7)").unwrap();
    let b = choose.find("((n == 1) || (n == 2))").unwrap();
    assert!(a < b && b < choose.find("return 22;").unwrap(), "{choose}");

    let sla = emit_fixture("ordinary-private-mixed-integer-guards", "q_guard_mix_order");
    let (_, classify) = sla.split_once("fn classify(").unwrap();
    let classify = classify.split_once("\n}").unwrap().0;
    let tests = [
        "(n == 2) && (m == 4)",
        "((n == 2) || (m == 5))",
        "(n >= 6) && (m == 3)",
        "return 99;",
    ];
    assert!(tests.windows(2).all(|pair| classify.find(pair[0]).unwrap() < classify.find(pair[1]).unwrap()), "{classify}");
    assert!(!classify.contains("panic("), "{classify}");

    let wide = emit_fixture("ordinary-private-mixed-integer-guards", "q_guard_mix_wide");
    assert!(wide.contains("(n > 9007199254740992) && (n < 9007199254740994)"), "{wide}");
}

#[test]
fn mixed_private_guard_forms_keep_type_and_total_fallback_proofs() {
    for (case, needle) in [
        ("q_guard_mix_arithmetic_boundary", "bounded simple integer comparisons"),
        ("q_guard_mix_bif_boundary", "bounded simple integer comparisons"),
        ("q_guard_mix_float_boundary", "bounded simple integer comparisons"),
        ("q_guard_mix_join_boundary", "bounded simple integer comparisons"),
        ("q_guard_mix_input_boundary", "literal arguments at every direct call site"),
        ("q_guard_mix_no_fallback_boundary", "final unguarded catch-all"),
    ] {
        let input = fixture_path("ordinary-private-mixed-integer-guards", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn mixed_private_single_group_does_not_increase_the_guard_test_budget() {
    let scratch = Scratch::new();
    let input = scratch.0.join("q_guard_mix_budget.esa");
    let tests = vec!["N =:= 1"; 65].join(", ");
    fs::write(&input, format!(r#"
-module(q_guard_mix_budget).
-export([main/0]).
choose(N) when {tests} -> 11;
choose(N) when N =:= 2; N =:= 3 -> 22;
choose(_) -> 33.
main() -> io:format("value=~p~n", [choose(1)]).
"#)).unwrap();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
        .current_dir(&scratch.0).output().expect("run ESA");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("bounded simple integer comparisons") && !out.exists(), "{stderr}");
}

#[test]
fn static_tuple_integer_patterns_and_wildcards_do_not_create_tuple_storage() {
    let archived = emit_fixture("ordinary-tuple-integer-patterns", "probe");
    let body = main_body(&archived);
    assert!(body.contains("println(\"tuple={}\", 9)"), "{body}");
    assert!(!body.contains(".f0") && !body.contains("panic("), "{body}");

    let settled = emit_fixture("ordinary-tuple-integer-patterns", "q_tuple_int_pattern_settled");
    let main = main_body(&settled);
    assert_eq!(main.matches("observe(7)").count(), 1, "{main}");
    let (_, pick) = settled.split_once("fn pick(").unwrap();
    let pick = pick.split_once("\n}").unwrap().0;
    assert!(pick.contains("return 9;") && !pick.contains(".f0") && !pick.contains("panic("), "{pick}");

    let wildcard = emit_fixture("ordinary-tuple-integer-patterns", "q_tuple_int_pattern_wild_only");
    let main = main_body(&wildcard);
    assert_eq!(main.matches("observe(4)").count(), 1, "{main}");
    assert!(!main.contains(".f0") && !main.contains("panic("), "{main}");
}

#[test]
fn static_tuple_integer_patterns_preserve_noninteger_layout_and_effect_boundaries() {
    for (case, needle) in [
        ("q_tuple_int_pattern_atom_boundary", "tuple literal without a target struct"),
        ("q_tuple_int_pattern_effect_boundary", "tuple literal without a target struct"),
        ("q_tuple_int_pattern_float_boundary", "tuple literal without a target struct"),
        ("q_tuple_int_pattern_owner_boundary", "tuple literal without a target struct"),
        ("q_tuple_int_pattern_return_boundary", "cannot render type TupleVal"),
        ("q_tuple_int_pattern_unknown_boundary", "requires proven equal i64 operands"),
    ] {
        let input = fixture_path("ordinary-tuple-integer-patterns", case);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{case}: {stderr}");
        assert!(stderr.contains(needle) && !out.exists(), "{case}: {stderr}");
    }
}

#[test]
fn static_tuple_integer_literal_mismatch_refuses_target_without_an_exception_run() {
    let scratch = Scratch::new();
    let input = scratch.0.join("q_tuple_int_pattern_mismatch.esa");
    fs::write(&input, r#"
-module(q_tuple_int_pattern_mismatch).
-export([main/0]).
main() ->
    {9007199254740992,_,X} = {9007199254740993,7,9},
    io:format("after=~p~n", [X]).
"#).unwrap();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
        .current_dir(&scratch.0).output().expect("run ESA");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("proven integer tuple mismatch") && !out.exists(), "{stderr}");
}

#[test]
fn singleton_maps_get_evaluates_entry_then_default_once_and_uses_the_chosen_slot() {
    for (case, n, fallback, is_hit) in [
        ("q_maps_eager_default_hit_order", 7, 9, true),
        ("q_maps_eager_default_miss_order", -7, -9, false),
    ] {
        let target = emit_fixture("ordinary-maps-eager-default", case);
        let main = main_body(&target);
        let slot = |call: &str| {
            let line = main.lines().find(|l| l.trim_end().ends_with(&format!(" = {call};")))
                .unwrap_or_else(|| panic!("{case}: missing call {call}: {main}"));
            line.trim().strip_prefix("let ").unwrap().split_once(" = ").unwrap().0
        };
        let entry_call = format!("map_value({n})");
        let arg_call = format!("default_arg({fallback})");
        let entry = slot(&entry_call);
        let arg = slot(&arg_call);
        let default_call = format!("default_value({arg})");
        let default = slot(&default_call);
        assert_eq!(main.matches(&entry_call).count(), 1, "{main}");
        assert_eq!(main.matches(&arg_call).count(), 1, "{main}");
        assert_eq!(main.matches(&default_call).count(), 1, "{main}");
        assert!(main.find(&entry_call) < main.find(&arg_call), "{main}");
        assert!(main.find(&arg_call) < main.find(&default_call), "{main}");
        let consumer = if is_hit {
            format!("println(\"result={{}}\", {entry});")
        } else {
            format!("println(\"result={{}}/{{}}\", {default}, {default});")
        };
        assert!(main.find(&consumer).is_some_and(|i| i > main.find(&default_call).unwrap()), "{main}");
        assert!(!main.contains("MapOut") && !main.contains(".vals"), "{main}");
    }
}

#[test]
fn sagrep_repeated_heads_compare_real_elements_and_correct_the_oracle() {
    const CHECK: &str = "p0_len >= 1 && p1_len >= 1 && p0[0] == p1[0]";
    for name in ["core2", "head_pairs", "head_overlap", "head_effect"] {
        let sla = emit_fixture("sagrep-head", name);
        let (program, assertions) = sla.split_once("@test ").unwrap();
        assert!(program.contains(CHECK), "{name}: {program}");
        if name == "core2" {
            assert!(assertions.contains(" != 2 { panic(101); }"), "{assertions}");
        }
        if name == "head_effect" {
            assert_eq!(main_body(&sla).matches(" = step(").count(), 2);
            assert!(assertions.contains(" != 2 { panic(101); }"), "{assertions}");
        }
    }
    let guarded = emit_fixture("sagrep-head", "head_guard");
    let first = guarded.find(&format!("{CHECK} && (p0[0] > 97)")).unwrap();
    let second = guarded.rfind(CHECK).unwrap();
    assert!(first < second && second < guarded.find("return 30;").unwrap(), "{guarded}");
    assert_eq!(guarded.matches(" != 30 {").count(), 2);
    let independent = emit_fixture("sagrep-head", "head_distinct");
    assert!(!independent.contains("p0[0] == p1[0]"), "{independent}");
}

#[test]
fn sagrep_repeated_heads_refuse_unproved_shapes_without_a_target() {
    for name in ["head_atom_boundary", "head_float_boundary", "head_tail_boundary",
                 "head_arity_boundary", "head_wide_boundary", "head_link_boundary"] {
        let input = fixture_path("sagrep-head", name);
        let scratch = Scratch::new();
        let out = scratch.0.join("case.sla");
        let result = Command::new(env!("CARGO_BIN_EXE_esa")).arg(input).arg("-o").arg(&out)
            .current_dir(&scratch.0).output().expect("run ESA");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{name}: {stderr}");
        assert!(stderr.contains("[ERLSA-4014]") && !out.exists(), "{name}: {stderr}");
    }
}

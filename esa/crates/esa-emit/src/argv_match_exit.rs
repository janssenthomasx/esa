//! A terminal CLI case, not a representation of arbitrary Erlang strings.
//! Require one finite source shape. Anything except zero arguments or
//! one exact nonempty ASCII operand selects the mandatory status-2 arm.
use crate::{print::TerminalEntry, Translator, Writer};
use esa_ast::{Module, Node, Refusal};

pub(crate) struct ArgvMatchExit {
    empty: i64,
    arms: Vec<(Vec<u8>, i64)>,
}

fn refused(reason: &str) -> Refusal {
    Refusal::new("4010", format!("--argv-match-exit: {reason}"))
}

impl ArgvMatchExit {
    fn checked(module: &Module) -> Result<Self, Refusal> {
        if module.name.is_none() || module.has_opaque_attributes || !module.records.is_empty()
            || !matches!(module.exports.as_slice(), [(name, 0)] if name == "main")
            || module.funcs.len() != 1
        {
            return Err(refused("requires only exported main/0, no helpers or extra attributes"));
        }
        let [main] = module.funcs[0].1.as_slice() else {
            return Err(refused("requires one main clause"));
        };
        if main.name != "main" || !main.args.is_empty() || main.guard.is_some()
            || main.integer_guard_alternatives
        {
            return Err(refused("requires unguarded main/0"));
        }
        let [Node::Case { expr, clauses }] = main.body.as_slice() else {
            return Err(refused("requires a single terminal case"));
        };
        if !matches!(expr.as_ref(), Node::Call { module: Some(m), name, args }
            if m == "init" && name == "get_plain_arguments" && args.is_empty())
        {
            return Err(refused("expected init:get_plain_arguments()"));
        }
        if !(3..=6).contains(&clauses.len()) {
            return Err(refused("expected [], 1 to 4 single-string patterns, and _"));
        }
        let mut arms = Vec::new();
        let mut empty = 2;
        for (i, clause) in clauses.iter().enumerate() {
            if clause.guard.is_some() || clause.integer_case_guards || clause.from_if {
                return Err(refused("guards are not supported"));
            }
            let status = match clause.body.as_slice() {
                [Node::Call { module: Some(m), name, args }] if m == "erlang" && name == "halt" => {
                    match args.as_slice() {
                        [Node::Int(code @ 0..=2)] => *code,
                        _ => return Err(refused("expected a literal halt status 0, 1 or 2")),
                    }
                }
                _ => return Err(refused("each branch must contain only erlang:halt/1")),
            };
            if i + 1 == clauses.len() {
                if !matches!(&clause.pat, Node::Var(name) if name == "_") || status != 2 {
                    return Err(refused("final clause must be _ -> erlang:halt(2)"));
                }
                return Ok(Self { empty, arms });
            }
            let Node::List { items, tail: None } = &clause.pat else {
                return Err(refused("expected proper list patterns"));
            };
            if i == 0 {
                if !items.is_empty() {
                    return Err(refused("first pattern must be []"));
                }
                empty = status;
                continue;
            }
            let [Node::BinStr(s)] = items.as_slice() else {
                return Err(refused("expected exactly one string literal in the list"));
            };
            if !(1..=32).contains(&s.len()) || !s.bytes().all(|b| (32..=126).contains(&b)) {
                return Err(refused("expected 1 to 32 printable ASCII bytes"));
            }
            if arms.iter().any(|(key, _)| key.as_slice() == s.as_bytes()) {
                return Err(refused("repeated argument pattern"));
            }
            arms.push((s.as_bytes().to_vec(), status));
        }
        Err(refused("missing default"))
    }

    pub(crate) fn emit_main(&self, out: &mut Writer) {
        // Array initializers contain only decimal bytes, never caller text.
        // The borrowed JSON bytes do not leave this helper. Equal byte
        // length plus starts_with implements exact case-sensitive equality.
        out.open("fn classify(child: u64) -> i32");
        out.w("if !sa_json_is_string(child) { return 2; };");
        out.w("let size: u64 = sa_json_string_len(child);");
        out.w("if size == 0 { return 2; };");
        out.w("let data = sa_json_string_ptr(child);");
        for (i, (key, code)) in self.arms.iter().enumerate() {
            let n = key.len();
            out.open(&format!("if size == {n}"));
            out.w(&format!("let key{i}: [u8; {n}] = {key:?};"));
            out.w(&format!("if sa_string_starts_with(data, size, &key{i}, {n}) == 1 {{ return {code}; }};"));
            out.close();
        }
        out.w("return 2;");
        out.close_nosemi();
        // Each owner stays live across the nested call and is released
        // exactly once, in reverse acquisition order, even on an error.
        for line in READ_ONE.lines() {
            out.w(line);
        }
        out.open("fn main() -> i32");
        out.w("let argc: u64 = sa_env_argc();");
        out.w(&format!("if argc == 1 {{ return {}; }};", self.empty));
        out.w("if argc != 2 { return 2; };");
        out.w("let buf: u64 = sa_env_args_json();");
        out.w("if buf == 0 { return 2; };");
        out.w("let status: i32 = inspect_buf(buf);");
        out.w("let closed: i32 = sa_env_buffer_free(buf);");
        out.w("if closed != 0 { return 2; };");
        out.w("return status;");
        out.close_nosemi();
    }
}

pub(crate) fn imports(out: &mut Writer) {
    for path in [
        "sa_std/os/env.sai", "sa_std/encoding/json.sai", "sa_std/encoding/json.sla",
        "sa_std/string/string/string.sai", "sa_std/core/result/result.sa",
    ] {
        out.w(&format!("@import \"{path}\""));
    }
}

impl Translator {
    pub fn emit_argv_match_exit(module: Module, src_name: String) -> Result<String, Refusal> {
        if !src_name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
            return Err(refused("requires a simple source file name"));
        }
        let plan = ArgvMatchExit::checked(&module)?;
        let mut translator = Self::new(module, src_name)?;
        translator.infer()?;
        translator.lower_program(Some(TerminalEntry::Match(&plan)))
    }
}

// Only called at argc == 2 including argv[0]. A dropped empty argument
// must not shift operands: require the same cardinality before indexing.
// Both the fallible free result and its success payload are checked.
const READ_ONE: &str = r#"
fn inspect_doc(doc: u64) -> i32 {
    if !sa_json_is_array(doc) { return 2; };
    let count: u64 = 0;
    let ok: i32 = sa_json_value_count(doc, &count);
    if ok != 0 { return 2; };
    if count != 2 { return 2; };
    let child: u64 = 0;
    let got: i32 = sa_json_array_get(doc, 1, &child);
    if got != 0 { return 2; };
    if child == 0 { return 2; };
    let status: i32 = classify(child);
    let release: Result<i32, i32> = sa_json_free(child);
    match release {
        Ok(rc) => { if rc != 0 { status = 2; }; },
        Err(code) => { status = 2; },
    };
    return status;
}

fn inspect_buf(buf: u64) -> i32 {
    let n: u64 = sa_env_buffer_len(buf);
    if n == 0 { return 2; };
    let bytes = sa_env_buffer_data(buf);
    let doc: u64 = sa_json_parse(bytes, n);
    if doc == 0 { return 2; };
    let status: i32 = inspect_doc(doc);
    let release: Result<i32, i32> = sa_json_free(doc);
    match release {
        Ok(rc) => { if rc != 0 { status = 2; }; },
        Err(code) => { status = 2; },
    };
    return status;
}

"#;

//! Opt-in CLI boundary, not a general representation of Erlang argument
//! strings. Only a complete, sole terminal case on the argument count is
//! allowed. There are no effects to discard before, in or after that case.
use crate::{Translator, Writer};
use esa_ast::{Module, Node, Refusal};
use std::collections::BTreeSet;

pub(crate) struct ArgcExit {
    arms: Vec<(i64, i64)>,
    fallback: i64,
}

fn refused(reason: &str) -> Refusal {
    Refusal::new("4010", format!("--argc-exit: {reason}"))
}

impl ArgcExit {
    fn checked(module: &Module) -> Result<Self, Refusal> {
        if module.name.is_none() || module.has_opaque_attributes || !module.records.is_empty()
            || !matches!(module.exports.as_slice(), [(name, 0)] if name == "main")
            || module.funcs.len() != 1
        {
            return Err(refused("requires a module exporting only main/0, without helpers or other attributes"));
        }
        let [main] = module.funcs[0].1.as_slice() else {
            return Err(refused("requires a single main/0 clause"));
        };
        if main.name != "main" || !main.args.is_empty() || main.guard.is_some()
            || main.integer_guard_alternatives
        {
            return Err(refused("requires an unguarded main/0"));
        }
        let [Node::Case { expr, clauses }] = main.body.as_slice() else {
            return Err(refused("the only main/0 expression must be a terminal count case"));
        };
        let count = matches!(expr.as_ref(), Node::Call { module, name, args }
            if matches!(module.as_deref(), None | Some("erlang")) && name == "length"
            && matches!(args.as_slice(), [Node::Call {module: Some(m), name, args}]
                if m == "init" && name == "get_plain_arguments" && args.is_empty()));
        if !count {
            return Err(refused("expects length(init:get_plain_arguments())"));
        }
        if !(2..=9).contains(&clauses.len()) {
            return Err(refused("requires 1 to 8 exact counts followed by a wildcard"));
        }
        let mut seen = BTreeSet::new();
        let mut arms = Vec::new();
        for (i, clause) in clauses.iter().enumerate() {
            if clause.guard.is_some() || clause.integer_case_guards || clause.from_if {
                return Err(refused("only unguarded case clauses are supported"));
            }
            let status = match clause.body.as_slice() {
                [Node::Call { module: Some(m), name, args }] if m == "erlang" && name == "halt" => {
                    match args.as_slice() {
                        [Node::Int(code @ 0..=2)] => *code,
                        _ => return Err(refused("halt status must be a literal 0, 1 or 2")),
                    }
                }
                _ => return Err(refused("each branch must contain only erlang:halt/1")),
            };
            if i + 1 == clauses.len() {
                return match &clause.pat {
                    Node::Var(v) if v == "_" => Ok(Self { arms, fallback: status }),
                    _ => Err(refused("the final clause must have the wildcard pattern _")),
                };
            }
            match &clause.pat {
                Node::Int(n @ 0..=63) if seen.insert(*n) => arms.push((*n, status)),
                _ => return Err(refused("expected distinct counts in 0..63 before the final wildcard")),
            }
        }
        Err(refused("missing wildcard"))
    }

    pub(crate) fn emit_main(&self, out: &mut Writer) {
        out.open("fn main() -> i32");
        // The host counts argv[0]. A zero from the host API is a failure,
        // not an empty user-argument list. Never subtract before that check.
        out.w("let argc = sa_env_argc();");
        out.w("if argc == 0 { return 2; };");
        out.w("let plain = argc - 1;");
        for (n, status) in &self.arms {
            out.w(&format!("if plain == {n} {{ return {status}; }};"));
        }
        out.w(&format!("return {};", self.fallback));
        out.close_nosemi();
    }
}

impl Translator {
    pub fn emit_argc_exit(module: Module, src_name: String) -> Result<String, Refusal> {
        // Prove the entire shape before ordinary inference visits any body.
        let plan = ArgcExit::checked(&module)?;
        let mut translator = Self::new(module, src_name)?;
        translator.infer()?;
        translator.lower_program(Some(crate::print::TerminalEntry::Count(&plan)))
    }
}

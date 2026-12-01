//! Scalar clause patterns (G11 Item 2) — split out of fnlower.rs (700-line file cap).
use crate::expr::VEnv;
use crate::{Translator, Writer};
use esa_ast::{Code, FnClause, FnInfo, FnKey, Node, Refusal, Ty, Val};
use esa_ast::ty::float_lit;
use std::collections::HashMap;

/// A list-pattern tail variable that must be materialised as a
/// shifted copy at the start of the clause body (G11 Item 2 fix):
/// the (arr, len-k) view shares the parameter array's base, so
/// element accesses through the view read the WRONG elements (the
/// head still sits at index 0 — measured 2026-12-01 18:26 CST:
/// member/2 recursed on the same head forever, count_the counted
/// all 90 words as `the`, bubble sorted wrong). The copy is emitted
/// after the clause guard check and the variable is rebound to the
/// fresh array; the view binding stays in place until then so
/// guards (which only read the length) still lower.
pub(crate) struct TailCopy {
    pub var: String,
    pub arr: String,
    pub len: String,
    pub k: usize,
    pub elem: Ty,
    pub cap: usize,
}

impl Translator {
    pub(crate) fn scalar_clause_env(
        &self,
        _key: &FnKey,
        info: &FnInfo,
        cl: &FnClause,
        names: &[String],
    ) -> Result<(VEnv, HashMap<String, String>, Vec<TailCopy>), Refusal> {
        let mut env: VEnv = HashMap::new();
        let mut dual: HashMap<String, String> = HashMap::new();
        let mut tails: Vec<TailCopy> = Vec::new();
        for (j, p) in cl.args.iter().enumerate() {
            let nm = &names[j];
            if info.is_int_param(j).is_some() {
                let var_name = match p {
                    Node::Var(v) => v.clone(),
                    _ => nm.clone(),
                };
                dual.insert(var_name, format!("is_{}", nm));
                if let Node::Var(v) = p {
                    if v != "_" {
                        // G9 (L8): the value slot is chosen by THIS
                        // clause's own type guard, not by the last
                        // guard in the function (the old code read
                        // the global last guard, so a float clause
                        // read the i64 slot). A clause with no type
                        // guard on the var leaves it unbound here;
                        // any use is then refused 4011 as unbound.
                        match Self::clause_dual_kind(cl, v) {
                            Some("is_integer") => {
                                env.insert(
                                    v.clone(),
                                    Val::new(
                                        Code::Str(Self::dual_int_name(nm)),
                                        Ty::I64,
                                        None,
                                    ),
                                );
                            }
                            Some("is_float") => {
                                env.insert(
                                    v.clone(),
                                    Val::new(
                                        Code::Str(Self::dual_float_name(nm)),
                                        Ty::F64,
                                        None,
                                    ),
                                );
                            }
                            _ => {}
                        }
                    }
                }
                continue;
            }
            let t = info
                .param_types
                .get(j)
                .cloned()
                .unwrap_or(Ty::I64);
            // G11 Item 2: a list-pattern argument destructures the
            // (arr, len) pair the parameter travels as (G8 D2):
            // heads bind array slots, a named tail binds a
            // (arr, len - k) view of the same array (no copy).
            // Literal heads bind nothing here; their checks live in
            // scalar_clause_conds. A nested head pattern is refused
            // 4014 (no array representation for it).
            if let Node::List { items, tail } = p {
                let et = match &t {
                    Ty::List(e, _) => (**e).clone(),
                    _ => {
                        return Err(Refusal::new(
                            "4011",
                            "list pattern on non-list parameter".to_string(),
                        ))
                    }
                };
                for (j2, item) in items.iter().enumerate() {
                    match item {
                        Node::Var(v) => {
                            if v != "_" {
                                env.insert(
                                    v.clone(),
                                    Val::new(
                                        Code::Str(format!("{}[{}]", nm, j2)),
                                        et.clone(),
                                        None,
                                    ),
                                );
                            }
                        }
                        Node::Int(_) | Node::Float(_) | Node::Atom(_) => {}
                        _ => {
                            return Err(Refusal::new(
                                "4014",
                                "unsupported scalar list pattern head".to_string(),
                            ))
                        }
                    }
                }
                if let Some(tail_node) = tail {
                    match &**tail_node {
                        Node::Var(v) => {
                            if v != "_" {
                                let len_code = format!(
                                    "({} - {})",
                                    Self::list_len_name(nm),
                                    items.len()
                                );
                                env.insert(
                                    v.clone(),
                                    Val::new(
                                        Code::Pair(nm.clone(), len_code),
                                        t.clone(),
                                        None,
                                    ),
                                );
                                // G11 Item 2 fix: record the tail
                                // for materialisation (see TailCopy).
                                // The view binding above stays for
                                // guards; emit_tail_copies rebinds
                                // it to the shifted copy before the
                                // clause body runs.
                                if let Ty::List(e, cap) = &t {
                                    tails.push(TailCopy {
                                        var: v.clone(),
                                        arr: nm.clone(),
                                        len: Self::list_len_name(nm),
                                        k: items.len(),
                                        elem: (**e).clone(),
                                        cap: *cap,
                                    });
                                }
                            }
                        }
                        _ => {
                            return Err(Refusal::new(
                                "4014",
                                "unsupported scalar list pattern tail".to_string(),
                            ))
                        }
                    }
                }
                continue;
            }
            if let Node::Var(v) = p {
                if v != "_" {
                    // D2 (G8): a list parameter is bound as the
                    // (array, length) pair its two SLA parameters
                    // carry, so case-on-list / lists:sum / length see
                    // a proper list value.
                    // D1 (G8): a tagged-tuple parameter is bound as
                    // the (tag, payload) pair, so case-on-tuple sees
                    // a proper tagged value.
                    let val = match &t {
                        Ty::List(_, _) => Val::new(
                            Code::Pair(nm.clone(), Self::list_len_name(nm)),
                            t.clone(),
                            None,
                        ),
                        Ty::TupleVal(ts)
                            if ts.len() == 2 && ts[0] == Ty::Atom =>
                        {
                            Val::new(
                                Code::Pair(
                                    Self::tuple_tag_name(nm),
                                    Self::tuple_val_name(nm),
                                ),
                                t.clone(),
                                None,
                            )
                        }
                        _ => Val::new(Code::Str(nm.clone()), t.clone(), None),
                    };
                    env.insert(v.clone(), val);
                }
            }
        }
        Ok((env, dual, tails))
    }

    /// Materialise list-pattern tail variables as shifted copies
    /// (G11 Item 2 fix, see TailCopy): allocate a fresh array of
    /// the parameter's capacity, copy elements k..len into it, and
    /// rebind the variable to (fresh array, len - k). Runs at the
    /// start of the clause body, after the guard check.
    pub(crate) fn emit_tail_copies(
        &mut self,
        tails: &[TailCopy],
        env: &mut VEnv,
        w: &mut Writer,
    ) {
        for t in tails {
            let tmp = self.tmp();
            let zero = self.zero_lit(&t.elem);
            let zeros: Vec<String> = (0..t.cap).map(|_| zero.clone()).collect();
            w.w(&format!("let {} = [{}];", tmp, zeros.join(", ")));
            let idx = self.tmp();
            w.w(&format!("let {} = 0;", idx));
            w.open(&format!("while {} < ({} - {})", idx, t.len, t.k));
            w.w(&format!(
                "{}[{}] = {}[({} + {})];",
                tmp, idx, t.arr, t.k, idx
            ));
            w.w(&format!("{} = {} + 1;", idx, idx));
            w.close_nosemi();
            env.insert(
                t.var.clone(),
                Val::new(
                    Code::Pair(tmp, format!("({} - {})", t.len, t.k)),
                    Ty::List(Box::new(t.elem.clone()), t.cap),
                    None,
                ),
            );
        }
    }

    pub(crate) fn scalar_clause_conds(
        &mut self,
        _key: &FnKey,
        info: &FnInfo,
        cl: &FnClause,
        env: &mut VEnv,
        dual: &HashMap<String, String>,
        names: &[String],
    ) -> Result<Vec<String>, Refusal> {
        let mut conds: Vec<String> = Vec::new();
        for (j, p) in cl.args.iter().enumerate() {
            let nm = &names[j];
            match p {
                Node::Var(_) => {}
                Node::Int(n) => conds.push(format!("{} == {}", nm, n)),
                Node::Float(f) => conds.push(format!("{} == {}", nm, float_lit(*f))),
                Node::Atom(a) => {
                    let code = self.input_atom_code_pub(info, a);
                    conds.push(format!("{} == {}", nm, code));
                }
                // G11 Item 2: a list pattern checks the length and
                // any literal heads. `[]` checks length 0; `[..]`
                // checks exact length; `[.. | T]` checks length >=
                // k (the tail binding itself lives in
                // scalar_clause_env). A nested head pattern is
                // refused 4014.
                Node::List { items, tail } => {
                    let len_name = Self::list_len_name(nm);
                    match tail {
                        None => conds.push(format!("{} == {}", len_name, items.len())),
                        Some(t) => match &**t {
                            Node::Var(_) => conds.push(format!(
                                "{} >= {}",
                                len_name,
                                items.len()
                            )),
                            _ => {
                                return Err(Refusal::new(
                                    "4014",
                                    "unsupported scalar list pattern tail".to_string(),
                                ))
                            }
                        },
                    }
                    for (j2, item) in items.iter().enumerate() {
                        match item {
                            Node::Var(_) => {}
                            Node::Int(n) => {
                                conds.push(format!("{}[{}] == {}", nm, j2, n))
                            }
                            Node::Float(f) => conds.push(format!(
                                "{}[{}] == {}",
                                nm,
                                j2,
                                float_lit(*f)
                            )),
                            Node::Atom(a) => {
                                // G11 Item 2: a literal head compares
                                // against the GLOBAL atom code — the
                                // array elements it matches were
                                // lowered with global codes (see
                                // lower_expr), the only numbering
                                // shared across functions.
                                let code = self.atom_code_global(a);
                                conds.push(format!("{}[{}] == {}", nm, j2, code));
                            }
                            _ => {
                                return Err(Refusal::new(
                                    "4014",
                                    "unsupported scalar list pattern head".to_string(),
                                ))
                            }
                        }
                    }
                }
                _ => {
                    return Err(Refusal::new(
                        "4014",
                        "unsupported scalar pattern".to_string(),
                    ));
                }
            }
        }
        if let Some(guard) = &cl.guard {
            for t in guard {
                conds.push(self.lower_guard(t, env, dual)?);
            }
        }
        Ok(conds)
    }

}

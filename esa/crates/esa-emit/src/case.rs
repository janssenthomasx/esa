//! Case lowering (mirrors Python _lower_case_return/
//! _lower_case_stmt/_case_clause).
use crate::expr::VEnv;
use crate::guarded_if::{has_if_local_result, has_if_print_body};
use crate::{ Translator, Writer };
use esa_ast::{ CaseClause, Code, FnInfo, Node, Refusal, Ty, Val, Value };
use esa_ast::ty::{ float_lit };
use std::collections::{ HashMap };

// An i64 physical carrier alone does not prove an Erlang integer.
// Integer provenance gates admission; the comparison uses actual
// already-evaluated operands, not the evaluator's numbers.
fn known_case_integer(value: &Val) -> Option<&str> {
    match (&value.ty, &value.code, &value.statik) {
        (Ty::I64, Code::Str(code), Some(Value::Int(_)))
            if code.parse::<i64>().is_ok() || crate::is_simple_path(code) =>
        {
            Some(code)
        }
        _ => None,
    }
}

impl Translator {
    pub(crate) fn lower_case_scrutinee(
        &mut self,
        expr: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
    ) -> Result<Val, Refusal> {
        let atoms = info.atom_codes.clone();
        let mut scr = self.lower_expr(expr, env, w, Some(&atoms), None)?;
        // Existing struct field projection needs a plain carrier.
        if matches!(scr.ty, Ty::Res | Ty::Struct(_))
            && !crate::is_simple_path(scr.code.as_str())
        {
            let tmp = self.tmp();
            w.w(&format!("let {} = {};", tmp, scr.code.as_str()));
            scr = Val::new(Code::Str(tmp), scr.ty, scr.statik);
        } else if scr.ty == Ty::I64 && !self.mb_uses
            && self.spawn_map.is_empty() && self.spawn_pids.is_empty()
        {
            // An ordinary case always evaluates its integer scrutinee
            // before any pattern or guard. Each clause/guard/binding
            // must use that same value; even a wildcard can discard
            // only the value, never the evaluation. Plain paths and
            // integer literals already need no temporary.
            if let Code::Str(code) = &mut scr.code {
                if code.parse::<i64>().is_err() {
                    *code = self.materialize(code, w);
                }
            }
        }
        Ok(scr)
    }

    pub(crate) fn lower_case_return(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let (expr, clauses) = match node {
            Node::Case { expr, clauses } => (expr, clauses),
            _ => unreachable!(),
        };
        let scr = self.lower_case_scrutinee(expr, env, w, info)?;
        // G13: clauses are chained with else-if (first match wins,
        // as in Erlang) — the listrec case driver already does this.
        // Emitting each clause as a separate `if` executed every
        // clause whose condition was statically true (a statically
        // true guard plus a catch-all both fired), so a case like
        // `case M of X when is_map(X) -> yes; _ -> no end` printed
        // both branches.
        let mut first = true;
        let mut has_catch_all = false;
        for (ci, cl) in clauses.iter().enumerate() {
            let (conds, mut env2) = self.case_clause(cl, &scr, env, info, dual)?;
            let cond = if conds.is_empty() {
                "true".to_string()
            } else {
                conds.join(" && ")
            };
            if first {
                w.open(&format!("if {}", cond));
                first = false;
            } else if conds.is_empty() {
                // G14 (C5): a catch-all that is not last cannot be
                // an `else` — the clauses after it would need an
                // `else if` past an `else`, which sa rejects. Emit
                // `else if true` instead (Erlang semantics: the
                // later clauses are unreachable, shadowed by it).
                // Only a last catch-all becomes `else`.
                has_catch_all = true;
                if ci + 1 == clauses.len() {
                    w.else_();
                } else {
                    w.else_if("true");
                }
            } else {
                w.else_if(&cond);
            }
            if has_if_local_result(cl) {
                if info.ret_type != Some(Ty::I64) {
                    return Err(Refusal::new("4008", "if local result requires an integer return carrier".into()));
                }
                let slot = self.lower_if_local_result(cl, &mut env2, w, info, dual)?;
                w.w(&format!("return {slot};"));
            } else {
                self.lower_body(&cl.body, &mut env2, w, info, dual)?;
            }
        }
        if !first {
            w.close();
        }
        // G13: when the case has a catch-all (an `else` branch), the
        // else-if chain is exhaustive — control never falls through
        // to the no-match fallback. Emitting the unreachable
        // panic(500) + return after an exhaustive chain makes sa
        // reject the .sla (FallthroughForbidden: the orphaned block
        // has no terminator edge), so skip it. Without a catch-all
        // the fallback stays: a non-exhaustive case must panic(500)
        // at runtime.
        if has_catch_all {
            return Ok(());
        }
        let p = self.panic();
        w.w(&format!("panic({});", p));
        let d = self.default_return_expr(info);
        // G7 item B: the case fallback is a function return, so an
        // mb-client wraps it in MbRet like every other return.
        let d = self.mb_ret_wrap(info, &d);
        w.w(&format!("return {};", d));
        Ok(())
    }


    pub fn lower_case_stmt(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let (expr, clauses) = match node {
            Node::Case { expr, clauses } => (expr, clauses),
            _ => unreachable!(),
        };
        let scr = self.lower_case_scrutinee(expr, env, w, info)?;
        // G13: clauses are chained with else-if (first match wins)
        // — see lower_case_return. Separate `if`s executed every
        // statically-true clause (a true guard plus a catch-all).
        let mut first = true;
        for (ci, cl) in clauses.iter().enumerate() {
            let (conds, mut env2) = self.case_clause(cl, &scr, env, info, dual)?;
            let cond = if conds.is_empty() {
                "true".to_string()
            } else {
                conds.join(" && ")
            };
            if first {
                w.open(&format!("if {}", cond));
                first = false;
            } else if conds.is_empty() {
                // G14 (C5): a catch-all that is not last cannot be
                // an `else` (see lower_case_return); emit
                // `else if true` so later clauses keep their chain.
                if ci + 1 == clauses.len() {
                    w.else_();
                } else {
                    w.else_if("true");
                }
            } else {
                w.else_if(&cond);
            }
            if has_if_print_body(cl) {
                self.lower_if_print_body(cl, &mut env2, w, info)?;
            } else if has_if_local_result(cl) {
                self.lower_if_local_result(cl, &mut env2, w, info, dual)?;
            } else {
                for stmt in &cl.body {
                    self.lower_stmt(stmt, &mut env2, w, info, dual)?;
                }
            }
        }
        if !first {
            w.close();
        }
        Ok(())
    }

    pub(crate) fn case_clause(
        &mut self,
        cl: &CaseClause,
        scr: &Val,
        env: &VEnv,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(Vec<String>, VEnv), Refusal> {
        let mut conds: Vec<String> = Vec::new();
        let mut env2 = env.clone();
        let pat = &cl.pat;
        // D1 (G8): a (tag, payload) parameter value can only be
        // taken apart by a tuple pattern — any other pattern would
        // read its pair code as a plain string (panic) or bind the
        // whole tuple as a scalar, so refuse loudly instead.
        if matches!(scr.ty, Ty::TupleVal(_)) && !matches!(pat, Node::Tuple(_)) {
            return Err(Refusal::new(
                "4014",
                "tuple parameter value needs a tuple pattern in case".to_string(),
            ));
        }
        match pat {
            Node::Var(v) => {
                if v != "_" {
                    let already_bound = if matches!(info.kind.as_str(), "main" | "scalar")
                        && !self.mb_uses && self.spawn_map.is_empty() && self.spawn_pids.is_empty()
                    {
                        env.get(v).and_then(known_case_integer).zip(known_case_integer(scr))
                    } else {
                        None
                    };
                    if let Some((bound, actual)) = already_bound {
                        // A prior binding is a clause test, not a new
                        // assignment. Leave its binding for the guard
                        // and body and test it before existing guards.
                        conds.push(format!("({} == {})", actual, bound));
                    } else {
                        env2.insert(v.clone(), scr.clone());
                    }
                }
            }
            Node::Atom(a) if scr.ty == Ty::Bool && (a == "true" || a == "false") => {
                if a == "true" {
                    conds.push(scr.code.as_str().to_string());
                } else {
                    conds.push(format!("(!{})", scr.code.as_str()));
                }
            }
            Node::Atom(a) => {
                // G14 (C2): the atom code must use the table the
                // scrutinee's value was encoded with. Atom-typed
                // values (parameters, returns, fields, literals)
                // carry the function's input-atom codes; an i64
                // scrutinee holding an atom is a mailbox slot,
                // which carries the module-global code (the same
                // code receive patterns and exit reasons use — see
                // atom_code_global). Using the input code here made
                // `case R of boom` compare a global-coded slot
                // against the input table's code (or its
                // other_atom_code fallback) and never match.
                // G49 (C): a boolean pattern takes the GLOBAL
                // code even for an Atom scrutinee -- true/false never
                // enter the input-atom table, so the input code falls
                // back to other_atom_code (1) for both; the value
                // arrives global-coded (true=1, false=2).
                let code = if scr.ty == Ty::I64 || a == "true" || a == "false" {
                    self.atom_code_global(a)
                } else {
                    self.input_atom_code_pub(info, a)
                };
                conds.push(format!("{} == {}", scr.code.as_str(), code));
            }
            Node::Int(n) => conds.push(format!("{} == {}", scr.code.as_str(), n)),
            Node::Float(f) => {
                conds.push(format!("{} == {}", scr.code.as_str(), float_lit(*f)))
            }
            Node::Tuple(items) => {
                self.case_tuple_pattern(items, &scr, &mut conds, &mut env2, info)?;
            }
            Node::List { items, tail } => {
                self.case_list_pattern(items, tail, &scr, &mut conds, &mut env2, info)?;
            }
            Node::Bin { .. } => {
                return Err(Refusal::new(
                    "4014",
                    "binary pattern in case not supported".to_string(),
                ));
            }
            _ => {
                return Err(Refusal::new(
                    "4014",
                    "unsupported case pattern".to_string(),
                ));
            }
        }
        if let Some(guard) = &cl.guard {
            for t in guard {
                let code = if cl.from_if || cl.integer_case_guards {
                    self.lower_integer_if_test(t, &mut env2, info, dual)?
                } else if let Some(exact) = self.exact_private_mixed_case_guard(t, cl, &env2, info) {
                    exact.to_owned()
                } else {
                    self.lower_guard(t, &mut env2, dual)?
                };
                conds.push(code);
            }
        }
        Ok((conds, env2))
    }

    /// Tuple pattern in a case clause (G4 item 2: case deep patterns).
    ///
    /// The scrutinee must be a struct value:
    /// - `Res` (`{ok, v, err}`): `{ok, P}` checks `.ok`, `{error, P}`
    ///   checks `!.ok`. `P` binds `.v` for `ok`; for `error` only `_`
    ///   or an atom reason is allowed (binding the reason would hand out
    ///   the numeric err code instead of the atom — refused 4014).
    /// - tagged struct (`{tag, v}`): `{Atom, P}` checks `.tag` against
    ///   the producer function's atom code; `P` binds `.v`.
    /// - plain struct (`{f0, f1, ...}`): element-wise Var binding or
    ///   literal checks against `f0`, `f1`, ... .
    /// A nested tuple/list in element position is refused 4014: the
    /// struct fields are scalars and cannot hold a nested value.
    fn case_tuple_pattern(
        &mut self,
        items: &[Node],
        scr: &Val,
        conds: &mut Vec<String>,
        env2: &mut VEnv,
        info: &FnInfo,
    ) -> Result<(), Refusal> {
        // D1 (G8): a tagged-tuple parameter arrives as a (tag,
        // payload) pair. `{Atom, P}` checks the tag code (the
        // callee's input-atom table — the same table the call site
        // encodes the tag with) and binds P to the payload; a `_`
        // tag matches anything. Only 2-tuples with a leading tag
        // atom are supported; anything else is refused loudly.
        if let Ty::TupleVal(ts) = &scr.ty {
            if ts.len() != 2 || ts[0] != Ty::Atom {
                return Err(Refusal::new(
                    "4014",
                    "tuple parameter without a tag atom is not supported in case".to_string(),
                ));
            }
            let pt = ts[1].clone();
            let (tag_code, payload_code) = match &scr.code {
                Code::Pair(t, p) => (t.clone(), p.clone()),
                _ => {
                    return Err(Refusal::new(
                        "4012",
                        "tuple parameter value is not a (tag, payload) pair".to_string(),
                    ))
                }
            };
            if items.len() != 2 {
                return Err(Refusal::new(
                    "4014",
                    "tuple parameter case pattern must have 2 elements".to_string(),
                ));
            }
            match &items[0] {
                Node::Var(v) if v == "_" => {}
                Node::Atom(a) => {
                    let code = self.input_atom_code_pub(info, a);
                    conds.push(format!("{} == {}", tag_code, code));
                }
                _ => {
                    return Err(Refusal::new(
                        "4014",
                        "tuple parameter case pattern must start with an atom or _".to_string(),
                    ))
                }
            }
            let statik_payload = match &scr.statik {
                Some(Value::Tuple(v)) => v.get(1).cloned(),
                _ => None,
            };
            self.case_value_pattern(
                &items[1],
                &payload_code,
                pt,
                statik_payload,
                conds,
                env2,
            )?;
            return Ok(());
        }
        let base = scr.code.as_str().to_string();
        let statik_tuple: Option<Vec<Value>> = match &scr.statik {
            Some(Value::Tuple(v)) => Some(v.clone()),
            _ => None,
        };
        let statik_at = |i: usize| -> Option<Value> {
            statik_tuple.as_ref().and_then(|v| v.get(i).cloned())
        };
        if scr.ty == Ty::Res {
            if items.len() != 2 {
                return Err(Refusal::new(
                    "4014",
                    "Res case pattern must have 2 elements".to_string(),
                ));
            }
            let first = match &items[0] {
                Node::Atom(a) => a.clone(),
                _ => {
                    return Err(Refusal::new(
                        "4014",
                        "Res case pattern must start with ok/error".to_string(),
                    ))
                }
            };
            if first != "ok" && first != "error" {
                return Err(Refusal::new(
                    "4014",
                    "Res case pattern must start with ok/error".to_string(),
                ));
            }
            if first == "ok" {
                conds.push(format!("{}.ok == true", base));
                self.case_value_pattern(&items[1], &format!("{}.v", base), Ty::I64, statik_at(1), conds, env2)?;
            } else {
                conds.push(format!("{}.ok == false", base));
                match &items[1] {
                    Node::Var(v) if v == "_" => {}
                    Node::Var(_) => {
                        return Err(Refusal::new(
                            "4014",
                            "error reason binding in case not supported".to_string(),
                        ))
                    }
                    Node::Atom(reason) => {
                        let code = self.res_err_code(reason);
                        conds.push(format!("{}.err == {}", base, code));
                    }
                    _ => {
                        return Err(Refusal::new(
                            "4014",
                            "unsupported error reason pattern in case".to_string(),
                        ))
                    }
                }
            }
            return Ok(());
        }
        if let Ty::Struct(sname) = &scr.ty {
            let fields = self.struct_fields(sname)?;
            if fields.len() == 2 && fields[0].0 == "tag" {
                // Tagged struct {tag, v}.
                if items.len() != 2 {
                    return Err(Refusal::new(
                        "4014",
                        "tagged case pattern must have 2 elements".to_string(),
                    ));
                }
                match &items[0] {
                    Node::Var(v) if v == "_" => {}
                    Node::Atom(a) => {
                        let code = self.tagged_atom_code(sname, a, info)?;
                        conds.push(format!("{}.tag == {}", base, code));
                    }
                    _ => {
                        return Err(Refusal::new(
                            "4014",
                            "tagged case pattern must start with an atom or _".to_string(),
                        ))
                    }
                }
                self.case_value_pattern(&items[1], &format!("{}.v", base), Ty::I64, statik_at(1), conds, env2)?;
                return Ok(());
            }
            // Plain struct {f0, f1, ...}: element-wise patterns.
            if items.len() != fields.len() {
                return Err(Refusal::new(
                    "4014",
                    "tuple pattern arity differs from struct".to_string(),
                ));
            }
            for (i, pat) in items.iter().enumerate() {
                let (fname, ftype) = fields[i].clone();
                let fcode = format!("{}.{}", base, fname);
                self.case_value_pattern(pat, &fcode, ftype, statik_at(i), conds, env2)?;
            }
            return Ok(());
        }
        Err(Refusal::new(
            "4014",
            "tuple pattern on non-struct value".to_string(),
        ))
    }

    /// Atom code of a tag in a tagged struct: look the producer
    /// function up by its out struct (its atom_codes hold the tag
    /// numbering); fall back to the current function's own codes.
    fn tagged_atom_code(
        &self,
        sname: &str,
        atom: &str,
        info: &FnInfo,
    ) -> Result<i64, Refusal> {
        if let Some((_, c)) = info.atom_codes.iter().find(|(n, _)| n == atom) {
            return Ok(*c);
        }
        for (_, fi) in &self.fns {
            if fi.out_struct.as_deref() == Some(sname) {
                if let Some((_, c)) = fi.atom_codes.iter().find(|(n, _)| n == atom) {
                    return Ok(*c);
                }
            }
        }
        Err(Refusal::new(
            "4014",
            format!("tag atom {} not in producer output", atom),
        ))
    }

    /// One element of a tuple/list pattern: bind a variable, check a
    /// literal, or refuse a nested pattern.
    fn case_value_pattern(
        &mut self,
        pat: &Node,
        code: &str,
        ty: Ty,
        statik: Option<Value>,
        conds: &mut Vec<String>,
        env2: &mut VEnv,
    ) -> Result<(), Refusal> {
        match pat {
            Node::Var(v) => {
                if v != "_" {
                    env2.insert(
                        v.clone(),
                        Val::new(Code::Str(code.to_string()), ty, statik),
                    );
                }
                Ok(())
            }
            Node::Int(n) => {
                if ty == Ty::F64 {
                    conds.push(format!("{} == {}", code, float_lit(*n as f64)));
                } else if ty == Ty::I64 {
                    conds.push(format!("{} == {}", code, n));
                } else {
                    return Err(Refusal::new(
                        "4014",
                        "int pattern on non-numeric value in case".to_string(),
                    ));
                }
                Ok(())
            }
            Node::Float(f) => {
                if ty == Ty::F64 {
                    conds.push(format!("{} == {}", code, float_lit(*f)));
                    Ok(())
                } else {
                    Err(Refusal::new(
                        "4014",
                        "float pattern on non-float value in case".to_string(),
                    ))
                }
            }
            Node::Atom(a) => {
                if ty == Ty::Bool && (a == "true" || a == "false") {
                    conds.push(if a == "true" {
                        code.to_string()
                    } else {
                        format!("(!{})", code)
                    });
                    return Ok(());
                }
                Err(Refusal::new(
                    "4014",
                    "atom pattern on non-atom value in case".to_string(),
                ))
            }
            _ => Err(Refusal::new(
                "4014",
                format!("nested pattern in case not supported ({})", pat.kind()),
            )),
        }
    }

    /// List pattern in a case clause (G4 item 2).
    ///
    /// The scrutinee must be a list value (array + length pair).
    /// `[]` checks length 0; `[P0, ...]` checks exact length;
    /// `[P0, ... | _]` checks length >= n. Elements bind array slots
    /// or check literals. A bound tail (`[H | T]` with `T` used) is
    /// refused 4012: there is no sub-list value to hand out.
    fn case_list_pattern(
        &mut self,
        items: &[Node],
        tail: &Option<Box<Node>>,
        scr: &Val,
        conds: &mut Vec<String>,
        env2: &mut VEnv,
        _info: &FnInfo,
    ) -> Result<(), Refusal> {
        let (et, _) = match &scr.ty {
            Ty::List(e, n) => ((**e).clone(), *n),
            _ => {
                return Err(Refusal::new(
                    "4014",
                    "list pattern on non-list value".to_string(),
                ))
            }
        };
        let (arr, ln) = match &scr.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "list scrutinee is not an array pair".to_string(),
                ))
            }
        };
        let statik_list: Option<Vec<Value>> = match &scr.statik {
            Some(Value::List(v)) => Some(v.clone()),
            _ => None,
        };
        match tail {
            None => conds.push(format!("{} == {}", ln, items.len())),
            Some(t) => match &**t {
                Node::Var(v) if v == "_" => {
                    conds.push(format!("{} >= {}", ln, items.len()))
                }
                Node::Var(_) => {
                    return Err(Refusal::new(
                        "4012",
                        "list tail as value not supported in case".to_string(),
                    ))
                }
                _ => {
                    return Err(Refusal::new(
                        "4014",
                        "unsupported list tail pattern in case".to_string(),
                    ))
                }
            },
        }
        for (j, pat) in items.iter().enumerate() {
            let elem_code = format!("{}[{}]", arr, j);
            let statik = statik_list.as_ref().and_then(|v| v.get(j).cloned());
            self.case_value_pattern(pat, &elem_code, et.clone(), statik, conds, env2)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prebound_integer_proof_requires_a_stable_carrier_and_source_integer_tag() {
        let make = |code: &str, ty, statik| Val::new(Code::Str(code.to_string()), ty, statik);
        assert_eq!(known_case_integer(&make("t1", Ty::I64, Some(Value::Int(-2)))), Some("t1"));
        assert_eq!(known_case_integer(&make("-2", Ty::I64, Some(Value::Int(-2)))), Some("-2"));
        assert_eq!(known_case_integer(&make("seen(-2)", Ty::I64, Some(Value::Int(-2)))), None);
        assert_eq!(known_case_integer(&make("t1", Ty::I64, None)), None);
        assert_eq!(known_case_integer(&make("1", Ty::I64, Some(Value::Atom("true".into())))), None);
        assert_eq!(known_case_integer(&make("-0.0", Ty::F64, Some(Value::Float(-0.0)))), None);
    }
}

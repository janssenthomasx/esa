//! Expression lowering (mirrors Python Translator.lower_expr and
//! _lower_list/_lower_binop/_lower_call/_lower_local_call/_build_struct
//! plus _bind_pattern/_bind_bin_pattern/_bind_bin_segments/_lower_bin/
//! _lower_comp/_lower_lists_sum/_lower_lists_foldl/_lower_send/_lower_try).
use crate::{ Translator, Writer };
use esa_ast::value::{ atom, Env };
use esa_ast::{ Code, Node, Refusal, Ty, Val, Value };
use esa_ast::ty::{ float_lit, py_repr_f64 };
use std::collections::HashMap;

/// Lowering environment: Erlang var name -> lowered value.
pub type VEnv = HashMap<String, Val>;

/// Python str() of an evaluator value (used for cons tails).
pub(crate) fn py_str_value(v: &Value) -> String {
    match v {
        Value::Int(n) => n.to_string(),
        Value::Float(f) => py_repr_f64(*f),
        Value::Atom(a) => format!("('atom', '{}')", a),
        Value::Tuple(items) => {
            let inner: Vec<String> = items.iter().map(py_str_value).collect();
            format!("('tuple', [{}])", inner.join(", "))
        }
        Value::List(items) => {
            let inner: Vec<String> = items.iter().map(py_str_value).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Bytes(bs) => {
            // G31: no Bytes literal exists in SLA (an int array does
            // not coerce to Bytes); render as a bytes_push chain over
            // bytes_new(), verified by /home/ctyun/g31-probe/pushchain.sla.
            let mut s = "bytes_new()".to_string();
            for b in bs {
                s = format!("bytes_push(&{}, {})", s, b);
            }
            s
        }
        Value::Fun(_, _, _) => "<fun>".to_string(),
    }
}


/// G19 (Item 6): render a list element's code as an inline array
/// element. A nested list, a string, or a static binary has a Pair
/// code (its array literal) — calling as_str() on it panicked the
/// emitter (e.g. ["a", "b"] and [[1, 2], [3, 4]] crashed with
/// "Val.code is not a plain string"). A byte-slice element has no
/// inline form and is refused loudly.
pub(crate) fn elem_code(e: &Val) -> Result<String, Refusal> {
    match &e.code {
        Code::Str(s) => Ok(s.clone()),
        Code::Pair(arr, _) => Ok(arr.clone()),
        Code::Slice(..) => Err(Refusal::new(
            "4012",
            "list element has no array form".to_string(),
        )),
    }
}

impl Translator {
    pub fn tmp(&mut self) -> String {
        self.tmp_n += 1;
        format!("t{}", self.tmp_n)
    }

    pub fn atom_code_global(&mut self, name: &str) -> i64 {
        if let Some((_, c)) = self.global_atoms.iter().find(|(n, _)| n == name) {
            return *c;
        }
        let c = self.global_atoms.len() as i64 + 1;
        self.global_atoms.push((name.to_string(), c));
        c
    }

    /// G50 (B): rewrite a static char-list operand to Bytes when the
    /// other side is a record string-field access (element/2 into a
    /// Rec_* struct). The field is stored as Bytes (lower_record_field)
    /// but semantically IS the char list, so `P#person.name == "Ann"`
    /// must compare contents, not fold by term order (Bytes vs List is
    /// never equal there — @test came out literal `false` while the
    /// static value is true). The rewrite lets the bytes_eq path apply.
    /// A BinStr record field is also Bytes-stored and compares by
    /// content too (edge shape, no probe; see RESULT §4). Non-Rec
    /// tuples, dynamic lists and non-printable lists fall through.
    pub(crate) fn record_field_bytes_operand(
        &mut self,
        node: &Node,
        field: &Val,
        other: &mut Val,
        env: &VEnv,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        if field.ty != Ty::Bytes {
            return Ok(());
        }
        let tuple_node = match node {
            Node::Call { module, name, args, .. }
                if name == "element" && args.len() == 2
                    && (module.is_none() || module.as_deref() == Some("erlang")) =>
            {
                &args[1]
            }
            _ => return Ok(()),
        };
        let is_rec = if self.record_tuple_def(tuple_node).is_some() {
            true
        } else if let Node::Var(vname) = tuple_node {
            matches!(
                env.get(vname).map(|v| &v.ty),
                Some(Ty::Struct(s)) if s.starts_with("Rec_")
            )
        } else {
            false
        };
        if !is_rec {
            return Ok(());
        }
        if let Some(Value::List(items)) = &other.statik {
            if items.iter().all(|x| {
                matches!(x, Value::Int(n) if (32..=126).contains(n))
            }) {
                let bytes: Vec<u8> = items
                    .iter()
                    .map(|x| if let Value::Int(n) = x { *n as u8 } else { 0 })
                    .collect();
                let t = self.bytes_from_static(&Value::List(items.clone()), w)?;
                *other = Val::new(
                    Code::Str(t),
                    Ty::Bytes,
                    Some(Value::Bytes(bytes)),
                );
            }
        }
        Ok(())
    }

    pub fn lower_expr(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        want: Option<&Ty>,
    ) -> Result<Val, Refusal> {
        match node {
            Node::Acc => Ok(Val::new(Code::Str("acc".to_string()), Ty::Unknown, None)),
            Node::Int(n) => Ok(Val::new(
                Code::Str(n.to_string()),
                Ty::I64,
                Some(Value::Int(*n)),
            )),
            Node::Float(f) => Ok(Val::new(
                Code::Str(float_lit(*f)),
                Ty::F64,
                Some(Value::Float(*f)),
            )),
            Node::Atom(name) => {
                if name == "true" {
                    return Ok(Val::new(
                        Code::Str("true".to_string()),
                        Ty::Bool,
                        Some(atom("true")),
                    ));
                }
                if name == "false" {
                    return Ok(Val::new(
                        Code::Str("false".to_string()),
                        Ty::Bool,
                        Some(atom("false")),
                    ));
                }
                if let Some(table) = atoms {
                    if let Some((_, c)) = table.iter().find(|(n, _)| n == name) {
                        return Ok(Val::new(
                            Code::Str(c.to_string()),
                            Ty::Atom,
                            Some(atom(name)),
                        ));
                    }
                }
                // G11 Item 2/5: an atom value with no local code
                // table (e.g. an element of a list a function
                // returns, like sentence()'s words) takes the
                // GLOBAL atom code — the only numbering shared
                // across functions (the actor-message precedent).
                // Consumers compare it the same way: list-pattern
                // literal heads and `==` both read the global
                // code, so the value round-trips. A case pattern
                // on a plain atom still uses the enclosing
                // function's input table (known limitation, see
                // RESULT-gate11.md).
                let c = self.atom_code_global(name);
                Ok(Val::new(
                    Code::Str(c.to_string()),
                    Ty::Atom,
                    Some(atom(name)),
                ))
            }
            Node::Var(v) => env
                .get(v)
                .cloned()
                .ok_or_else(|| Refusal::new("4011", format!("unbound variable {}", v))),
            Node::Str(s) => {
                let vals: Vec<Value> = s.chars().map(|c| Value::Int(c as i64)).collect();
                let mut parts: Vec<String> = vals
                    .iter()
                    .map(|v| match v {
                        Value::Int(n) => n.to_string(),
                        _ => unreachable!(),
                    })
                    .collect();
                // G42 (C): a string literal passed to a list
                // parameter pads up to the wanted size (D2: the
                // callee declares the traced size; the length
                // string stays the true length and the padded
                // slots are dead -- the lower_list precedent).
                if let Some(Ty::List(wet, wn)) = want {
                    if **wet == Ty::I64 && *wn > vals.len() {
                        for _ in vals.len()..*wn {
                            parts.push("0".to_string());
                        }
                    }
                }
                // G48: an empty string literal renders as `[]`, which
                // the sa checker cannot type (q_str_empty); emit the
                // repeat form `[0; 0]` (Q4-i64 probe-verified: this
                // literal is typed List(I64, len)). Non-empty literals
                // are unchanged; the G42 padding above already filled
                // `parts` when a size was wanted.
                let arr = if parts.is_empty() {
                    "[0; 0]".to_string()
                } else {
                    format!("[{}]", parts.join(", "))
                };
                Ok(Val::new(
                    Code::Pair(arr, vals.len().to_string()),
                    Ty::List(Box::new(Ty::I64), vals.len()),
                    Some(Value::List(vals)),
                ))
            }
            Node::Tuple(_) => {
                // G14 (C3): a record construction tuple lowers to
                // its Rec_<name> struct literal (see records.rs).
                if self.record_tuple_def(node).is_some() {
                    return self.lower_record_tuple(node, env, w, atoms);
                }
                if let Some(Ty::Struct(name)) = want {
                    let name = name.clone();
                    return self.build_struct(node, env, w, &name);
                }
                Err(Refusal::new(
                    "4012",
                    "tuple literal without a target struct".to_string(),
                ))
            }
            Node::List { .. } => self.lower_list(node, env, w, atoms, want),
            Node::Bin { .. } => self.lower_bin(node, env, w),
            Node::BinOp { op, l, r } => {
                self.lower_binop(op, l, r, env, w, atoms)
            }
            Node::UnOp { op, e } => {
                let v = self.lower_expr(e, env, w, atoms, None)?;
                match op.as_str() {
                    "-" => {
                        let static_neg = match &v.statik {
                            Some(Value::Int(n)) => Some(Value::Int(-n)),
                            Some(Value::Float(f)) => Some(Value::Float(-f)),
                            _ => None,
                        };
                        if v.ty == Ty::F64 {
                            Ok(Val::new(
                                Code::Str(format!("(-{})", v.code.as_str())),
                                Ty::F64,
                                static_neg,
                            ))
                        } else {
                            Ok(Val::new(
                                Code::Str(format!("(-{})", v.code.as_str())),
                                Ty::I64,
                                static_neg,
                            ))
                        }
                    }
                    "not" => Ok(Val::new(
                        Code::Str(format!("(!{})", v.code.as_str())),
                        Ty::Bool,
                        None,
                    )),
                    _ => Err(Refusal::new("4012", "bad unary op".to_string())),
                }
            }
            Node::Call { .. } => self.lower_call(node, env, w, atoms),
            Node::Match { pat, expr } => {
                let v = self.lower_expr(expr, env, w, atoms, None)?;
                self.bind_pattern(pat, &v, env, w, atoms)?;
                Ok(v)
            }
            Node::Case { .. } => Err(Refusal::new(
                "4012",
                "case in expression position is only supported as a match right-hand side (G14)".to_string(),
            )),
            Node::Comp { .. } => self.lower_comp(node, env, w, atoms),
            Node::Begin { body } => {
                let mut v: Option<Val> = None;
                for e in body {
                    v = Some(self.lower_expr(e, env, w, atoms, None)?);
                }
                v.ok_or_else(|| Refusal::new("4012", "empty begin".to_string()))
            }
            Node::Fun { params, body } => {
                // G13 (C7): a fun value. Its body is lowered when
                // the fun is applied (see lower_call); here it is
                // only a static value. The captured env records the
                // static values visible at the definition site.
                let mut fenv = Env::new();
                for (k, v) in env.iter() {
                    if let Some(sv) = &v.statik {
                        fenv.insert(k.clone(), sv.clone());
                    }
                }
                Ok(Val::new(
                    Code::Str(String::new()),
                    Ty::Unknown,
                    Some(Value::Fun(params.clone(), body.clone(), fenv)),
                ))
            }
            Node::FunRef { name, arity } => {
                // G13 (C7): `fun name/arity` as a value resolves to
                // the named function's single clause (the same rule
                // as the higher-order resolve_fun_arg); a
                // multi-clause or unknown function is 4007.
                let key = (name.clone(), *arity as usize);
                let clauses = match self.module.get_func(&key) {
                    Some(c) => c.clone(),
                    None => {
                        return Err(Refusal::new(
                            "4007",
                            format!("fun reference to unknown function {}/{}", name, arity),
                        ))
                    }
                };
                if clauses.len() != 1 {
                    return Err(Refusal::new(
                        "4007",
                        "fun capture of multi-clause function not supported".to_string(),
                    ));
                }
                let mut fenv = Env::new();
                for (k, v) in env.iter() {
                    if let Some(sv) = &v.statik {
                        fenv.insert(k.clone(), sv.clone());
                    }
                }
                Ok(Val::new(
                    Code::Str(String::new()),
                    Ty::Unknown,
                    Some(Value::Fun(
                        clauses[0].args.clone(),
                        clauses[0].body.clone(),
                        fenv,
                    )),
                ))
            }
            Node::Send { .. } => self.lower_send(node, env, w, atoms),
            Node::Receive { .. } => Err(Refusal::new(
                "3002",
                "receive outside actor lowering".to_string(),
            )),
            Node::Try { .. } => self.lower_try(node, env, w, atoms),
            Node::BinStr(_) => Err(Refusal::new("4012", "cannot lower binstr".to_string())),
            Node::BinSeg { .. } => Err(Refusal::new("4012", "cannot lower binseg".to_string())),
        }
    }

    pub(crate) fn lower_binop(
        &mut self,
        op: &str,
        l_node: &Node,
        r_node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        if matches!(op, "andalso" | "orelse" | "and" | "or") {
            let l = self.lower_expr(l_node, env, w, atoms, None)?;
            // G41 C: the right operand of andalso/orelse is
            // short-circuited at runtime, so lowering it eagerly
            // into the same statement block would run its
            // statements (notably a Dual float-form guard) even
            // when the left operand already decides the result
            // (G27 marked the position unsafe and Dual arithmetic
            // there refused 4011). Lower it into a fresh writer
            // instead, without marking the position unsafe: with
            // no statements it inlines as before; with statements
            // it runs behind a branch on the left operand, with a
            // tmp defaulting false for andalso and true for
            // orelse. Deferring the statements is semantically
            // correct for short-circuit operators (the right side
            // must not run when the left decides) and also fixes
            // eager evaluation of any side-effecting right side.
            // `and`/`or` evaluate both sides, so they stay eager.
            // The guard_unsafe field and the expr.rs refusal below
            // stay as a defensive backstop.
            if matches!(op, "andalso" | "orelse") {
                let mut w_r = Writer::new();
                let r = self.lower_expr(r_node, env, &mut w_r, atoms, None)?;
                let sop = if op == "andalso" { "&&" } else { "||" };
                if w_r.lines.is_empty() {
                    return Ok(Val::new(
                        Code::Str(format!(
                            "({} {} {})",
                            l.code.as_str(),
                            sop,
                            r.code.as_str()
                        )),
                        Ty::Bool,
                        None,
                    ));
                }
                let tmp = self.tmp();
                let def = if op == "andalso" { "false" } else { "true" };
                w.w(&format!("let {} = {};", tmp, def));
                let cond = if op == "andalso" {
                    l.code.as_str().to_string()
                } else {
                    format!("(!{})", l.code.as_str())
                };
                w.open(&format!("if ({})", cond));
                w.lines.extend(w_r.lines);
                w.w(&format!("{} = {};", tmp, r.code.as_str()));
                w.close();
                return Ok(Val::new(Code::Str(tmp), Ty::Bool, None));
            }
            let r = self.lower_expr(r_node, env, w, atoms, None)?;
            let sop = if op == "and" { "&&" } else { "||" };
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    sop,
                    r.code.as_str()
                )),
                Ty::Bool,
                None,
            ));
        }
        if matches!(
            op,
            "==" | "/=" | "=:= " | "=:=" | "=/=" | "=<" | "<" | ">" | ">="
        ) {
            let mut l = self.lower_expr(l_node, env, w, atoms, None)?;
            let mut r = self.lower_expr(r_node, env, w, atoms, None)?;
            // G19 (Item 6): a binary literal lowers to a char-list
            // Pair (lower_bin's static path), but its value is a
            // Bytes — normalize a Bin operand node into a Bytes temp
            // (via bytes_from_static) so the Bytes checks below see
            // it. A variable bound to a static binary keeps the
            // char-list type; only dynamic binaries and literals take
            // the bytes_eq path.
            if matches!(l_node, Node::Bin { .. }) {
                if let Ok(Value::Bytes(bs)) = self.ev.ev(l_node, &mut Env::new()) {
                    let t = self.bytes_from_static(&Value::Bytes(bs.clone()), w)?;
                    l = Val::new(Code::Str(t), Ty::Bytes, Some(Value::Bytes(bs)));
                }
            }
            if matches!(r_node, Node::Bin { .. }) {
                if let Ok(Value::Bytes(bs)) = self.ev.ev(r_node, &mut Env::new()) {
                    let t = self.bytes_from_static(&Value::Bytes(bs.clone()), w)?;
                    r = Val::new(Code::Str(t), Ty::Bytes, Some(Value::Bytes(bs)));
                }
            }
            // G50 (B): record string field vs char-list literal —
            // compare contents, not term order (see
            // record_field_bytes_operand).
            self.record_field_bytes_operand(l_node, &l, &mut r, env, w)?;
            self.record_field_bytes_operand(r_node, &r, &mut l, env, w)?;
            let lt = l.ty.clone();
            let rt = r.ty.clone();
            // G19 (Item 6): Bytes equality goes through bytes_eq (a
            // Bytes value has no == form in .sla; calling as_str()
            // on a Bytes operand panicked the emitter, e.g.
            // <<"a">> == <<"a">> crashed). A list operand (Pair/Slice
            // code) likewise has no scalar == form and is refused
            // loudly instead of panicking (e.g. "a" == "b" crashed
            // the same way).
            // G21 (Items 1-2): Bytes ordering goes through bytes_cmp,
            // and a mixed binary/non-binary comparison folds by
            // Erlang term order (bitstring is maximal).
            // G23: Bytes / ByteSlice comparisons live in
            // slice_mat::lower_binary_comparison (moved here
            // from this arm so expr.rs stays under 700 lines).
            if lt == Ty::Bytes || rt == Ty::Bytes
                || matches!(lt, Ty::ByteSlice(..))
                || matches!(rt, Ty::ByteSlice(..))
            {
                return self.lower_binary_comparison(op, l, r, w);
            }
            // G25: a Dual return triple (a call result typed
            // Struct(<Fn>Out)) compares by its fields — see
            // slice_mat::lower_dual_struct_comparison.
            // G46: a Tri return triple compares by its fields
            // instead — see slice_tri::lower_tri_struct_comparison
            // (equality only; Tri ordering refuses 4012 there).
            if self.is_tri_out(&l) || self.is_tri_out(&r) {
                return self.lower_tri_struct_comparison(op, l, r, w);
            }
            if matches!(&lt, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
                || matches!(&rt, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
            {
                return self.lower_dual_struct_comparison(op, l, r, w);
            }
            // G28: element-wise list equality (==, /=) — see
            // list_eq::lower_list_comparison. Anything else on a
            // list operand still refuses 4012 there.
            if matches!(l.code, Code::Pair(..) | Code::Slice(..))
                || matches!(r.code, Code::Pair(..) | Code::Slice(..))
            {
                return self.lower_list_comparison(op, l, r, w, atoms);
            }
            // G24: a Dual-typed operand has no single value to
            // compare — its flag/slots only make sense after a guard
            // discriminates the form. Refuse loudly instead of
            // comparing the flag (the dummy's code).
            if lt == Ty::Dual || rt == Ty::Dual {
                return Err(Refusal::new(
                    "4012",
                    "comparison on dual value not supported".to_string(),
                ));
            }
            // G46: same for a pure-trace Tri value — its istr_
            // flag code is not a value to compare either.
            if lt == Ty::Tri || rt == Ty::Tri {
                return Err(Refusal::new(
                    "4012",
                    "comparison on tri value not supported".to_string(),
                ));
            }
            // G24: a number vs an atom never compares equal (Erlang
            // term order: number < atom). The old path coerced both
            // to i64, so (1.5 as i64) == atom-code read true whenever
            // the code coincided with the truncated float
            // (q_dual_dual's emitted clause 1: 1 == 1). Fold
            // constants instead; Atom-vs-Atom still takes the coerce
            // path below (code equality is correct there).
            if (matches!(lt, Ty::I64 | Ty::F64) && rt == Ty::Atom)
                || (lt == Ty::Atom && matches!(rt, Ty::I64 | Ty::F64))
            {
                let num_left = matches!(lt, Ty::I64 | Ty::F64);
                let c = match op {
                    "==" | "=:= " | "=:" | "=:=" => false,
                    "/=" | "=/=" => true,
                    "<" | "=<" => num_left,
                    ">" | ">=" => !num_left,
                    _ => unreachable!(),
                };
                return Ok(Val::new(
                    Code::Str(c.to_string()),
                    Ty::Bool,
                    None,
                ));
            }
            if matches!(lt, Ty::I64 | Ty::F64) && matches!(rt, Ty::I64 | Ty::F64) {
                let t = if lt == Ty::F64 || rt == Ty::F64 {
                    Ty::F64
                } else {
                    Ty::I64
                };
                l = self.coerce(&l, &t)?;
                r = self.coerce(&r, &t)?;
            } else if lt == Ty::Atom || rt == Ty::Atom {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
            }
            let m = match op {
                "==" => "==",
                "/=" => "!=",
                "=:=" | "=:= " => "==",
                "=/=" => "!=",
                "=<" => "<=",
                "<" => "<",
                ">" => ">",
                ">=" => ">=",
                _ => unreachable!(),
            };
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    m,
                    r.code.as_str()
                )),
                Ty::Bool,
                None,
            ));
        }
        if op == "++" {
            let l = self.lower_expr(l_node, env, w, atoms, None)?;
            let r = self.lower_expr(r_node, env, w, atoms, None)?;
            if let (Some(ls), Some(rs)) = (&l.statik, &r.statik) {
                if let (Value::List(lv), Value::List(rv)) = (ls, rs) {
                    let mut vals = lv.clone();
                    vals.extend(rv.iter().cloned());
                    let et = match &l.ty {
                        Ty::List(e, _) => (**e).clone(),
                        _ => Ty::I64,
                    };
                    let arr = format!(
                        "[{}]",
                        vals.iter().map(py_str_value).collect::<Vec<_>>().join(", ")
                    );
                    return Ok(Val::new(
                        Code::Pair(arr, vals.len().to_string()),
                        Ty::List(Box::new(et), vals.len()),
                        Some(Value::List(vals)),
                    ));
                }
            }
            return Err(Refusal::new("4012", "++ on non-static lists".to_string()));
        }
        if op == "--" {
            return Err(Refusal::new(
                "4012",
                "-- not supported in this subset".to_string(),
            ));
        }
        if matches!(op, "+" | "-" | "*" | "/" | "div" | "rem") {
            let mut l = self.lower_expr(l_node, env, w, atoms, None)?;
            let mut r = self.lower_expr(r_node, env, w, atoms, None)?;
            // G27 (B): a Dual return triple used unguarded in
            // arithmetic (+, -, *, / only; div/rem keep the old
            // 4011): guard the float form at statement level,
            // then use its .f slot as the F64 operand. The call
            // result is already materialized as a let tN temp, so
            // guard and use share one value with no re-evaluation.
            // In a short-circuit position the guard would run even
            // when the value is never used — refuse loudly there.
            if matches!(op, "+" | "-" | "*" | "/")
                && (self.is_dual_out(&l) || self.is_dual_out(&r))
            {
                if self.guard_unsafe > 0 {
                    return Err(Refusal::new(
                        "4011",
                        "unguarded dual arithmetic in short-circuit position not supported"
                            .to_string(),
                    ));
                }
                self.dual_arith_operand(&mut l, w);
                self.dual_arith_operand(&mut r, w);
            }
            if op == "/" {
                l = self.coerce(&l, &Ty::F64)?;
                r = self.coerce(&r, &Ty::F64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} / {})", l.code.as_str(), r.code.as_str())),
                    Ty::F64,
                    None,
                ));
            }
            if op == "div" {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} / {})", l.code.as_str(), r.code.as_str())),
                    Ty::I64,
                    None,
                ));
            }
            if op == "rem" {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} % {})", l.code.as_str(), r.code.as_str())),
                    Ty::I64,
                    None,
                ));
            }
            let t = if l.ty == Ty::F64 || r.ty == Ty::F64 {
                Ty::F64
            } else {
                Ty::I64
            };
            l = self.coerce(&l, &t)?;
            r = self.coerce(&r, &t)?;
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    op,
                    r.code.as_str()
                )),
                t,
                None,
            ));
        }
        Err(Refusal::new("4012", format!("bad binary op {}", op)))
    }

}

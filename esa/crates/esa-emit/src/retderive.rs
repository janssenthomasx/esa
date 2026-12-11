//! Scalar return-type derivation (G11 Item 1).
//!
//! When the trace return is Unknown (deep recursion truncated the
//! trace — see Item 4), derive a scalar function's return type from
//! its clause structure: join the last-expression types across
//! clauses; a bare parameter takes its trace argument type; a
//! self-call contributes Unknown, absorbed by the join. List and
//! non-scalar results are NEVER derived here — only the trace can
//! size them (Item 4) — so any clause deriving a list makes the
//! whole derivation abstain (None), keeping the loud 4012 refusal.
//! The derivation is conservative: anything it cannot prove is
//! Unknown, and a join conflict abstains instead of guessing.
use crate::Translator;
use esa_ast::{FnClause, FnKey, Node, Ty};
use esa_ast::ty::join_types;

impl Translator {
    /// Derive the scalar return type of `key`, or None to abstain
    /// (keep the trace's Unknown and the loud refusal).
    pub(crate) fn derive_scalar_ret(&self, key: &FnKey) -> Option<Ty> {
        let clauses = self.module.get_func(key)?.clone();
        let tr_args: Vec<Ty> = self
            .trace_get(key)
            .map(|t| t.args.clone())
            .unwrap_or_default();
        let mut acc = Ty::Unknown;
        for cl in &clauses {
            let t = self.derive_expr_type(&cl.body[cl.body.len() - 1], key, cl, &tr_args);
            if is_non_scalar(&t) {
                return None;
            }
            acc = join_types(&acc, &t).ok()?;
        }
        if acc == Ty::Unknown {
            return None;
        }
        Some(acc)
    }

    /// Type of an expression for return derivation. Unknown means
    /// "cannot prove"; a non-scalar type means "abstain the whole
    /// derivation" (the caller checks with is_non_scalar).
    fn derive_expr_type(
        &self,
        node: &Node,
        key: &FnKey,
        cl: &FnClause,
        tr_args: &[Ty],
    ) -> Ty {
        match node {
            Node::Int(_) => Ty::I64,
            Node::Float(_) => Ty::F64,
            Node::Atom(_) => Ty::Atom,
            Node::Str(s) => Ty::List(Box::new(Ty::I64), s.chars().count()),
            Node::BinStr(_) => Ty::Bytes,
            Node::Var(v) => self.derive_var_type(v, key, cl, tr_args),
            Node::Call {
                module,
                name,
                args,
            } => {
                if module.is_none() {
                    match name.as_str() {
                        "length" => return Ty::I64,
                        "is_integer" | "is_float" | "is_atom" | "is_list"
                        | "is_tuple" | "is_binary" => return Ty::Atom,
                        // G14 (C2): link-family calls produce
                        // plain scalars — link/unlink/monitor return
                        // 0 / the ref id (i64); process_flag returns
                        // the old flag (boolean). Without this the
                        // derivation abstains, the helper's return
                        // stays Unknown, and sla_type refuses 4012.
                        "link" | "unlink" | "monitor" | "demonitor" => {
                            return Ty::I64;
                        }
                        "process_flag" => return Ty::Atom,
                        _ => {}
                    }
                    let callee: FnKey = (name.clone(), args.len());
                    return self
                        .trace_get(&callee)
                        .map(|t| t.ret.clone())
                        .unwrap_or(Ty::Unknown);
                }
                match (module.as_deref(), name.as_str()) {
                    (Some("io"), "format") => Ty::Atom,
                    (Some("lists"), "sum") => match args.first() {
                        Some(a) => match self.derive_expr_type(a, key, cl, tr_args) {
                            Ty::List(e, _) => (*e).clone(),
                            _ => Ty::Unknown,
                        },
                        None => Ty::Unknown,
                    },
                    // G22 (K4): lists:nth/2 — the element type of the
                    // list argument, when the index is proven an
                    // integer. Without this arm a helper whose body
                    // ends in nth abstains, its return stays Unknown,
                    // and emission fails with the generic 4012
                    // "cannot render type Unknown" instead of reaching
                    // lower_lists_nth's named diagnostics / runtime
                    // bounds check (q_nth_oob, q_nth_static_rt_use).
                    // A non-integer index abstains (keeps today's
                    // refusal path); a non-list argument abstains too.
                    (Some("lists"), "nth") => {
                        let idx_ok = match args.first() {
                            Some(k) => {
                                self.derive_expr_type(k, key, cl, tr_args) == Ty::I64
                            }
                            None => false,
                        };
                        if !idx_ok {
                            Ty::Unknown
                        } else {
                            match args.get(1) {
                                Some(a) => {
                                    match self.derive_expr_type(a, key, cl, tr_args)
                                    {
                                        Ty::List(e, _) => (*e).clone(),
                                        _ => Ty::Unknown,
                                    }
                                }
                                None => Ty::Unknown,
                            }
                        }
                    },
                    _ => Ty::Unknown,
                }
            }
            Node::BinOp { op, l, r } => {
                let lt = self.derive_expr_type(l, key, cl, tr_args);
                let rt = self.derive_expr_type(r, key, cl, tr_args);
                if op == "band" {
                    return if lt == Ty::I64 && rt == Ty::I64 { Ty::I64 } else { Ty::Unknown };
                }
                if is_non_scalar(&lt) {
                    return lt;
                }
                if is_non_scalar(&rt) {
                    return rt;
                }
                match op.as_str() {
                    "==" | "/=" | "=:= " | "=:=" | "=/=" | "=<" | "<" | ">" | ">="
                    | "and" | "or" | "xor" | "andalso" | "orelse" => Ty::Bool,
                    _ => {
                        // arithmetic: a float operand makes a float;
                        // an unknown or atom operand makes it
                        // unprovable (the join across clauses still
                        // recovers the type when another clause pins
                        // it down).
                        if lt == Ty::F64 || rt == Ty::F64 {
                            Ty::F64
                        } else if lt == Ty::Unknown
                            || rt == Ty::Unknown
                            || lt == Ty::Atom
                            || rt == Ty::Atom
                            || lt == Ty::Bool
                            || rt == Ty::Bool
                        {
                            Ty::Unknown
                        } else {
                            Ty::I64
                        }
                    }
                }
            }
            Node::UnOp { op, e } => {
                if matches!(op.as_str(), "+" | "-" | "bnot") {
                    match self.derive_expr_type(e, key, cl, tr_args) {
                        Ty::F64 if op == "-" => Ty::F64,
                        Ty::I64 => Ty::I64,
                        _ => Ty::Unknown,
                    }
                } else {
                    Ty::Unknown
                }
            }
            Node::List { items, tail } => {
                let mut et = Ty::Unknown;
                for x in items {
                    let t = self.derive_expr_type(x, key, cl, tr_args);
                    if is_non_scalar(&t) {
                        return t;
                    }
                    et = join_types(&et, &t).unwrap_or(Ty::Unknown);
                }
                if let Some(t) = tail {
                    let tt = self.derive_expr_type(t, key, cl, tr_args);
                    if let Ty::List(e, _) = tt {
                        et = join_types(&et, &e).unwrap_or(Ty::Unknown);
                    } else if tt != Ty::Unknown {
                        return tt;
                    }
                }
                Ty::List(Box::new(et), items.len())
            }
            Node::Tuple(items) => {
                let mut ts = Vec::new();
                for x in items {
                    ts.push(self.derive_expr_type(x, key, cl, tr_args));
                }
                Ty::TupleVal(ts)
            }
            Node::Match { expr, .. } => self.derive_expr_type(expr, key, cl, tr_args),
            Node::Case { clauses, .. } => {
                let mut acc = Ty::Unknown;
                for bcl in clauses {
                    let t = self.derive_expr_type(
                        &bcl.body[bcl.body.len() - 1],
                        key,
                        cl,
                        tr_args,
                    );
                    if is_non_scalar(&t) {
                        return t;
                    }
                    acc = join_types(&acc, &t).unwrap_or(Ty::Unknown);
                }
                acc
            }
            Node::Begin { body } => {
                self.derive_expr_type(&body[body.len() - 1], key, cl, tr_args)
            }
            Node::Try {
                body,
                of_clauses,
                catch_body,
            } => {
                let b =
                    self.derive_expr_type(&catch_body[catch_body.len() - 1], key, cl, tr_args);
                if is_non_scalar(&b) {
                    return b;
                }
                if of_clauses.is_empty() {
                    let a =
                        self.derive_expr_type(&body[body.len() - 1], key, cl, tr_args);
                    if is_non_scalar(&a) {
                        return a;
                    }
                    return join_types(&a, &b).unwrap_or(Ty::Unknown);
                }
                // G13 (C8): with of-clauses the result is one of
                // the of-bodies (or the catch); join those.
                let mut acc = b;
                for ocl in of_clauses {
                    let t = self.derive_expr_type(
                        &ocl.body[ocl.body.len() - 1],
                        key,
                        cl,
                        tr_args,
                    );
                    if is_non_scalar(&t) {
                        return t;
                    }
                    acc = join_types(&acc, &t).unwrap_or(Ty::Unknown);
                }
                acc
            }
            _ => Ty::Unknown,
        }
    }

    /// Type of a variable for return derivation: a clause parameter
    /// takes its trace argument type; a variable bound by a Match in
    /// the clause body takes the right-hand side's derived type;
    /// anything else (e.g. a list-pattern head/tail binding) is
    /// Unknown — the trace remains the authority there.
    fn derive_var_type(
        &self,
        v: &str,
        _key: &FnKey,
        cl: &FnClause,
        tr_args: &[Ty],
    ) -> Ty {
        for (j, p) in cl.args.iter().enumerate() {
            if let Node::Var(pv) = p {
                if pv == v {
                    return tr_args.get(j).cloned().unwrap_or(Ty::Unknown);
                }
            }
        }
        for stmt in &cl.body {
            if let Node::Match { pat, expr } = stmt {
                if let Node::Var(pv) = &**pat {
                    if pv == v {
                        // The right-hand side is derived without a
                        // clause context for its own variables; a
                        // parameter on the right still resolves via
                        // the clause args above.
                        return self.derive_expr_type(expr, _key, cl, tr_args);
                    }
                }
            }
        }
        Ty::Unknown
    }
}

/// Whether a derived type is non-scalar: a list, struct, tuple,
/// bytes, or dual value must never be produced by return derivation
/// (only the trace can size/name it).
fn is_non_scalar(t: &Ty) -> bool {
    matches!(
        t,
        Ty::List(..)
            | Ty::HeteroList(_)
            | Ty::Struct(_)
            | Ty::Res
            | Ty::TupleVal(_)
            | Ty::Bytes
            | Ty::ByteSlice(..)
            | Ty::Dual
    )
}

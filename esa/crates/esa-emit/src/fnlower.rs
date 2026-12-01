//! Function lowering (mirrors Python Translator._lower_fn and the
//! _lower_scalar_fn/_lower_struct_fn/_lower_listrec_fn/_lower_binctor_fn/
//! _lower_binmatch_fn/_lower_actor_*_fn family plus _lower_body/_lower_stmt/
//! _lower_return/_lower_guard/_lower_case_* helpers).
use crate::expr::VEnv;
use crate::{ node_children, Translator, Writer };
use esa_ast::{ Code, FnClause, FnInfo, FnKey, Node, Refusal, Ty, Val };
use esa_ast::ty::{ float_lit, sla_type };
use std::collections::{ HashMap };

const SLA_KEYWORDS: &[&str] = &[
    "type", "struct", "fn", "let", "if", "else", "while", "for", "return",
    "break", "continue", "import", "test", "true", "false", "panic", "match",
    "as", "in", "is", "and", "or", "not", "mod", "div", "rem", "mut", "pub",
    "use",
];


impl Translator {
    pub fn lower_fn(&mut self, key: &FnKey, out: &mut Writer) -> Result<(), Refusal> {
        let info = self.fn_info(key).clone();
        // G7 item B: an mb-client body lowers with the caller's
        // mailbox in scope ("mb_caller"); any other function lowers
        // with no mailbox in scope (lower_local_call refuses a call
        // to an mb-client from such a function).
        self.mb_caller_var = if self.mb_clients.contains(key) {
            Some("mb_caller".to_string())
        } else {
            None
        };
        // EXPECTED.md: a binary pattern inside a case must be refused
        // as 4014. (Tuple/list case patterns are supported since G4 and
        // handled in case_clause; Python reports 4012 for the old
        // neg_pattern shape — its known limitation — while the Rust
        // port refuses binary patterns as 4014 here.)
        if let Some(clauses) = self.module.get_func(key) {
            for cl in clauses {
                for stmt in &cl.body {
                    Self::check_case_patterns(stmt)?;
                }
            }
        }
        match info.kind.as_str() {
            "scalar" => self.lower_scalar_fn(key, &info, out),
            "struct" => self.lower_struct_fn(key, &info, out),
            "listrec" => self.lower_listrec_fn(key, &info, out),
            "binctor" => self.lower_binctor_fn(key, &info, out),
            "binmatch" => self.lower_binmatch_fn(key, &info, out),
            "actor_server" => self.lower_actor_server_fn(key, &info, out),
            "actor_client" => self.lower_actor_client_fn(key, &info, out),
            _ => Err(Refusal::new(
                "4012",
                format!("unknown fn kind {}", info.kind),
            )),
        }
    }

    /// Recursively check every case expression in a statement tree for
    /// binary patterns (4014, mirroring `_case_clause`). Tuple and list
    /// patterns are NOT refused here since G4: `case_clause` supports
    /// them on struct/list scrutinees and refuses the shapes it cannot
    /// encode itself.
    pub(crate) fn check_case_patterns(node: &Node) -> Result<(), Refusal> {
        if let Node::Case { clauses, .. } = node {
            for cl in clauses {
                match &cl.pat {
                    Node::Bin { .. } => {
                        return Err(Refusal::new(
                            "4014",
                            "binary pattern in case not supported".to_string(),
                        ))
                    }
                    Node::Var(_) | Node::Atom(_) | Node::Int(_) | Node::Float(_)
                    | Node::Tuple(_) | Node::List { .. } => {}
                    _ => {
                        return Err(Refusal::new(
                            "4014",
                            "unsupported case pattern".to_string(),
                        ))
                    }
                }
            }
        }
        for child in crate::node_children(node) {
            Self::check_case_patterns(&child)?;
        }
        Ok(())
    }

    pub(crate) fn sla_name(&self, name: &str) -> String {
        if SLA_KEYWORDS.contains(&name) {
            format!("{}_", name)
        } else {
            name.to_string()
        }
    }

    pub(crate) fn sla_param_names(&self, key: &FnKey, _info: &FnInfo) -> Vec<String> {
        let clauses = self.module.get_func(key).unwrap();
        let mut names = Vec::new();
        for j in 0..clauses[0].args.len() {
            let mut nm: Option<String> = None;
            for cl in clauses {
                if let Node::Var(v) = &cl.args[j] {
                    if v != "_" {
                        nm = Some(v.to_lowercase());
                        break;
                    }
                }
            }
            names.push(match nm {
                Some(n) => self.sla_name(&n),
                None => format!("p{}", j),
            });
        }
        names
    }

    /// Length parameter name for a list parameter `nm` (D2, G8):
    /// the (arr, len) pair is declared `<nm>: [T; N], <nm>_len: i64`.
    pub(crate) fn list_len_name(nm: &str) -> String {
        format!("{}_len", nm)
    }

    /// Tag parameter name for a tagged-tuple parameter `nm` (D1, G8):
    /// the (tag, payload) pair is declared `<nm>_tag: i64, <nm>_v: T`.
    pub(crate) fn tuple_tag_name(nm: &str) -> String {
        format!("{}_tag", nm)
    }

    pub(crate) fn tuple_val_name(nm: &str) -> String {
        format!("{}_v", nm)
    }

    /// Int-slot name for a dual parameter `nm` (G9 L8): the
    /// (flag, int slot, float slot) triple is declared
    /// `is_<nm>: bool, <nm>_i: i64, <nm>_f: f64`.
    pub(crate) fn dual_int_name(nm: &str) -> String {
        format!("{}_i", nm)
    }

    /// Float-slot name for a dual parameter `nm` (G9 L8).
    pub(crate) fn dual_float_name(nm: &str) -> String {
        format!("{}_f", nm)
    }

    /// The type guard this clause pins on `var`, if any: scans the
    /// clause guard for `is_integer(var)` / `is_float(var)` (G9 L8).
    /// A clause with no type guard on the var returns None; the var
    /// is then left unbound in the clause env, so any use of it is
    /// refused 4011 ("unbound variable") by the ordinary lowering
    /// path instead of silently reading the wrong slot.
    pub(crate) fn clause_dual_kind(cl: &FnClause, var: &str) -> Option<&'static str> {
        fn walk(node: &Node, var: &str) -> Option<&'static str> {
            if let Node::Call { module, name, args } = node {
                if module.is_none() && (name == "is_integer" || name == "is_float") {
                    if let Some(Node::Var(v)) = args.first() {
                        if v == var {
                            return Some(if name == "is_integer" {
                                "is_integer"
                            } else {
                                "is_float"
                            });
                        }
                    }
                }
            }
            for child in node_children(node) {
                if let Some(k) = walk(&child, var) {
                    return Some(k);
                }
            }
            None
        }
        let guard = cl.guard.as_ref()?;
        for t in guard {
            if let Some(k) = walk(t, var) {
                return Some(k);
            }
        }
        None
    }

    pub(crate) fn sla_params(&self, key: &FnKey, info: &FnInfo) -> Result<Vec<(String, String)>, Refusal> {
        let names = self.sla_param_names(key, info);
        let mut params = Vec::new();
        for (j, nm) in names.iter().enumerate() {
            if info.is_int_param(j).is_some() {
                // G9 (L8): a dual parameter travels as a triple —
                // the flag plus one slot per type. The old single
                // slot took its type from the last-appearing guard,
                // so a float value arrived as 0 in an i64 slot.
                params.push((format!("is_{}", nm), "bool".to_string()));
                params.push((Self::dual_int_name(nm), "i64".to_string()));
                params.push((Self::dual_float_name(nm), "f64".to_string()));
            } else {
                let t = info
                    .param_types
                    .get(j)
                    .cloned()
                    .unwrap_or(Ty::I64);
                match &t {
                    // D2 (G8): a list parameter travels as (arr, len)
                    // — the call site already pushes the pair (see
                    // lower_local_call); the signature declares both.
                    Ty::List(_, _) => {
                        params.push((nm.clone(), sla_type(&t)?));
                        params.push((Self::list_len_name(nm), "i64".to_string()));
                    }
                    // D1 (G8): a tagged-tuple parameter travels as
                    // (tag, payload) — the call site pushes the tag
                    // code plus the payload (see lower_local_call).
                    Ty::TupleVal(ts)
                        if ts.len() == 2 && ts[0] == Ty::Atom =>
                    {
                        params.push((Self::tuple_tag_name(nm), "i64".to_string()));
                        params.push((Self::tuple_val_name(nm), sla_type(&ts[1])?));
                    }
                    _ => params.push((nm.clone(), sla_type(&t)?)),
                }
            }
        }
        Ok(params)
    }

    pub(crate) fn ret_want(&self, info: &FnInfo) -> Option<Ty> {
        if matches!(info.out_scheme.as_deref(), Some("tagged") | Some("plain")) {
            if let Some(s) = &info.out_struct {
                return Some(Ty::Struct(s.clone()));
            }
        }
        None
    }

    pub fn default_return_expr(&mut self, info: &FnInfo) -> String {
        let rt = info.ret_type.clone();
        if let Some(Ty::Struct(sname)) = &rt {
            let fields = self.struct_fields(sname).unwrap_or_default();
            let inits: Vec<String> = fields
                .iter()
                .map(|(fname, ftype)| format!("{}: {}", fname, self.zero_expr(ftype)))
                .collect();
            return format!("{} {{ {} }}", sname, inits.join(", "));
        }
        if let Some(Ty::Res) = rt {
            return "Res { ok: false, v: 0, err: 0 }".to_string();
        }
        if let Some(Ty::Bytes) = rt {
            return "bytes_new()".to_string();
        }
        if let Some(Ty::F64) = rt {
            return "0.0".to_string();
        }
        if let Some(Ty::Bool) = rt {
            return "false".to_string();
        }
        "0".to_string()
    }

    pub(crate) fn lower_scalar_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        let mut params = self.sla_params(key, info)?;
        let names = self.sla_param_names(key, info);
        // G7 item B: an mb-client takes the caller's mailbox as an
        // extra trailing parameter (mb_caller_var is set by lower_fn).
        if self.mb_clients.contains(key) {
            params.push(("mb_caller".to_string(), "SimMailbox".to_string()));
        }
        // G7 item B: an mb-client returns MbRet { v, mb } (the
        // received value plus the updated caller mailbox), not the
        // plain i64 the Erlang trace reports.
        let ret = if self.mb_clients.contains(key) {
            "MbRet".to_string()
        } else {
            match &info.ret_type {
                Some(t) => sla_type(t)?,
                None => "i64".to_string(),
            }
        };
        let sig = params
            .iter()
            .map(|(n, t)| format!("{}: {}", n, t))
            .collect::<Vec<_>>()
            .join(", ");
        out.open(&format!("fn {}({}) -> {}", key.0, sig, ret));
        for (ci, cl) in clauses.iter().enumerate() {
            let (mut env, dual) = self.scalar_clause_env(key, info, cl, &names);
            let conds = self.scalar_clause_conds(key, info, cl, &mut env, &dual, &names)?;
            let is_last = ci == clauses.len() - 1;
            if conds.is_empty() && is_last {
                self.lower_body(&cl.body, &mut env.clone(), out, info, &dual)?;
            } else {
                out.open(&format!(
                    "if {}",
                    if conds.is_empty() {
                        "true".to_string()
                    } else {
                        conds.join(" && ")
                    }
                ));
                self.lower_body(&cl.body, &mut env.clone(), out, info, &dual)?;
                out.close();
            }
        }
        if !self.clause_is_catchall(&clauses[clauses.len() - 1]) {
            let p = self.panic();
            out.w(&format!("panic({});", p));
            let d = self.default_return_expr(info);
            // G7 item B: the catch-all fallback is a function return,
            // so an mb-client wraps it in MbRet.
            let d = self.mb_ret_wrap(info, &d);
            out.w(&format!("return {};", d));
        }
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn scalar_clause_env(
        &self,
        _key: &FnKey,
        info: &FnInfo,
        cl: &FnClause,
        names: &[String],
    ) -> (VEnv, HashMap<String, String>) {
        let mut env: VEnv = HashMap::new();
        let mut dual: HashMap<String, String> = HashMap::new();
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
        (env, dual)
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

    pub(crate) fn input_atom_code_pub(&self, info: &FnInfo, atom_name: &str) -> i64 {
        info.input_atom_code(atom_name)
    }

    pub(crate) fn clause_is_catchall(&self, cl: &FnClause) -> bool {
        if cl.guard.is_some() {
            return false;
        }
        cl.args.iter().all(|p| matches!(p, Node::Var(_)))
    }

    pub fn lower_guard(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        if let Node::Call { module, name, args } = node {
            if module.is_none() && (name == "is_integer" || name == "is_float") {
                if let Node::Var(a) = &args[0] {
                    if let Some(d) = dual.get(a) {
                        // The dual flag `is_<param>` means "the value is
                        // an integer": is_integer reads it directly,
                        // is_float reads its negation. (G4: describe/1
                        // has is_float as its first clause and
                        // is_integer as its second; without the negation
                        // both lowered to `if is_x` and the float clause
                        // was unreachable, so @test panicked 107.)
                        if name == "is_integer" {
                            return Ok(d.clone());
                        }
                        return Ok(format!("(!{})", d));
                    }
                    if let Some(v) = env.get(a) {
                        if name == "is_integer" {
                            return Ok(if v.ty == Ty::I64 {
                                "true".to_string()
                            } else {
                                "false".to_string()
                            });
                        }
                        return Ok(if v.ty == Ty::F64 {
                            "true".to_string()
                        } else {
                            "false".to_string()
                        });
                    }
                    return Err(Refusal::new(
                        "4011",
                        "type test on unknown var".to_string(),
                    ));
                }
                return Err(Refusal::new(
                    "4011",
                    "type test on unknown var".to_string(),
                ));
            }
            if module.is_none() {
                return Err(Refusal::new(
                    "4003",
                    format!("guard call {} not supported", name),
                ));
            }
        }
        if let Node::BinOp { op, l, r } = node {
            if op == "and" || op == "andalso" {
                let ls = self.lower_guard(l, env, dual)?;
                let rs = self.lower_guard(r, env, dual)?;
                return Ok(format!("({} && {})", ls, rs));
            }
            if op == "or" || op == "orelse" {
                let ls = self.lower_guard(l, env, dual)?;
                let rs = self.lower_guard(r, env, dual)?;
                return Ok(format!("({} || {})", ls, rs));
            }
            let mut w2 = Writer::new();
            let mut l = self.lower_expr(l, env, &mut w2, None, None)?;
            let mut w3 = Writer::new();
            let mut r = self.lower_expr(r, env, &mut w3, None, None)?;
            if matches!(l.ty, Ty::I64 | Ty::F64) && matches!(r.ty, Ty::I64 | Ty::F64) {
                let t = if l.ty == Ty::F64 || r.ty == Ty::F64 {
                    Ty::F64
                } else {
                    Ty::I64
                };
                l = self.coerce(&l, &t)?;
                r = self.coerce(&r, &t)?;
            }
            let m = match op.as_str() {
                "==" => "==",
                "/=" => "!=",
                "=:= " => "==",
                "=:=" => "==",
                "=/=" => "!=",
                "=<" => "<=",
                "<" => "<",
                ">" => ">",
                ">=" => ">=",
                _ => {
                    return Err(Refusal::new(
                        "4003",
                        "unsupported guard expression".to_string(),
                    ));
                }
            };
            return Ok(format!(
                "({} {} {})",
                l.code.as_str(),
                m,
                r.code.as_str()
            ));
        }
        if let Node::UnOp { op, e } = node {
            if op == "not" {
                let s = self.lower_guard(e, env, dual)?;
                return Ok(format!("(!{})", s));
            }
        }
        Err(Refusal::new(
            "4003",
            "unsupported guard expression".to_string(),
        ))
    }

    pub(crate) fn lower_body(
        &mut self,
        body: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        for stmt in &body[..body.len() - 1] {
            self.lower_stmt(stmt, env, w, info, dual)?;
        }
        self.lower_return(&body[body.len() - 1], env, w, info, dual)
    }


}

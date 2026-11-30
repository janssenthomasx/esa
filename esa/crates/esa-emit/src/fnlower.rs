//! Function lowering (mirrors Python Translator._lower_fn and the
//! _lower_scalar_fn/_lower_struct_fn/_lower_listrec_fn/_lower_binctor_fn/
//! _lower_binmatch_fn/_lower_actor_*_fn family plus _lower_body/_lower_stmt/
//! _lower_return/_lower_guard/_lower_case_* helpers).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ Code, FnClause, FnInfo, FnKey, Node, Refusal, Ty, Val, Value };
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

    pub(crate) fn sla_params(&self, key: &FnKey, info: &FnInfo) -> Result<Vec<(String, String)>, Refusal> {
        let names = self.sla_param_names(key, info);
        let mut params = Vec::new();
        for (j, nm) in names.iter().enumerate() {
            if let Some(kind) = info.is_int_param(j) {
                params.push((format!("is_{}", nm), "bool".to_string()));
                params.push((
                    nm.clone(),
                    if kind == "is_integer" {
                        "i64".to_string()
                    } else {
                        "f64".to_string()
                    },
                ));
            } else {
                let t = info
                    .param_types
                    .get(j)
                    .cloned()
                    .unwrap_or(Ty::I64);
                params.push((nm.clone(), sla_type(&t)?));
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
        let params = self.sla_params(key, info)?;
        let names = self.sla_param_names(key, info);
        let ret = match &info.ret_type {
            Some(t) => sla_type(t)?,
            None => "i64".to_string(),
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
            if let Some(_kind) = info.is_int_param(j) {
                let var_name = match p {
                    Node::Var(v) => v.clone(),
                    _ => nm.clone(),
                };
                dual.insert(var_name, format!("is_{}", nm));
                if let Node::Var(v) = p {
                    if v != "_" {
                        let t = if info.is_int_param(j).unwrap() == "is_integer" {
                            Ty::I64
                        } else {
                            Ty::F64
                        };
                        env.insert(
                            v.clone(),
                            Val::new(Code::Str(nm.clone()), t, None),
                        );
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
                    env.insert(v.clone(), Val::new(Code::Str(nm.clone()), t, None));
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

    pub fn lower_stmt(
        &mut self,
        stmt: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        if let Node::Match { pat, expr } = stmt {
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            return Ok(());
        }
        if let Node::Call { module, name, .. } = stmt {
            if module.as_deref() == Some("io") && name == "format" {
                self.lower_print_stmt(stmt, env, w, info, None)?;
                return Ok(());
            }
        }
        if let Node::Case { .. } = stmt {
            self.lower_case_stmt(stmt, env, w, info, dual)?;
            return Ok(());
        }
        if let Node::Send { .. } = stmt {
            let atoms = info.atom_codes.clone();
            self.lower_expr(stmt, env, w, Some(&atoms), None)?;
            return Ok(());
        }
        if let Node::Receive { clauses, after } = stmt {
            if self.mb_uses {
                if self.mb_in_main {
                    self.lower_mb_receive_main(clauses, after, env, w, info, dual)?;
                } else {
                    return Err(Refusal::new(
                        "3003",
                        "receive in non-main function not supported when module uses mailboxes"
                            .to_string(),
                    ));
                }
                return Ok(());
            }
            if after.is_some() {
                // A receive with `after` in a client/scalar function:
                // the parser accepts it (Stage 1) but collect_mb only
                // scans main/servers, so this module is not an mb
                // module. Refuse loudly instead of silently dropping
                // the after (3003).
                return Err(Refusal::new(
                    "3003",
                    "receive with after outside mailbox subset".to_string(),
                ));
            }
            if clauses.len() != 1 {
                return Err(Refusal::new(
                    "3002",
                    "multi-clause receive outside sim subset".to_string(),
                ));
            }
            for st in &clauses[0].body {
                self.lower_stmt(st, env, w, info, dual)?;
            }
            return Ok(());
        }
        let atoms = info.atom_codes.clone();
        let v = self.lower_expr(stmt, env, w, Some(&atoms), None)?;
        if matches!(stmt, Node::Call { .. }) {
            w.w(&format!("{};", v.code.as_str()));
        }
        Ok(())
    }

    pub(crate) fn lower_return(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        if let Node::Case { .. } = node {
            self.lower_case_return(node, env, w, info, dual)?;
            return Ok(());
        }
        if let Node::Match { pat, expr } = node {
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            let code = self.ret_code(&v, info)?;
            w.w(&format!("return {};", code));
            return Ok(());
        }
        let code = self.lower_return_value(node, env, w, info, dual)?;
        w.w(&format!("return {};", code));
        Ok(())
    }

    pub(crate) fn ret_code(&mut self, v: &Val, info: &FnInfo) -> Result<String, Refusal> {
        let scheme = info.out_scheme.clone().unwrap_or_else(|| "scalar".to_string());
        if matches!(scheme.as_str(), "res" | "tagged" | "plain") {
            return Ok(v.code.as_str().to_string());
        }
        if scheme == "atom" {
            if let Some(Value::Atom(a)) = &v.statik {
                if let Some((_, c)) = info.atom_codes.iter().find(|(n, _)| n == a) {
                    return Ok(c.to_string());
                }
            }
            return Ok(v.code.as_str().to_string());
        }
        if let Some(rt) = &info.ret_type {
            let rt = rt.clone();
            return Ok(self.coerce(v, &rt)?.code.as_str().to_string());
        }
        Ok(v.code.as_str().to_string())
    }

    pub(crate) fn lower_return_value(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        let _ = dual;
        let scheme = info.out_scheme.clone().unwrap_or_else(|| "scalar".to_string());
        let atoms = info.atom_codes.clone();
        if let Node::Tuple(_) = node {
            if matches!(scheme.as_str(), "res" | "tagged" | "plain") {
                return self.build_return_struct(node, env, w, info, Some(&atoms));
            }
            if scheme == "scalar" {
                return Err(Refusal::new(
                    "4012",
                    "tuple return in scalar function".to_string(),
                ));
            }
        }
        if let Node::Atom(a) = node {
            if matches!(scheme.as_str(), "tagged" | "atom") {
                let code = info
                    .atom_codes
                    .iter()
                    .find(|(n, _)| n == a)
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                if scheme == "tagged" {
                    return Ok(format!(
                        "{} {{ tag: {}, v: 0 }}",
                        info.out_struct.as_ref().unwrap(),
                        code
                    ));
                }
                return Ok(code.to_string());
            }
        }
        let want = self.ret_want(info);
        let mut v = self.lower_expr(node, env, w, Some(&atoms), want.as_ref())?;
        if let Some(rt) = &info.ret_type {
            let rt = rt.clone();
            v = self.coerce(&v, &rt)?;
        }
        Ok(v.code.as_str().to_string())
    }

    pub(crate) fn build_return_struct(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<String, Refusal> {
        let scheme = info.out_scheme.clone().unwrap_or_default();
        let items = match node {
            Node::Tuple(items) => items,
            _ => unreachable!(),
        };
        if scheme == "res" {
            let first = &items[0];
            if !matches!(first, Node::Atom(_)) {
                return Err(Refusal::new(
                    "4012",
                    "Res result must start with ok/error".to_string(),
                ));
            }
            let first_name = match first {
                Node::Atom(a) => a.clone(),
                _ => unreachable!(),
            };
            if first_name == "ok" {
                let mut vv = self.lower_expr(&items[1], env, w, atoms, None)?;
                vv = self.coerce(&vv, &Ty::I64)?;
                return Ok(format!("Res {{ ok: true, v: {}, err: 0 }}", vv.code.as_str()));
            }
            if first_name == "error" {
                let r = &items[1];
                if let Node::Atom(reason) = r {
                    let code = self.res_err_code(reason);
                    return Ok(format!(
                        "Res {{ ok: false, v: 0, err: {} }}",
                        code
                    ));
                }
                return Err(Refusal::new(
                    "4012",
                    "error reason must be an atom".to_string(),
                ));
            }
            return Err(Refusal::new("4012", "bad Res first atom".to_string()));
        }
        if scheme == "tagged" {
            let first = &items[0];
            if !matches!(first, Node::Atom(_)) {
                return Err(Refusal::new(
                    "4012",
                    "tagged result must start with an atom".to_string(),
                ));
            }
            let first_name = match first {
                Node::Atom(a) => a.clone(),
                _ => unreachable!(),
            };
            let code = info
                .atom_codes
                .iter()
                .find(|(n, _)| n == &first_name)
                .map(|(_, c)| *c)
                .unwrap_or(0);
            let mut vv = self.lower_expr(&items[1], env, w, atoms, None)?;
            vv = self.coerce(&vv, &Ty::I64)?;
            return Ok(format!(
                "{} {{ tag: {}, v: {} }}",
                info.out_struct.as_ref().unwrap(),
                code,
                vv.code.as_str()
            ));
        }
        if scheme == "plain" {
            let fields = self.struct_fields(info.out_struct.as_ref().unwrap())?;
            let mut parts: Vec<String> = Vec::new();
            for (i, (fname, ftype)) in fields.iter().enumerate() {
                let mut vv = self.lower_expr(&items[i], env, w, atoms, None)?;
                vv = self.coerce(&vv, ftype)?;
                parts.push(format!("{}: {}", fname, vv.code.as_str()));
            }
            return Ok(format!(
                "{} {{ {} }}",
                info.out_struct.as_ref().unwrap(),
                parts.join(", ")
            ));
        }
        Err(Refusal::new(
            "4012",
            "bad return struct scheme".to_string(),
        ))
    }

}

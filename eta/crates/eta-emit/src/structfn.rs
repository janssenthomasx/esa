//! Struct-kind function lowering (mirrors Python
//! _lower_struct_fn/_struct_clause_conds/_struct_clause_env/
//! _struct_pattern_env).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use eta_ast::{ Code, Cond, FnClause, FnInfo, FnKey, Node, PathStep, Refusal, Ty, Val, Value, VarMapEntry };
use eta_ast::ty::{ py_repr_f64, sla_type };
use std::collections::{ HashMap };

impl Translator {
    pub(crate) fn lower_struct_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        let ret = match &info.ret_type {
            Some(t) => sla_type(t)?,
            None => "i64".to_string(),
        };
        out.open(&format!(
            "fn {}(inp: {}) -> {}",
            key.0,
            info.in_struct.as_ref().unwrap(),
            ret
        ));
        for (ci, cl) in clauses.iter().enumerate() {
            let conds = self.struct_clause_conds(key, info, ci, cl)?;
            let env = self.struct_clause_env(key, info, ci);
            let is_last = ci == clauses.len() - 1;
            if conds.is_empty() && is_last {
                self.lower_body(&cl.body, &mut env.clone(), out, info, &HashMap::new())?;
            } else {
                out.open(&format!(
                    "if {}",
                    if conds.is_empty() {
                        "true".to_string()
                    } else {
                        conds.join(" && ")
                    }
                ));
                self.lower_body(&cl.body, &mut env.clone(), out, info, &HashMap::new())?;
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

    pub(crate) fn struct_clause_conds(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        ci: usize,
        cl: &FnClause,
    ) -> Result<Vec<String>, Refusal> {
        let conds_list = self.clause_conds.get(ci).cloned().unwrap_or_default();
        let mut conds: Vec<String> = Vec::new();
        for c in &conds_list {
            match c {
                Cond::Tag(n) => conds.push(format!("inp.tag == {}", n)),
                Cond::LenEq(name, n) => conds.push(format!("inp.{} == {}", name, n)),
                Cond::LenGe(name, n) => conds.push(format!("inp.{} >= {}", name, n)),
                Cond::HeadEq(name, j, v) => {
                    let vs = match v {
                        Value::Int(n) => n.to_string(),
                        Value::Float(f) => (*f as i64).to_string(),
                        _ => "?".to_string(),
                    };
                    conds.push(format!("inp.{}[{}] == {}", name, j, vs));
                }
                Cond::HeadAtomEq(name, j, a) => {
                    let code = self.atom_code_global(a);
                    conds.push(format!("inp.{}[{}] == {}", name, j, code));
                }
                Cond::LitEq(name, v) => {
                    let vs = match v {
                        Value::Int(n) => n.to_string(),
                        Value::Float(f) => py_repr_f64(*f),
                        _ => "?".to_string(),
                    };
                    conds.push(format!("inp.{} == {}", name, vs));
                }
                Cond::AtomEq(name, a) => {
                    let code = self.atom_code_global(a);
                    conds.push(format!("inp.{} == {}", name, code));
                }
            }
        }
        if let Some(guard) = &cl.guard {
            let mut env = self.struct_clause_env(key, info, ci);
            for t in guard {
                conds.push(self.lower_guard(t, &mut env, &HashMap::new())?);
            }
        }
        Ok(conds)
    }

    pub(crate) fn struct_clause_env(&self, key: &FnKey, info: &FnInfo, ci: usize) -> VEnv {
        let mut env: VEnv = HashMap::new();
        let mut path_to_field: Vec<(Vec<PathStep>, (String, Ty))> = Vec::new();
        if let Some((_, fields)) = self.in_fields.iter().find(|(k, _)| k == key) {
            for f in fields {
                path_to_field.push((f.path.clone(), (f.name.clone(), f.ty.clone().unwrap())));
            }
        }
        let clauses = self.module.get_func(key).unwrap();
        let pat = &clauses[ci].args[0];
        self.struct_pattern_env(pat, &[], &path_to_field, &mut env);
        for (var, entry) in &info.clause_varmaps[ci] {
            match entry {
                VarMapEntry::Whole => {
                    env.insert(
                        var.clone(),
                        Val::new(Code::Str("inp".to_string()), Ty::Unknown, None),
                    );
                }
                VarMapEntry::Head(fname, idx, et) => {
                    env.insert(
                        var.clone(),
                        Val::new(
                            Code::Str(format!("inp.{}[{}]", fname, idx)),
                            et.clone(),
                            None,
                        ),
                    );
                }
            }
        }
        env
    }

    pub(crate) fn struct_pattern_env(
        &self,
        pat: &Node,
        path: &[PathStep],
        path_to_field: &[(Vec<PathStep>, (String, Ty))],
        env: &mut VEnv,
    ) {
        match pat {
            Node::Var(v) => {
                if v == "_" {
                    return;
                }
                if let Some((_, (nm, tp))) =
                    path_to_field.iter().find(|(p, _)| p.as_slice() == path)
                {                    env.insert(
                        v.clone(),
                        Val::new(Code::Str(format!("inp.{}", nm)), tp.clone(), None),
                    );
                } else if path.is_empty() {
                    env.insert(
                        v.clone(),
                        Val::new(Code::Str("inp".to_string()), Ty::Unknown, None),
                    );
                }
            }
            Node::Tuple(items) => {
                for (i, item) in items.iter().enumerate() {
                    let mut sub = path.to_vec();
                    sub.push(PathStep::Idx(i));
                    self.struct_pattern_env(item, &sub, path_to_field, env);
                }
            }
            Node::List { items, .. } => {
                for (j, item) in items.iter().enumerate() {
                    let mut sub = path.to_vec();
                    sub.push(PathStep::HeadIdx(j));
                    self.struct_pattern_env(item, &sub, path_to_field, env);
                }
            }
            _ => {}
        }
    }

}

//! Binary ctor/match function lowering (mirrors Python
//! _lower_binctor_fn/_lower_binmatch_fn/_bind_pattern_vars).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ Code, FnInfo, FnKey, Node, Refusal, Ty, Val };
use esa_ast::ty::{ sla_type };
use std::collections::{ HashMap };

impl Translator {
    pub(crate) fn lower_binctor_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        let ret = match &info.ret_type {
            Some(t) => sla_type(t)?,
            None => "Bytes".to_string(),
        };
        let params = self.sla_params(key, info)?;
        let names = self.sla_param_names(key, info);
        let sig = params
            .iter()
            .map(|(n, t)| format!("{}: {}", n, t))
            .collect::<Vec<_>>()
            .join(", ");
        out.open(&format!("fn {}({}) -> {}", key.0, sig, ret));
        for (ci, cl) in clauses.iter().enumerate() {
            let (mut env, dual, tails) = self.scalar_clause_env(key, info, cl, &names)?;
            let conds = self.scalar_clause_conds(key, info, cl, &mut env, &dual, &names)?;
            let is_last = ci == clauses.len() - 1;
            if conds.is_empty() && is_last {
                self.emit_tail_copies(&tails, &mut env, out);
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
                self.emit_tail_copies(&tails, &mut env, out);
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

    pub(crate) fn lower_binmatch_fn(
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
        let names = self.sla_param_names(key, info);
        let mut params: Vec<String> = Vec::new();
        for (j, nm) in names.iter().enumerate() {
            let t = info.param_types.get(j).cloned();
            if let Some(Ty::Bytes) = t {
                params.push(format!("{}: Bytes", nm));
            } else {
                let t = t.ok_or_else(|| {
                    Refusal::new("4012", "cannot render type None".to_string())
                })?;
                params.push(format!("{}: {}", nm, sla_type(&t)?));
            }
        }
        let sig = params.join(", ");
        out.open(&format!("fn {}({}) -> {}", key.0, sig, ret));
        let mut last_had_conds = false;
        for (ci, cl) in clauses.iter().enumerate() {
            let mut env: VEnv = HashMap::new();
            for (j, p) in cl.args.iter().enumerate() {
                let nm = &names[j];
                if let Node::Var(v) = p {
                    if v != "_" {
                        let t = info
                            .param_types
                            .get(j)
                            .cloned()
                            .unwrap_or(Ty::Unknown);
                        env.insert(
                            v.clone(),
                            Val::new(Code::Str(nm.clone()), t, None),
                        );
                    }
                }
            }
            for (j, p) in cl.args.iter().enumerate() {
                if let Node::Bin { .. } = p {
                    let atoms = info.atom_codes.clone();
                    let pv = Val::new(
                        Code::Str(names[j].clone()),
                        Ty::Bytes,
                        None,
                    );
                    self.bind_bin_segments(p, &pv, &mut env, out, Some(&atoms))?;
                }
            }
            let is_last = ci == clauses.len() - 1;
            let mut conds: Vec<String> = Vec::new();
            if let Some(guard) = &cl.guard {
                for t in guard {
                    conds.push(self.lower_guard(t, &mut env, &HashMap::new())?);
                }
            }
            if is_last {
                last_had_conds = !conds.is_empty();
            }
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
        if last_had_conds && !self.clause_is_catchall(&clauses[clauses.len() - 1]) {
            let p = self.panic();
            out.w(&format!("panic({});", p));
            let d = self.default_return_expr(info);
            out.w(&format!("return {};", d));
        }
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn bind_pattern_vars(&self, pat: &Node, env: &mut VEnv) {
        match pat {
            Node::Var(v) => {
                if v != "_" {
                    env.insert(
                        v.clone(),
                        Val::new(Code::Str(v.clone()), Ty::Unknown, None),
                    );
                }
            }
            Node::Tuple(items) => {
                for it in items {
                    self.bind_pattern_vars(it, env);
                }
            }
            // Python's list/bin branches read keys ('elems'/'val') the
            // parser never produces, so they bind nothing; mirrored.
            Node::List { .. } | Node::Bin { .. } => {}
            _ => {}
        }
    }

}

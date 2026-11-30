//! Case lowering (mirrors Python _lower_case_return/
//! _lower_case_stmt/_case_clause).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use eta_ast::{ CaseClause, FnInfo, Node, Refusal, Ty, Val };
use eta_ast::ty::{ float_lit };
use std::collections::{ HashMap };

impl Translator {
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
        let atoms = info.atom_codes.clone();
        let scr = self.lower_expr(expr, env, w, Some(&atoms), None)?;
        for cl in clauses {
            let (conds, mut env2) = self.case_clause(cl, &scr, env, info, dual)?;
            w.open(&format!(
                "if {}",
                if conds.is_empty() {
                    "true".to_string()
                } else {
                    conds.join(" && ")
                }
            ));
            self.lower_body(&cl.body, &mut env2, w, info, dual)?;
            w.close();
        }
        let p = self.panic();
        w.w(&format!("panic({});", p));
        let d = self.default_return_expr(info);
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
        let atoms = info.atom_codes.clone();
        let scr = self.lower_expr(expr, env, w, Some(&atoms), None)?;
        for cl in clauses {
            let (conds, mut env2) = self.case_clause(cl, &scr, env, info, dual)?;
            w.open(&format!(
                "if {}",
                if conds.is_empty() {
                    "true".to_string()
                } else {
                    conds.join(" && ")
                }
            ));
            for stmt in &cl.body {
                self.lower_stmt(stmt, &mut env2, w, info, dual)?;
            }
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
        match pat {
            Node::Var(v) => {
                if v != "_" {
                    env2.insert(v.clone(), scr.clone());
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
                let code = self.input_atom_code_pub(info, a);
                conds.push(format!("{} == {}", scr.code.as_str(), code));
            }
            Node::Int(n) => conds.push(format!("{} == {}", scr.code.as_str(), n)),
            Node::Float(f) => {
                conds.push(format!("{} == {}", scr.code.as_str(), float_lit(*f)))
            }
            Node::Tuple(_) => {
                return Err(Refusal::new(
                    "4014",
                    "tuple pattern in case not supported".to_string(),
                ));
            }
            Node::List { .. } => {
                return Err(Refusal::new(
                    "4014",
                    "list pattern in case not supported".to_string(),
                ));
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
                conds.push(self.lower_guard(t, &mut env2, dual)?);
            }
        }
        Ok((conds, env2))
    }

}

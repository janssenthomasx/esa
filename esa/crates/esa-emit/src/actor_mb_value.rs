//! G6 receive-as-value in main/0: `V = receive ... end` scans
//! mb_main and yields the matching clause body value (see
//! actor_mb_emit.rs for the statement form).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ Code, Node, Refusal, Ty, Val };
use std::collections::HashMap;

impl Translator {
    /// Lower a receive in main/0 as a value (`V = receive ... end`):
    /// scan mb_main, run the matching clause body, yield its last
    /// expression as the value (i64). Clause bindings are scoped to
    /// their clause; the after body yields a value the same way.
    /// A no-match receive without `after` (or with `after
    /// infinity`) panics like the statement form: main is the
    /// driver, so nothing can arrive while it waits (diagnostic
    /// 3001). Only reachable from main/0 of a mailbox module (see
    /// lower_main_stmt); anywhere else lower_expr refuses 3002.
    pub fn lower_mb_receive_value(
        &mut self,
        clauses: &[esa_ast::CaseClause],
        after: &Option<Box<esa_ast::ReceiveAfter>>,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<Val, Refusal> {
        let (after_kind, after_body) = self.validate_after(after)?;
        let iq = self.tmp();
        let mq = self.tmp();
        let fq = self.tmp();
        let tv = self.tmp();
        let mut plans: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for cl in clauses {
            let (cond, binds) =
                self.recv_clause_match(&cl.pat, cl.guard.as_deref(), &mq, env)?;
            plans.push((cond, binds));
        }
        w.w("// SEQ-SIM-MB: receive value on mb_main (diagnostic 3001)");
        w.w(&format!("let {} = 0;", tv));
        w.w(&format!("let {} = mb_main.head;", iq));
        w.w(&format!("let {} = false;", fq));
        w.open(&format!("while {} < mb_main.tail", iq));
        w.w(&format!("let {} = mb_main.q[{}];", mq, iq));
        for (ci, cl) in clauses.iter().enumerate() {
            let (cond, binds) = &plans[ci];
            w.open(&format!("if {}", cond));
            w.w(&format!("mb_main = sim_remove(mb_main, {});", iq));
            let mut cenv = env.clone();
            for (v, code) in binds {
                cenv.insert(
                    v.clone(),
                    Val::new(Code::Str(code.clone()), Ty::I64, None),
                );
            }
            let vcode = self.lower_body_value(&cl.body, &mut cenv, w, info, dual)?;
            w.w(&format!("{} = {};", tv, vcode));
            w.w(&format!("{} = true;", fq));
            w.w("break;");
            w.close();
        }
        w.w(&format!("{} = {} + 1;", iq, iq));
        w.close_nosemi();
        w.open(&format!("if !{}", fq));
        match after_kind {
            crate::actor_mb::AfterKind::None | crate::actor_mb::AfterKind::Infinity => {
                w.w("// SEQ-SIM-MB: receive value with no matching message would block (diagnostic 3001)");
                w.w(&format!("panic({});", crate::actor_mb::SIM_PANIC));
            }
            crate::actor_mb::AfterKind::Zero | crate::actor_mb::AfterKind::Ms(_) => {
                let mut aenv = env.clone();
                let vcode = self.lower_body_value(&after_body, &mut aenv, w, info, dual)?;
                w.w(&format!("{} = {};", tv, vcode));
            }
        }
        w.close();
        Ok(Val::new(Code::Str(tv), Ty::I64, None))
    }

    /// Lower a clause/after body whose last statement yields a value
    /// (receive-value form). All but the last statement lower as
    /// statements; the last yields an i64 code. `exit/1` in the body
    /// is refused 4009, like the statement form.
    fn lower_body_value(
        &mut self,
        body: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        if body.is_empty() {
            return Err(Refusal::new(
                "4012",
                "receive value clause body must not be empty".to_string(),
            ));
        }
        for stmt in body {
            if let Node::Call { module, name, .. } = stmt {
                if module.is_none() && name == "exit" {
                    return Err(Refusal::new(
                        "4009",
                        "exit/1 only in actor server body".to_string(),
                    ));
                }
            }
        }
        for stmt in &body[..body.len() - 1] {
            self.lower_stmt(stmt, env, w, info, dual)?;
        }
        self.lower_value_stmt(&body[body.len() - 1], env, w, info, dual)
    }

    /// Lower one statement as an i64 value expression.
    fn lower_value_stmt(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        _dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        if let Node::Match { pat, expr } = node {
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            let v = self.coerce(&v, &Ty::I64)?;
            return Ok(v.code.as_str().to_string());
        }
        if let Node::Call { module, name, .. } = node {
            if module.as_deref() == Some("io") && name == "format" {
                self.lower_print_stmt(node, env, w, info, None)?;
                return Ok("0".to_string());
            }
        }
        let atoms = info.atom_codes.clone();
        let v = self.lower_expr(node, env, w, Some(&atoms), None)?;
        let v = self.coerce(&v, &Ty::I64)?;
        Ok(v.code.as_str().to_string())
    }
}

//! G7 main-side receive (statement form) + the shared mailbox
//! receive scan used by the statement and value forms. Split out of
//! actor_mb_emit.rs (700-line file cap).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ Code, Node, Refusal, Ty, Val };
use std::collections::HashMap;

impl Translator {
    /// G14 (C1): the receive-clause bindings of `clauses` that are
    /// used by `later` statements (the rest of main/0 after this
    /// receive). A clause binds the unbound tuple-element variables
    /// of its pattern (mirroring recv_clause_match: env-bound and
    /// spawn-pid variables compare, they do not bind; a bare
    /// variable pattern never binds here — recv_clause_match refuses
    /// it 3003 unless it is env-bound or a pid). Only the
    /// intersection with later references leaks; anything else stays
    /// clause-scoped, so a receive nobody reads after emits
    /// byte-identical text to before.
    pub(crate) fn recv_leak_for(
        &self,
        clauses: &[esa_ast::CaseClause],
        env: &VEnv,
        later: &[Node],
    ) -> std::collections::HashSet<String> {
        let mut bound: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for cl in clauses {
            if let Node::Tuple(items) = &cl.pat {
                for el in items.iter().skip(1) {
                    if let Node::Var(v) = el {
                        if v != "_"
                            && !env.contains_key(v)
                            && self.pid_code(v).is_none()
                        {
                            bound.insert(v.clone());
                        }
                    }
                }
            }
        }
        if bound.is_empty() {
            return bound;
        }
        let mut refs: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for st in later {
            crate::testassert::collect_ref_vars(st, &std::collections::HashSet::new(), &mut refs);
        }
        bound.retain(|v| refs.contains(v));
        bound
    }

    /// Emit one scan of mailbox `mbvar` for receive `clauses` (with
    /// precomputed `plans` of (cond, binds)). `iq`/`mq`/`fq` are temp
    /// names declared by the caller (`let iq = ...`, `let fq =
    /// false`); `tv` is Some(temp) for the value form — a matched
    /// clause lowers its body to a value assigned to tv — and None
    /// for the statement form. If `reset_iq` is set, the scan starts
    /// by reassigning iq to mbvar.head (inside a wait loop each tick
    /// re-scans from the head); otherwise the caller has just
    /// initialised iq and the scan starts immediately, so a plain
    /// receive emits byte-identical text to before G7. On a match the
    /// message is removed, the clause body runs, fq is set and the
    /// scan breaks. Clause bindings stay scoped to their clause.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_mb_receive_scan(
        &mut self,
        clauses: &[esa_ast::CaseClause],
        plans: &[(String, Vec<(String, String)>)],
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        dual: &HashMap<String, String>,
        mbvar: &str,
        iq: &str,
        mq: &str,
        fq: &str,
        tv: Option<&str>,
        reset_iq: bool,
    ) -> Result<(), Refusal> {
        if reset_iq {
            w.w(&format!("{} = {}.head;", iq, mbvar));
        }
        w.open(&format!("while {} < {}.tail", iq, mbvar));
        w.w(&format!("let {} = {}.q[{}];", mq, mbvar, iq));
        for (ci, cl) in clauses.iter().enumerate() {
            let (cond, binds) = &plans[ci];
            w.open(&format!("if {}", cond));
            w.w(&format!("{} = sim_remove({}, {});", mbvar, mbvar, iq));
            let mut cenv = env.clone();
            for (v, code) in binds {
                // G14 (C1): a leaking binding is also written to
                // its holder temp (declared by lower_mb_receive_main
                // before the scan) so it survives the receive; the
                // clause body reads the holder, not the slot.
                if let Some(holder) = self.recv_leak_holders.get(v) {
                    let holder = holder.clone();
                    w.w(&format!("{} = {};", holder, code));
                    cenv.insert(
                        v.clone(),
                        Val::new(Code::Str(holder), Ty::I64, None),
                    );
                } else {
                    cenv.insert(
                        v.clone(),
                        Val::new(Code::Str(code.clone()), Ty::I64, None),
                    );
                }
            }
            match tv {
                Some(tv) => {
                    let v =
                        self.lower_body_value(&cl.body, &mut cenv, w, info, dual)?;
                    w.w(&format!("{} = {};", tv, v));
                }
                None => {
                    for stmt in &cl.body {
                        if let Node::Call { module, name, .. } = stmt {
                            if module.is_none() && name == "exit" {
                                return Err(Refusal::new(
                                    "4009",
                                    "exit/1 only in actor server body".to_string(),
                                ));
                            }
                        }
                        self.lower_stmt(stmt, &mut cenv, w, info, dual)?;
                    }
                }
            }
            w.w(&format!("{} = true;", fq));
            w.w("break;");
            w.close();
        }
        w.w(&format!("{} = {} + 1;", iq, iq));
        w.close_nosemi();
        Ok(())
    }

    /// Lower a receive in main/0 when the module uses mailboxes:
    /// inline scan of mb_main with clause dispatch, message removal,
    /// and after handling. A no-match receive without `after` panics
    /// (a real process would block; the sim cannot).
    pub fn lower_mb_receive_main(
        &mut self,
        clauses: &[esa_ast::CaseClause],
        after: &Option<Box<esa_ast::ReceiveAfter>>,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let (after_kind, after_body) = self.validate_after(after)?;
        let iq = self.tmp();
        let mq = self.tmp();
        let fq = self.tmp();
        let mut plans: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for cl in clauses {
            let (cond, binds) =
                self.recv_clause_match(&cl.pat, cl.guard.as_deref(), &mq, env)?;
            plans.push((cond, binds));
        }
        // G14 (C1): leaking bindings (see recv_leak_for, set by
        // lower_main). A leaked variable must be bound by EVERY
        // clause — Erlang refuses its later use otherwise — so a
        // clause that does not bind it is a loud 4011, never a
        // silent 0. Holders are declared before the scan (outside
        // any wait loop) and cleared, with the env merge, below.
        let leak: Vec<String> = {
            let mut v: Vec<String> = self.recv_leak_names.iter().cloned().collect();
            // Deterministic holder/temp numbering: a HashSet's order
            // varies run to run, and the .sla must be byte-stable.
            v.sort();
            v
        };
        for v in &leak {
            for (_, binds) in &plans {
                if !binds.iter().any(|(bv, _)| bv == v) {
                    return Err(Refusal::new(
                        "4011",
                        format!(
                            "receive clause bindings differ: {} is not bound in every clause",
                            v
                        ),
                    ));
                }
            }
        }
        let mut holders: HashMap<String, String> = HashMap::new();
        for v in &leak {
            holders.insert(v.clone(), self.tmp());
        }
        self.recv_leak_holders = holders;
        // G7 item A: after N / after infinity truly waits: each tick
        // drives one round per alive mb-server, then re-scans
        // mb_main; a match wins, else the after body runs (Ms) or a
        // deadlock diagnosis panics after K ticks (Infinity). A
        // receive with no after, or after 0, scans once as before.
        let wait_limit = match after_kind {
            crate::actor_mb::AfterKind::Ms(n) => Some(n),
            crate::actor_mb::AfterKind::Infinity => {
                Some(crate::actor_mb::MB_MAIN_INF_WAIT_TICKS)
            }
            _ => None,
        };
        w.w("// SEQ-SIM-MB: receive scan on mb_main (diagnostic 3001)");
        // G14 (C1): leaking bindings start at 0; the matched clause
        // overwrites the holder (see emit_mb_receive_scan). When the
        // leak set is empty this emits nothing.
        for v in &leak {
            let h = self.recv_leak_holders.get(v).unwrap();
            w.w(&format!("let {} = 0;", h));
        }
        w.w(&format!("let {} = mb_main.head;", iq));
        w.w(&format!("let {} = false;", fq));
        match wait_limit {
            Some(limit) => {
                let wk = self.tmp();
                w.w(&format!("let {} = 0;", wk));
                w.open(&format!("while {} < {}", wk, limit));
                // Drive one round for each alive mb-server (spawn
                // order); a server that ended is skipped, and its
                // exit is propagated by the round call itself.
                for (pidvar, srv, pidcode) in self.mb_server_list() {
                    let r = self.tmp();
                    w.open(&format!("if alive_{}", pidvar));
                    w.w(&format!(
                        "let {} = {}_round(mb_{}, mb_main, {});",
                        r, srv, pidvar, pidcode
                    ));
                    w.w(&format!("mb_{} = {}.mb;", pidvar, r));
                    w.w(&format!("mb_main = {}.caller;", r));
                    w.w(&format!(
                        "if {}.exited {{ alive_{} = false; }};",
                        r, pidvar
                    ));
                    self.emit_mb_exit_propagation(&r, &pidvar, w);
                    w.close();
                }
                self.emit_mb_receive_scan(
                    clauses, &plans, env, w, info, dual, "mb_main", &iq,
                    &mq, &fq, None, true,
                )?;
                w.open(&format!("if {}", fq));
                w.w("break;");
                w.close();
                w.w(&format!("{} = {} + 1;", wk, wk));
                w.close_nosemi();
            }
            None => {
                self.emit_mb_receive_scan(
                    clauses, &plans, env, w, info, dual, "mb_main", &iq,
                    &mq, &fq, None, false,
                )?;
            }
        }
        w.open(&format!("if !{}", fq));
        match after_kind {
            crate::actor_mb::AfterKind::None => {
                w.w("// SEQ-SIM-MB: receive with no matching message would block (diagnostic 3001)");
                w.w(&format!("panic({});", crate::actor_mb::SIM_PANIC));
            }
            crate::actor_mb::AfterKind::Infinity => {
                // G7 item A: after infinity waited K ticks with no
                // match — a real process would block forever, so the
                // sim reports a loud deadlock diagnosis, then panics.
                w.w("// SEQ-SIM-MB: after infinity waited K ticks, no match (deadlock diagnosis, diagnostic 3001)");
                w.w(&format!(
                    "println(\"deadlock: waited {} ticks, no match\");",
                    crate::actor_mb::MB_MAIN_INF_WAIT_TICKS
                ));
                w.w(&format!("panic({});", crate::actor_mb::SIM_PANIC));
            }
            crate::actor_mb::AfterKind::Zero | crate::actor_mb::AfterKind::Ms(_) => {
                let mut aenv = env.clone();
                for stmt in &after_body {
                    if let Node::Call { module, name, .. } = stmt {
                        if module.is_none() && name == "exit" {
                            return Err(Refusal::new(
                                "4009",
                                "exit/1 only in actor server body".to_string(),
                            ));
                        }
                    }
                    self.lower_stmt(stmt, &mut aenv, w, info, dual)?;
                }
            }
        }
        w.close();
        // G14 (C1): leaking bindings survive the receive through
        // their holders (read after this point with the holder code).
        // Clause bindings are scoped to their clause (Erlang rule),
        // like case_clause: nothing else is merged back into env.
        for (v, h) in self.recv_leak_holders.clone() {
            env.insert(v, Val::new(Code::Str(h), Ty::I64, None));
        }
        self.recv_leak_holders.clear();
        Ok(())
    }
}

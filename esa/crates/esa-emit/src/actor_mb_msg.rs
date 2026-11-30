//! G5 mailbox message/pattern helpers: message lowering, receive
//! pattern matching, reply-var collection, clause exit status.
//! (Analysis pass lives in actor_mb.rs; emission in actor_mb_emit.rs.)
use crate::actor_mb::{ contains_call, contains_exit_call, MB_SLOTS };
use crate::expr::VEnv;
use crate::{ node_children, Translator, Writer };
use esa_ast::{ Code, Node, Refusal, Ty, Val };
use std::collections::{ HashMap, HashSet };

impl Translator {
    /// Lower a sent message to (tag code, 4 slot codes). Emits no
    /// statements by itself, but lowering a complex payload may emit
    /// temporaries into `w`. `self_pid` is the code string for the
    /// current process pid ("0" in main/0, "self_pid" in a round).
    pub fn lower_message(
        &mut self,
        msg: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        self_pid: &str,
    ) -> Result<(String, Vec<String>), Refusal> {
        let zero = || vec!["0".to_string(); MB_SLOTS];
        match msg {
            Node::Atom(a) => Ok((self.atom_code_global(a).to_string(), zero())),
            Node::Int(n) => Ok((n.to_string(), zero())),
            Node::Tuple(items) => {
                if items.is_empty() {
                    return Err(Refusal::new(
                        "3003",
                        "empty tuple message not supported".to_string(),
                    ));
                }
                let tag = match &items[0] {
                    Node::Atom(a) => self.atom_code_global(a).to_string(),
                    _ => {
                        return Err(Refusal::new(
                            "3003",
                            "message tuple must start with an atom tag".to_string(),
                        ));
                    }
                };
                if items.len() - 1 > MB_SLOTS {
                    return Err(Refusal::new(
                        "3003",
                        format!(
                            "message has {} payload values, max {}",
                            items.len() - 1,
                            MB_SLOTS
                        ),
                    ));
                }
                let mut slots = zero();
                for (j, p) in items.iter().skip(1).enumerate() {
                    slots[j] = self.lower_message_payload(p, env, w, self_pid)?;
                }
                Ok((tag, slots))
            }
            _ => Err(Refusal::new(
                "3003",
                "message must be an atom or {Tag, ...} tuple".to_string(),
            )),
        }
    }

    fn lower_message_payload(
        &mut self,
        p: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        self_pid: &str,
    ) -> Result<String, Refusal> {
        match p {
            Node::Int(n) => Ok(n.to_string()),
            Node::Var(v) => {
                if v == "_" {
                    return Err(Refusal::new(
                        "3003",
                        "message payload must not be _".to_string(),
                    ));
                }
                if let Some(code) = self.pid_code(v) {
                    return Ok(code.to_string());
                }
                match env.get(v) {
                    Some(val) if val.ty == Ty::I64 => Ok(val.code.as_str().to_string()),
                    Some(val) if val.ty == Ty::Bool => Ok(val.code.as_str().to_string()),
                    _ => Err(Refusal::new(
                        "3003",
                        format!("message payload var {} is not an i64 value", v),
                    )),
                }
            }
            Node::Call { module, name, args } if module.is_none() && name == "self" && args.is_empty() => {
                Ok(self_pid.to_string())
            }
            Node::Atom(_) => Err(Refusal::new(
                "3003",
                "atom message payload not supported (would print as a number)"
                    .to_string(),
            )),
            Node::Float(_) => Err(Refusal::new(
                "3003",
                "float message payload not supported".to_string(),
            )),
            Node::Tuple(_) | Node::List { .. } | Node::Bin { .. } => Err(Refusal::new(
                "3003",
                "nested message payload not supported".to_string(),
            )),
            _ => {
                // Any other scalar expression: lower it and require i64.
                let v = self.lower_expr(p, env, w, None, None)?;
                if v.ty == Ty::I64 {
                    Ok(v.code.as_str().to_string())
                } else {
                    Err(Refusal::new(
                        "3003",
                        "message payload must be an i64 value".to_string(),
                    ))
                }
            }
        }
    }

    /// Build the match condition for one receive clause pattern
    /// against the message variable `m`, plus the (var, slot code)
    /// bindings for unbound pattern variables. `env` holds the
    /// variables already bound in the enclosing scope (bound pattern
    /// elements compare against them). Guard tests are lowered with
    /// the new bindings in scope.
    pub fn recv_clause_match(
        &mut self,
        pat: &Node,
        guard: Option<&[Node]>,
        m: &str,
        env: &VEnv,
    ) -> Result<(String, Vec<(String, String)>), Refusal> {
        let mut conds: Vec<String> = Vec::new();
        let mut binds: Vec<(String, String)> = Vec::new();
        match pat {
            Node::Atom(a) => {
                conds.push(format!("{}.tag == {}", m, self.atom_code_global(a)));
            }
            Node::Int(n) => {
                conds.push(format!("{}.tag == {}", m, n));
            }
            Node::Var(v) => {
                if v == "_" {
                    // matches anything; no condition, no binding.
                } else if let Some(val) = env.get(v) {
                    conds.push(format!("{}.tag == {}", m, val.code.as_str()));
                } else if let Some(code) = self.pid_code(v) {
                    // A spawn pid variable (spawn does not bind it in
                    // env): compare against its static pid code.
                    conds.push(format!("{}.tag == {}", m, code));
                } else {
                    return Err(Refusal::new(
                        "3003",
                        "bare variable receive pattern not supported".to_string(),
                    ));
                }
            }
            Node::Tuple(items) => {
                if items.is_empty() {
                    return Err(Refusal::new(
                        "3003",
                        "empty tuple receive pattern not supported".to_string(),
                    ));
                }
                let tag = match &items[0] {
                    Node::Atom(a) => self.atom_code_global(a),
                    _ => {
                        return Err(Refusal::new(
                            "3003",
                            "receive pattern tuple must start with an atom tag"
                                .to_string(),
                        ));
                    }
                };
                conds.push(format!("{}.tag == {}", m, tag));
                if items.len() - 1 > MB_SLOTS {
                    return Err(Refusal::new(
                        "3003",
                        "receive pattern has too many elements".to_string(),
                    ));
                }
                for (j, el) in items.iter().skip(1).enumerate() {
                    let slot = format!("{}.v{}", m, j);
                    match el {
                        Node::Atom(a) => {
                            conds.push(format!(
                                "{} == {}",
                                slot,
                                self.atom_code_global(a)
                            ));
                        }
                        Node::Int(n) => {
                            conds.push(format!("{} == {}", slot, n));
                        }
                        Node::Var(v) => {
                            if v == "_" {
                                // no condition, no binding.
                            } else if let Some(val) = env.get(v) {
                                conds.push(format!(
                                    "{} == {}",
                                    slot,
                                    val.code.as_str()
                                ));
                            } else if let Some(code) = self.pid_code(v) {
                                // Spawn pid variable: compare against
                                // its static pid code.
                                conds.push(format!("{} == {}", slot, code));
                            } else {
                                binds.push((v.clone(), slot));
                            }
                        }
                        _ => {
                            return Err(Refusal::new(
                                "3003",
                                "receive pattern element must be an atom, int or variable"
                                    .to_string(),
                            ));
                        }
                    }
                }
            }
            _ => {
                return Err(Refusal::new(
                    "3003",
                    "receive pattern must be an atom, int or {Tag, ...} tuple"
                        .to_string(),
                ));
            }
        }
        if let Some(g) = guard {
            let mut genv: VEnv = env.clone();
            for (v, code) in &binds {
                genv.insert(
                    v.clone(),
                    Val::new(Code::Str(code.clone()), Ty::I64, None),
                );
            }
            // Spawn pid variables are static codes, so guards may
            // compare against them too.
            for (v, code) in &self.pid_codes {
                genv.insert(
                    v.clone(),
                    Val::new(Code::Str(code.to_string()), Ty::I64, None),
                );
            }
            for t in g {
                let s = self.lower_guard(t, &mut genv, &HashMap::new())?;
                conds.push(s);
            }
        }
        let cond = if conds.is_empty() {
            "true".to_string()
        } else {
            conds.join(" && ")
        };
        Ok((cond, binds))
    }

    /// Collect the pid variables a clause body sends replies to: any
    /// variable used as a send target that is bound by the receive
    /// pattern (i.e. not a spawn pid). The round lowers such sends
    /// into the caller mailbox.
    pub fn collect_reply_vars(&self, body: &[Node]) -> HashSet<String> {
        let mut out = HashSet::new();
        for stmt in body {
            self.collect_reply_vars_in(stmt, &mut out);
        }
        out
    }

    fn collect_reply_vars_in(&self, node: &Node, out: &mut HashSet<String>) {
        if let Node::Send { to, .. } = node {
            if let Node::Var(v) = &**to {
                if !self.spawn_map.iter().any(|(n, _)| n == v) {
                    out.insert(v.clone());
                }
            }
        }
        for child in node_children(node) {
            // Do not descend into nested receives (refused elsewhere).
            if matches!(child, Node::Receive { .. }) {
                continue;
            }
            self.collect_reply_vars_in(&child, out);
        }
    }

    /// Determine a clause/after body exit status: (exited, reason
    /// code). A body that ends in (or contains, at top level) a
    /// self-recursive call stays alive; a body with `exit(R)` as its
    /// last top-level statement exits with R's atom code; any other
    /// body exits with reason `normal`. Nested self-calls / exit
    /// calls and non-final exit calls are refused 3004.
    pub fn clause_exit_status(
        &mut self,
        body: &[Node],
        srv: &str,
    ) -> Result<(bool, i64), Refusal> {
        let mut has_self = false;
        let mut exit_pos: Option<usize> = None;
        let mut exit_reason: Option<String> = None;
        let mut exit_count = 0;
        for (i, stmt) in body.iter().enumerate() {
            if let Node::Call { module, name, args } = stmt {
                if module.is_none() && name == srv {
                    has_self = true;
                }
                if module.is_none() && name == "exit" {
                    if args.len() != 1 {
                        return Err(Refusal::new(
                            "3004",
                            "exit/1 takes exactly one argument".to_string(),
                        ));
                    }
                    match &args[0] {
                        Node::Atom(r) => {
                            exit_count += 1;
                            exit_pos = Some(i);
                            exit_reason = Some(r.clone());
                        }
                        _ => {
                            return Err(Refusal::new(
                                "3004",
                                "exit reason must be an atom literal".to_string(),
                            ));
                        }
                    }
                }
            }
            // Nested self-calls / exit calls must be top-level.
            for child in node_children(stmt) {
                if contains_call(&child, srv) {
                    return Err(Refusal::new(
                        "3004",
                        "recursive server call must be a top-level statement"
                            .to_string(),
                    ));
                }
                if contains_exit_call(&child) {
                    return Err(Refusal::new(
                        "3004",
                        "exit/1 must be a top-level statement".to_string(),
                    ));
                }
            }
        }
        if has_self && exit_pos.is_some() {
            return Err(Refusal::new(
                "3004",
                "clause body both recurses and exits".to_string(),
            ));
        }
        if exit_count > 1 {
            return Err(Refusal::new(
                "3004",
                "clause body has more than one exit/1".to_string(),
            ));
        }
        if let Some(pos) = exit_pos {
            if pos != body.len() - 1 {
                return Err(Refusal::new(
                    "3004",
                    "exit/1 must be the last statement of its clause body"
                        .to_string(),
                ));
            }
            let code = self.atom_code_global(exit_reason.as_ref().unwrap());
            return Ok((true, code));
        }
        if has_self {
            return Ok((false, 0));
        }
        let normal = self.atom_code_global("normal");
        Ok((true, normal))
    }
}

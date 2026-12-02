//! Mailbox analysis pass (split out of actor_mb.rs, G13):
//! collect_mb — pid codes, the mb-server set, mb_uses, and
//! link-family placement validation. The per-statement scans
//! and placement checks stay in actor_mb.rs.

use crate::actor_mb::{collect_local_call_keys, contains_exit_call, contains_recv_value};
use crate::{ node_children, Translator };
use esa_ast::{ FnKey, Node, Refusal, Ty };
use std::collections::{HashMap, HashSet};

impl Translator {
    /// G5 analysis pass (runs in `lower()` after `collect_spawns`).
    /// Computes pid codes, the mb-server set and `mb_uses`; validates
    /// link-family placement. May refuse 3003/3004.
    pub fn collect_mb(&mut self) -> Result<(), Refusal> {
        // Pid codes: main is 0; spawn sites in main count 1, 2, ...
        // in source (walk) order.
        self.pid_codes = self
            .spawn_map
            .iter()
            .enumerate()
            .map(|(i, (v, _))| (v.clone(), i as i64 + 1))
            .collect();
        // Scan main/0 for mb forms and link-family placement.
        let mut linked_targets: HashSet<String> = HashSet::new();
        let mut uses = false;
        if let Some(main_clauses) =
            self.module.get_func(&("main".to_string(), 0)).cloned()
        {
            for stmt in &main_clauses[0].body {
                self.scan_mb_main_stmt(stmt, false, &mut linked_targets, &mut uses)?;
            }
            // G6: a receive-as-value in main/0 (`V = receive ...
            // end`) also uses the mailbox (mb_main must be emitted).
            for stmt in &main_clauses[0].body {
                if let Node::Match { expr, .. } = stmt {
                    if matches!(&**expr, Node::Receive { .. }) {
                        uses = true;
                    }
                }
            }
        }
        // G14 (C2): pre-assign monitor ref ids to link-helper
        // monitors in a fixed (sorted function) order, and set the
        // base for main's own monitors past them, so helper and
        // main monitors never collide. The helper body and its call
        // sites both read the id from link_params.
        let mut helper_mon_count: i64 = 0;
        let mut lp_keys: Vec<FnKey> = self.link_params.keys().cloned().collect();
        lp_keys.sort();
        for k in &lp_keys {
            if let Some(params) = self.link_params.get_mut(k) {
                for p in params.iter_mut() {
                    if p.kind == "monitor" {
                        helper_mon_count += 1;
                        p.id = Some(helper_mon_count);
                    }
                }
            }
        }
        self.mb_mon_base = 1 + helper_mon_count;
        // G14 (C2): a monitor helper called more than once in
        // main/0 would share one baked ref id between two live
        // monitors (demonitor could then remove the wrong one),
        // so the second call site is refused 3004. Link/unlink
        // helpers may be called any number of times.
        let mon_helpers: HashSet<FnKey> = self
            .link_params
            .iter()
            .filter(|(_, ps)| ps.iter().any(|p| p.kind == "monitor"))
            .map(|(k, _)| k.clone())
            .collect();
        if !mon_helpers.is_empty() {
            if let Some(main_clauses) =
                self.module.get_func(&("main".to_string(), 0)).cloned()
            {
                let mut counts: HashMap<FnKey, usize> = HashMap::new();
                let mut stack: Vec<Node> = main_clauses[0].body.clone();
                while let Some(n) = stack.pop() {
                    if let Node::Call { module, name, args } = &n {
                        if module.is_none() {
                            let ck: FnKey = (name.clone(), args.len());
                            if mon_helpers.contains(&ck) {
                                let c = counts.entry(ck.clone()).or_insert(0);
                                *c += 1;
                                if *c > 1 {
                                    return Err(Refusal::new(
                                        "3004",
                                        format!(
                                            "monitor helper {} called more than once in main/0; \
                                             each call would share one ref id",
                                            name
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    stack.extend(node_children(&n));
                }
            }
        }
        // G14 (C2): link-family calls in non-main functions are
        // allowed only on formal parameters (link_params, computed
        // in infer()); anything else is still refused 3004.
        for (key, _) in self.module.funcs.clone() {
            if key.0 == "main" {
                continue;
            }
            let clauses = match self.module.get_func(&key) {
                Some(c) => c.clone(),
                None => continue,
            };
            for cl in &clauses {
                for e in &cl.body {
                    self.scan_link_params(&cl.args, e, false)?;
                }
            }
        }
        // mb-server set.
        for (key, _) in self.module.funcs.clone() {
            let info = match self.fns.iter().find(|(k, _)| k == &key) {
                Some((_, i)) => i.clone(),
                None => continue,
            };
            if info.kind != "actor_server" {
                continue;
            }
            let clauses = match self.module.get_func(&key) {
                Some(c) => c.clone(),
                None => continue,
            };
            let mut is_mb = false;
            for cl in &clauses {
                for e in &cl.body {
                    if let Node::Receive { clauses: rcs, after } = e {
                        if rcs.len() > 1 || after.is_some() {
                            is_mb = true;
                        }
                    }
                    if contains_exit_call(e) {
                        is_mb = true;
                    }
                }
            }
            for (pidvar, (srv, cargs)) in &self.spawn_map {
                if *srv == key.0 && cargs.len() == key.1 && linked_targets.contains(pidvar) {
                    is_mb = true;
                }
            }
            if is_mb {
                self.mb_servers.insert(key);
            }
        }
        // mb-servers take no parameters (the round has no place to
        // get them from; the spawn fun passes nothing).
        for key in self.mb_servers.clone() {
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for a in &cl.args {
                        match a {
                            Node::Var(v) if v == "_" => {}
                            _ => {
                                // G13 (L12, muse #26801 ruling A): when
                                // the parameter pid is used to forward
                                // messages, say so — interop is not
                                // established, and the refusal reason
                                // must not read like a mere arity rule.
                                let mut forwards = false;
                                let mut params: Vec<String> = Vec::new();
                                for a in &cl.args {
                                    if let Node::Var(v) = a {
                                        params.push(v.clone());
                                    }
                                }
                                let mut stack: Vec<Node> = cl.body.clone();
                                while let Some(n) = stack.pop() {
                                    if let Node::Send { to, .. } = &n {
                                        if let Node::Var(v) = &**to {
                                            if params.iter().any(|p| p == v) {
                                                forwards = true;
                                            }
                                        }
                                    }
                                    stack.extend(node_children(&n));
                                }
                                let reason = if forwards {
                                    "actor server with parameters not supported (L12 互通未立项: the parameter pid is used to forward messages, and reply routing across the mailbox boundary is not established)"
                                } else {
                                    "actor server with parameters not supported"
                                };
                                return Err(Refusal::new("3002", reason.to_string()));
                            }
                        }
                    }
                }
            }
        }
        // G12 (L12, muse #26741 ruling A): mb-context sends to a
        // non-mailbox server with a reply awaited in main are
        // refused 3002 here (see check_mb_g3_sends).
        self.check_mb_g3_sends()?;
        // G13 (L12, muse #26801 ruling A): the same guard for helper
        // functions, which the main-only scan cannot see (see
        // check_l12_interop).
        self.check_l12_interop()?;
        // exit/1 is only allowed in mb-server bodies (validated
        // there by clause_exit_status, 3004 for bad placement). In
        // any other non-main function it must be refused 4009 here:
        // the type tracer cannot infer a return type through exit/1,
        // so without this the fn would fail later with a confusing
        // 4012 "cannot render type Unknown" instead.
        for (key, _) in self.module.funcs.clone() {
            if key.0 == "main" || self.mb_servers.contains(&key) {
                continue;
            }
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for e in &cl.body {
                        if contains_exit_call(e) {
                            return Err(Refusal::new(
                                "4009",
                                "exit/1 only in actor server body".to_string(),
                            ));
                        }
                    }
                }
            }
        }
        // G7 item B: receive-as-value in client functions. Compute
        // mb_clients — the non-main, non-mb-server functions that
        // take the caller's mailbox as an extra `mb_caller` parameter:
        // the main-reachable functions that can reach a
        // receive-as-value (directly, or through another mb-client).
        // A function on the path passes its mb_caller along, so a
        // pass-through function that only forwards the call is an
        // mb-client too. Two shapes stay refused 3002 (G6 behaviour):
        // a receive-as-value in a function main cannot reach with a
        // mailbox (not main-reachable, or called only from a server),
        // and a call to an mb-client from a function that is neither
        // main nor an mb-client (it has no mailbox to pass — this
        // includes an mb-server body calling an mb-client).
        // Build the local-call graph (caller -> callees that are
        // actual module functions; BIFs and unknown names are not).
        let mut call_graph: HashMap<FnKey, HashSet<FnKey>> = HashMap::new();
        for (key, _) in self.module.funcs.clone() {
            let mut callees: HashSet<FnKey> = HashSet::new();
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for e in &cl.body {
                        collect_local_call_keys(e, &mut callees);
                    }
                }
            }
            callees.retain(|k| self.module.get_func(k).is_some());
            call_graph.insert(key, callees);
        }
        // Functions reachable from main/0.
        let main_key: FnKey = ("main".to_string(), 0);
        let mut reachable: HashSet<FnKey> = HashSet::new();
        let mut stack = vec![main_key.clone()];
        while let Some(k) = stack.pop() {
            if !reachable.insert(k.clone()) {
                continue;
            }
            if let Some(callees) = call_graph.get(&k) {
                for c in callees {
                    stack.push(c.clone());
                }
            }
        }
        // Functions directly containing a receive-as-value.
        let mut has_recv_value: HashSet<FnKey> = HashSet::new();
        for (key, _) in self.module.funcs.clone() {
            if let Some(clauses) = self.module.get_func(&key) {
                'outer: for cl in clauses {
                    for e in &cl.body {
                        if contains_recv_value(e) {
                            has_recv_value.insert(key.clone());
                            break 'outer;
                        }
                    }
                }
            }
        }
        // Who can reach a receive-as-value (reverse BFS from the
        // receive-value functions over the call graph).
        let mut can_reach_recv: HashSet<FnKey> = HashSet::new();
        let mut stack: Vec<FnKey> = has_recv_value.iter().cloned().collect();
        while let Some(k) = stack.pop() {
            if !can_reach_recv.insert(k.clone()) {
                continue;
            }
            for (caller, callees) in &call_graph {
                if callees.contains(&k) {
                    stack.push(caller.clone());
                }
            }
        }
        let mut mb_clients: HashSet<FnKey> = HashSet::new();
        for f in &reachable {
            if f.0 == "main" || self.mb_servers.contains(f) {
                continue;
            }
            if can_reach_recv.contains(f) {
                mb_clients.insert(f.clone());
            }
        }
        self.mb_clients = mb_clients;
        for f in &has_recv_value {
            if f.0 == "main" || self.mb_servers.contains(f) {
                continue;
            }
            if !self.mb_clients.contains(f) {
                return Err(Refusal::new(
                    "3002",
                    "receive-as-value in a function main cannot reach with a mailbox"
                        .to_string(),
                ));
            }
        }
        for (caller, callees) in &call_graph {
            if caller.0 == "main" || self.mb_clients.contains(caller) {
                continue;
            }
            for callee in callees {
                if self.mb_clients.contains(callee) {
                    return Err(Refusal::new(
                        "3002",
                        "call to mailbox client from a function without a mailbox"
                            .to_string(),
                    ));
                }
            }
        }
        self.mb_uses = uses || !self.mb_servers.is_empty();
        // G7 item B: an mb-client needs the mailbox model (the
        // SimMailbox helpers and mb_main). A module with an mb-client
        // but no mb-server and no mb form in main/0 has no mailbox
        // model — the server is a G3 server whose replies never enter
        // a mailbox — so refuse 3002 instead of emitting a .sla that
        // references an undefined SimMailbox.
        if !self.mb_clients.is_empty() && !self.mb_uses {
            return Err(Refusal::new(
                "3002",
                "mailbox client without a mailbox server in the module".to_string(),
            ));
        }
        // G7 item B: an mb-client returns MbRet { v, mb }, which only
        // threads an i64 value. A struct/listrec/binctor/binmatch
        // function returns a struct, not the received i64, so a
        // receive-as-value inside one cannot be threaded — refuse
        // 3002 instead of emitting a .sla whose return type is wrong.
        // The same holds for a scalar client whose return is a tuple
        // (out_scheme res/tagged/plain): its return is a struct, not
        // the bare i64 MbRet carries.
        for key in self.mb_clients.clone() {
            let info = self.fn_info(&key).clone();
            if info.kind != "scalar" && info.kind != "actor_client" {
                return Err(Refusal::new(
                    "3002",
                    format!(
                        "mailbox client {} has kind {} (only scalar / actor_client supported)",
                        key.0, info.kind
                    ),
                ));
            }
            if info.kind == "scalar" {
                let scheme = info.out_scheme.clone().unwrap_or_else(|| "scalar".to_string());
                // At collect_mb time the trace may still be Unknown:
                // the evaluator refuses actor constructs, so a client
                // whose return IS the received value traces as Unknown
                // (print.rs fixes it to i64 after collect_mb). Allow
                // Unknown/None here; a definite non-i64 return is
                // refused.
                let ret_ok = matches!(
                    info.ret_type,
                    None | Some(Ty::I64) | Some(Ty::Unknown)
                );
                if scheme != "scalar" || !ret_ok {
                    return Err(Refusal::new(
                        "3002",
                        format!(
                            "mailbox client {} returns {} (only a bare i64 return is supported)",
                            key.0, scheme
                        ),
                    ));
                }
            }
        }
        // Second pass (only when the module uses mailboxes): a
        // receive or an mb-server send inside a branch (case/try/fun/
        // comp body) would be re-lowered by lower_tests into the
        // @test body, where mb_main / mb_<pid> are not defined. The
        // G5 subset keeps both at main/0 top level (3004).
        if self.mb_uses {
            if let Some(main_clauses) =
                self.module.get_func(&("main".to_string(), 0)).cloned()
            {
                for stmt in &main_clauses[0].body {
                    self.check_mb_branch_placement(stmt, false)?;
                }
            }
        }
        // G8 L15: send to a spawned function without receive -> 3005
        // (see check_spawn_sends in actor_mb_spawn.rs).
        self.check_spawn_sends()?;
        Ok(())
    }

}

//! main/0 and @test lowering (mirrors Python
//! _lower_main/_lower_main_stmt/_lower_tests).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::value::{ Env };
use esa_ast::{ Code, FnKey, Node, Refusal, Ty, Val, Value };
use esa_ast::ty::{ float_lit };
use std::collections::{ HashMap, HashSet };

impl Translator {
    pub(crate) fn lower_main(&mut self, out: &mut Writer) -> Result<(), Refusal> {
        let main = self
            .module
            .get_func(&("main".to_string(), 0))
            .cloned()
            .ok_or_else(|| Refusal::new("4012", "no main/0".to_string()))?;
        let info = self.fn_info(&("main".to_string(), 0)).clone();
        out.open("fn main() -> i32");
        // G5: mailbox state is tracked linearly through main/0; the
        // @test pass (lower_tests) replays the same statements after
        // a reset, so both passes assign the same ref ids.
        self.reset_mb_main_state();
        self.mb_in_main = true;
        if self.mb_uses {
            out.w("let mb_main = sim_mailbox_new();");
        }
        let mut env: VEnv = HashMap::new();
        let mut eval_env: Env = HashMap::new();
        for stmt in &main[0].body {
            self.lower_main_stmt(stmt, &mut env, out, &info, &mut eval_env)?;
        }
        self.mb_in_main = false;
        out.w("return 0;");
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn lower_main_stmt(
        &mut self,
        stmt: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        eval_env: &mut Env,
    ) -> Result<(), Refusal> {
        if let Node::Match { pat, expr } = stmt {
            if let Node::Call { module, name, .. } = &**expr {
                if module.is_none() && name == "spawn" {
                    // G5: a spawned mailbox server gets its mailbox
                    // here (the spawn itself is lowered at the send
                    // site, like G3).
                    if let Node::Var(pv) = &**pat {
                        if let Some((_, (srv, cargs))) =
                            self.spawn_map.iter().find(|(n, _)| n == pv)
                        {
                            let key = (srv.clone(), cargs.len());
                            if self.is_mb_server(&key) {
                                w.w(&format!(
                                    "let mb_{} = sim_mailbox_new();",
                                    pv
                                ));
                                // G7 item A: alive flag for the
                                // main-side wait loop (cleared when a
                                // round reports the server exited).
                                w.w(&format!("let alive_{} = true;", pv));
                            }
                        }
                    }
                    return Ok(());
                }
            }
            if let Node::Receive { clauses, after } = &**expr {
                // G6: receive-as-value in main/0 of a mailbox module.
                // (Anywhere else lower_expr refuses it 3002 below.)
                if self.mb_uses && self.mb_in_main {
                    let v = self.lower_mb_receive_value(
                        clauses,
                        after,
                        env,
                        w,
                        info,
                        &HashMap::new(),
                        "mb_main",
                        true,
                    )?;
                    let atoms = info.atom_codes.clone();
                    self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
                    if let Ok(sv) = self.ev.ev(expr, &mut eval_env.clone()) {
                        if let Ok(Some(b)) =
                            esa_eval::ev_match(pat, &sv, &mut eval_env.clone())
                        {
                            for (k, val) in b {
                                eval_env.insert(k, val);
                            }
                        }
                    }
                    return Ok(());
                }
            }
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            if let Ok(sv) = self.ev.ev(expr, &mut eval_env.clone()) {
                if let Ok(Some(b)) =
                    esa_eval::ev_match(pat, &sv, &mut eval_env.clone())
                {
                    for (k, val) in b {
                        eval_env.insert(k, val);
                    }
                }
            }
            return Ok(());
        }
        if let Node::Call { module, name, .. } = stmt {
            if module.as_deref() == Some("io") && name == "format" {
                self.lower_print_stmt(stmt, env, w, info, Some(eval_env))?;
                return Ok(());
            }
        }
        if let Node::Case { .. } = stmt {
            self.lower_case_stmt(stmt, env, w, info, &HashMap::new())?;
            return Ok(());
        }
        if let Node::Try { .. } = stmt {
            let atoms = info.atom_codes.clone();
            self.lower_try(stmt, env, w, Some(&atoms))?;
            return Ok(());
        }
        if matches!(stmt, Node::Send { .. } | Node::Receive { .. }) {
            self.lower_stmt(stmt, env, w, info, &HashMap::new())?;
            return Ok(());
        }
        let atoms = info.atom_codes.clone();
        let v = self.lower_expr(stmt, env, w, Some(&atoms), None)?;
        if matches!(stmt, Node::Call { .. }) {
            w.w(&format!("{};", v.code.as_str()));
        }
        Ok(())
    }

    pub(crate) fn lower_tests(&mut self, out: &mut Writer) -> Result<(), Refusal> {
        let main = match self.module.get_func(&("main".to_string(), 0)) {
            Some(m) => m.clone(),
            None => return Ok(()),
        };
        let info = self.fn_info(&("main".to_string(), 0)).clone();
        // G3 (#24598): a main with no assertions must not emit an empty
        // @test block ("无值不发"). Buffer the body first and emit the
        // @test wrapper only if at least one assertion was written
        // (counter moved past its 100 start). With assertions the output
        // is byte-identical to before.
        let mut body = Writer::new();
        body.ind = 1;
        let mut env: VEnv = HashMap::new();
        let mut eval_env: Env = HashMap::new();
        let mut counter: i64 = 100;
        // G6: variables bound by skipped statements (spawn matches,
        // receive-value matches, and anything that depends on them)
        // are unavailable in the @test replay: the replay never
        // declares mb_main / mb_<pid>, so a statement that references
        // them cannot be lowered (it would fail 4011 unbound). Such
        // statements are skipped, transitively; dropping an assertion
        // is safe, inventing a value is not.
        let mut unavailable: HashSet<String> = HashSet::new();
        self.reset_mb_main_state();
        self.mb_in_main = true;
        for stmt in &main[0].body {
            if let Node::Match { pat, expr } = stmt {
                if let Node::Call { module, name, .. } = &**expr {
                    if module.is_none() && name == "spawn" {
                        collect_pat_vars(pat, &mut unavailable);
                        continue;
                    }
                }
                if matches!(&**expr, Node::Receive { .. }) {
                    // G6: receive-as-value needs mb_main, which the
                    // @test body does not declare; skip the match.
                    collect_pat_vars(pat, &mut unavailable);
                    continue;
                }
                {
                    let mut refs: HashSet<String> = HashSet::new();
                    collect_ref_vars(expr, &HashSet::new(), &mut refs);
                    // Spawn pid variables need no env lookup at call
                    // sites (actor calls drop pid arguments), so they
                    // never make a statement unreplayable.
                    for (pv, _) in &self.spawn_map {
                        refs.remove(pv);
                    }
                    if refs.iter().any(|v| unavailable.contains(v)) {
                        collect_pat_vars(pat, &mut unavailable);
                        continue;
                    }
                }
                let atoms = info.atom_codes.clone();
                let v = self.lower_expr(expr, &mut env, &mut body, Some(&atoms), None)?;
                self.bind_pattern(pat, &v, &mut env, &mut body, Some(&atoms))?;
                if let Ok(sv) = self.ev.ev(expr, &mut eval_env.clone()) {
                    if let Ok(Some(b)) =
                        esa_eval::ev_match(pat, &sv, &mut eval_env.clone())
                    {
                        for (k, val) in b {
                            eval_env.insert(k, val);
                        }
                    }
                }
                continue;
            }
            if let Node::Call { module, name, args } = stmt {
                if module.as_deref() == Some("io") && name == "format" {
                    self.test_print_args(stmt, &mut env, &mut body, &info, &eval_env, &mut counter)?;
                    continue;
                }
                if module.is_none() {
                    let key: FnKey = (name.clone(), args.len());
                    if let Some(finfo) = self.fns.iter().find(|(k, _)| k == &key).map(|(_, f)| f.clone()) {
                        if finfo.kind == "actor_client" {
                            let atoms = info.atom_codes.clone();
                            let v = self.lower_expr(stmt, &mut env, &mut body, Some(&atoms), None)?;
                            counter += 1;
                            body.w(&format!(
                                "if {} != 0 {{ panic({}); }};",
                                v.code.as_str(),
                                counter
                            ));
                            continue;
                        }
                    }
                    let sv = self.ev.ev(stmt, &mut eval_env.clone()).ok();
                    match &sv {
                        Some(Value::Int(n)) => {
                            let atoms = info.atom_codes.clone();
                            let v = self.lower_expr(stmt, &mut env, &mut body, Some(&atoms), None)?;
                            counter += 1;
                            body.w(&format!(
                                "if {} != {} {{ panic({}); }};",
                                v.code.as_str(),
                                n,
                                counter
                            ));
                            continue;
                        }
                        Some(Value::Float(f)) => {
                            let atoms = info.atom_codes.clone();
                            let v = self.lower_expr(stmt, &mut env, &mut body, Some(&atoms), None)?;
                            counter += 1;
                            body.w(&format!(
                                "if {} != {} {{ panic({}); }};",
                                v.code.as_str(),
                                float_lit(*f),
                                counter
                            ));
                            continue;
                        }
                        Some(Value::Atom(a)) => {
                            let atoms = info.atom_codes.clone();
                            let v = self.lower_expr(stmt, &mut env, &mut body, Some(&atoms), None)?;
                            let exp: Option<String> = {
                                let finfo = self.fns.iter().find(|(k, _)| k == &key).map(|(_, f)| f.clone());
                                if let Some(finfo) = finfo {
                                    if finfo.kind == "actor_client" {
                                        Some("0".to_string())
                                    } else if let Some((_, c)) = finfo.atom_codes.iter().find(|(n, _)| n == a) {
                                        Some(c.to_string())
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            };
                            if let Some(exp) = exp {
                                counter += 1;
                                body.w(&format!(
                                    "if {} != {} {{ panic({}); }};",
                                    v.code.as_str(),
                                    exp,
                                    counter
                                ));
                            }
                            continue;
                        }
                        _ => {}
                    }
                    let atoms = info.atom_codes.clone();
                    let v = self.lower_expr(stmt, &mut env, &mut body, Some(&atoms), None)?;
                    body.w(&format!("{};", v.code.as_str()));
                    continue;
                }
            }
            if matches!(stmt, Node::Send { .. } | Node::Receive { .. }) {
                continue;
            }
            if let Node::Try { .. } = stmt {
                let atoms = info.atom_codes.clone();
                self.lower_try(stmt, &mut env, &mut body, Some(&atoms))?;
                continue;
            }
            if let Node::Case { .. } = stmt {
                self.lower_case_stmt(stmt, &mut env, &mut body, &info, &HashMap::new())?;
                continue;
            }
        }
        self.mb_in_main = false;
        // Emit the @test wrapper only when the body holds assertions.
        if counter > 100 {
            out.open(&format!("@test \"{} main values\"()", self.src_name));
            out.lines.extend(body.lines);
            out.close_nosemi();
            out.w("");
        }
        Ok(())
    }

    pub(crate) fn test_print_args(
        &mut self,
        stmt: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        eval_env: &Env,
        counter: &mut i64,
    ) -> Result<(), Refusal> {
        let args = match stmt {
            Node::Call { args, .. } => args,
            _ => unreachable!(),
        };
        let mut arg_nodes: Vec<Node> = Vec::new();
        if args.len() > 1 {
            if let Node::List { items, .. } = &args[1] {
                arg_nodes = items.clone();
            }
        }
        for node in &arg_nodes {
            self.test_print_arg(node, env, w, info, eval_env, counter)?;
        }
        Ok(())
    }

    pub(crate) fn test_print_arg(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &esa_ast::FnInfo,
        eval_env: &Env,
        counter: &mut i64,
    ) -> Result<(), Refusal> {
        if let Node::Tuple(items) = node {
            for item in items {
                self.test_print_arg(item, env, w, info, eval_env, counter)?;
            }
            return Ok(());
        }
        if let Node::List { tail: None, items } = node {
            for item in items {
                self.test_print_arg(item, env, w, info, eval_env, counter)?;
            }
            return Ok(());
        }
        let sv = match self.ev.ev(node, &mut eval_env.clone()) {
            Ok(sv) => sv,
            Err(_) => return Ok(()),
        };
        let atoms = info.atom_codes.clone();
        let v = self.lower_expr(node, env, w, Some(&atoms), None)?;
        self.assert_value(&v, &sv, node, w, counter)
    }

    pub(crate) fn assert_value(
        &mut self,
        v: &Val,
        sv: &Value,
        node: &Node,
        w: &mut Writer,
        counter: &mut i64,
    ) -> Result<(), Refusal> {
        match sv {
            Value::Int(n) => {
                *counter += 1;
                w.w(&format!(
                    "if {} != {} {{ panic({}); }};",
                    v.code.as_str(),
                    n,
                    counter
                ));
                Ok(())
            }
            Value::Float(f) => {
                *counter += 1;
                w.w(&format!(
                    "if {} != {} {{ panic({}); }};",
                    v.code.as_str(),
                    float_lit(*f),
                    counter
                ));
                Ok(())
            }
            Value::Atom(a) => {
                let key: Option<FnKey> = match node {
                    Node::Call { name, args, .. } => Some((name.clone(), args.len())),
                    _ => None,
                };
                let mut exp: Option<String> = None;
                if let Some(key) = &key {
                    if let Some((_, finfo)) = self.fns.iter().find(|(k, _)| k == key) {
                        if let Some((_, c)) =
                            finfo.atom_codes.iter().find(|(n, _)| n == a)
                        {
                            exp = Some(c.to_string());
                        } else if finfo.kind == "actor_client" {
                            exp = Some("0".to_string());
                        }
                    }
                }
                let exp = match exp {
                    Some(e) => e,
                    None => return Ok(()),
                };
                *counter += 1;
                if matches!(v.ty, Ty::Struct(_)) {
                    w.w(&format!(
                        "if {}.tag != {} {{ panic({}); }};",
                        v.code.as_str(),
                        exp,
                        counter
                    ));
                } else {
                    w.w(&format!(
                        "if {} != {} {{ panic({}); }};",
                        v.code.as_str(),
                        exp,
                        counter
                    ));
                }
                Ok(())
            }
            Value::Tuple(items) => {
                let mut v = v.clone();
                if let Ty::Res = v.ty {
                    v.ty = Ty::Struct("Res".to_string());
                }
                if let Ty::Struct(sname) = &v.ty {
                    let sname = sname.clone();
                    let fields = self.struct_fields(&sname)?;
                    if fields.len() == 3 && fields[0].0 == "ok" {
                        *counter += 1;
                        let ok_txt = if items[0] == Value::Atom("ok".to_string()) {
                            "true"
                        } else {
                            "false"
                        };
                        w.w(&format!(
                            "if {}.ok != {} {{ panic({}); }};",
                            v.code.as_str(),
                            ok_txt,
                            counter
                        ));
                        if items[0] == Value::Atom("ok".to_string()) {
                            let vv = Val::new(
                                Code::Str(format!("{}.v", v.code.as_str())),
                                Ty::I64,
                                Some(items[1].clone()),
                            );
                            return self.assert_value(&vv, &items[1], node, w, counter);
                        }
                        let key: Option<FnKey> = match node {
                            Node::Call { name, args, .. } => {
                                Some((name.clone(), args.len()))
                            }
                            _ => None,
                        };
                        if let Some(_key) = &key {
                            if let Value::Atom(reason) = &items[1] {
                                let exp = self.res_err_code(reason);
                                *counter += 1;
                                w.w(&format!(
                                    "if {}.err != {} {{ panic({}); }};",
                                    v.code.as_str(),
                                    exp,
                                    counter
                                ));
                            }
                        }
                        return Ok(());
                    }
                    if fields.len() == 2 && fields[0].0 == "tag" {
                        let key: Option<FnKey> = match node {
                            Node::Call { name, args, .. } => {
                                Some((name.clone(), args.len()))
                            }
                            _ => None,
                        };
                        if let Some(key) = &key {
                            if let Some((_, finfo)) =
                                self.fns.iter().find(|(k, _)| k == key)
                            {
                                if let Value::Atom(tag_atom) = &items[0] {
                                    if let Some((_, c)) = finfo
                                        .atom_codes
                                        .iter()
                                        .find(|(n, _)| n == tag_atom)
                                    {
                                        *counter += 1;
                                        w.w(&format!(
                                            "if {}.tag != {} {{ panic({}); }};",
                                            v.code.as_str(),
                                            c,
                                            counter
                                        ));
                                    }
                                }
                            }
                        }
                        let vv = Val::new(
                            Code::Str(format!("{}.v", v.code.as_str())),
                            Ty::I64,
                            Some(items[1].clone()),
                        );
                        return self.assert_value(&vv, &items[1], node, w, counter);
                    }
                    for (i, it) in items.iter().enumerate() {
                        let ft = fields
                            .get(i)
                            .map(|(_, t)| t.clone())
                            .unwrap_or(Ty::I64);
                        let vv = Val::new(
                            Code::Str(format!("{}.f{}", v.code.as_str(), i)),
                            ft,
                            Some(it.clone()),
                        );
                        self.assert_value(&vv, it, node, w, counter)?;
                    }
                    return Ok(());
                }
                Ok(())
            }
            Value::List(items) => {
                if let Ty::Struct(_) = v.ty {
                    *counter += 1;
                    w.w(&format!(
                        "if {}.n != {} {{ panic({}); }};",
                        v.code.as_str(),
                        items.len(),
                        counter
                    ));
                    for (i, it) in items.iter().enumerate() {
                        let vv = Val::new(
                            Code::Str(format!("{}.vals[{}]", v.code.as_str(), i)),
                            Ty::I64,
                            Some(it.clone()),
                        );
                        self.assert_value(&vv, it, node, w, counter)?;
                    }
                    return Ok(());
                }
                if let Ty::List(_, _) = v.ty {
                    let (arr, ln) = match &v.code {
                        Code::Pair(a, l) => (a.clone(), Some(l.clone())),
                        _ => (v.code.as_str().to_string(), None),
                    };
                    if let Some(ln) = ln {
                        *counter += 1;
                        w.w(&format!(
                            "if {} != {} {{ panic({}); }};",
                            ln,
                            items.len(),
                            counter
                        ));
                    }
                    for (i, it) in items.iter().enumerate() {
                        let vv = Val::new(
                            Code::Str(format!("{}[{}]", arr, i)),
                            Ty::I64,
                            Some(it.clone()),
                        );
                        self.assert_value(&vv, it, node, w, counter)?;
                    }
                    return Ok(());
                }
                Ok(())
            }
            Value::Bytes(bs) => {
                *counter += 1;
                w.w(&format!(
                    "if bytes_len(&{}) != {} {{ panic({}); }};",
                    v.code.as_str(),
                    bs.len(),
                    counter
                ));
                for (i, b) in bs.iter().enumerate() {
                    *counter += 1;
                    w.w(&format!(
                        "if (bytes_get(&{}, {}) as i64) != {} {{ panic({}); }};",
                        v.code.as_str(),
                        i,
                        b,
                        counter
                    ));
                }
                Ok(())
            }
            Value::Fun(_, _, _) => Ok(()),
        }
    }

}

/// Variables bound by a pattern (Var / Tuple / List / ...). Used by
/// the @test replay skip-set (lower_tests).
fn collect_pat_vars(pat: &Node, out: &mut HashSet<String>) {
    if let Node::Var(v) = pat {
        if v != "_" {
            out.insert(v.clone());
        }
        return;
    }
    for child in crate::node_children(pat) {
        collect_pat_vars(&child, out);
    }
}

/// Variables referenced by a node, minus variables bound by patterns
/// inside it (case/receive clause patterns, scoped per clause).
/// Used by the @test replay skip-set (lower_tests).
fn collect_ref_vars(node: &Node, bound: &HashSet<String>, refs: &mut HashSet<String>) {
    match node {
        Node::Var(v) => {
            if v != "_" && !bound.contains(v) {
                refs.insert(v.clone());
            }
        }
        Node::Case { expr, clauses } => {
            collect_ref_vars(expr, bound, refs);
            for cl in clauses {
                let mut cb = bound.clone();
                collect_pat_vars(&cl.pat, &mut cb);
                if let Some(g) = &cl.guard {
                    for t in g {
                        collect_ref_vars(t, &cb, refs);
                    }
                }
                for e in &cl.body {
                    collect_ref_vars(e, &cb, refs);
                }
            }
        }
        Node::Receive { clauses, after } => {
            for cl in clauses {
                let mut cb = bound.clone();
                collect_pat_vars(&cl.pat, &mut cb);
                if let Some(g) = &cl.guard {
                    for t in g {
                        collect_ref_vars(t, &cb, refs);
                    }
                }
                for e in &cl.body {
                    collect_ref_vars(e, &cb, refs);
                }
            }
            if let Some(a) = after {
                for e in &a.body {
                    collect_ref_vars(e, bound, refs);
                }
            }
        }
        _ => {
            for child in crate::node_children(node) {
                collect_ref_vars(&child, bound, refs);
            }
        }
    }
}

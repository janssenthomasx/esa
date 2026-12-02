//! `lists:*` remote-call evaluation (split out of eval.rs in G4:
//! the file would otherwise exceed the 700-line cap).
use crate::eval::{num_add, refusal, EvalErr, EvalResult, Evaluator};
use crate::ev_match;
use esa_ast::value::{ev_eq, ev_num, is_true, Env};
use esa_ast::Value;

impl Evaluator {
    /// Apply a fun value (inline fun or resolved FunRef) to arguments
    /// (G4 item 3, mirrors the foldl application code in
    /// `ev_lists_call` below).
    pub(crate) fn apply_fun(&mut self, fun: &Value, args: &[Value]) -> EvalResult<Value> {
        let (params, body, fenv) = match fun {
            Value::Fun(p, b, e) => (p.clone(), b.clone(), e.clone()),
            _ => return refusal("4007", "applying non-fun".to_string()),
        };
        if params.len() != args.len() {
            return refusal("4007", "fun arity mismatch".to_string());
        }
        let mut fenv2 = fenv.clone();
        let mut b: Env = Env::new();
        for (p, v) in params.iter().zip(args.iter()) {
            match ev_match(p, v, &fenv2)? {
                Some(bb) => b.extend(bb),
                None => return refusal("4012", "fun match failed".to_string()),
            }
        }
        fenv2.extend(b);
        self.ev_body(&body, &mut fenv2)
    }

    /// Handle a `lists:*` remote call. Returns `Some(result)` when
    /// the (module, name, arity) is a lists call, `None` otherwise
    /// (the caller falls through to the next remote-call branch).
    pub(crate) fn ev_lists_call(
        &mut self,
        module: &str,
        name: &str,
        arg_vals: &[Value],
    ) -> Option<EvalResult<Value>> {
        if module == "lists" && name == "sum" && arg_vals.len() == 1 {
            return Some(match &arg_vals[0] {
                Value::List(items) => {
                    let mut acc = Value::Int(0);
                    for x in items {
                        let n = match ev_num(x) {
                            Ok(v) => v,
                            Err(e) => return Some(Err(EvalErr::Ref(e))),
                        };
                        match num_add(&acc, &n) {
                            Ok(v) => acc = v,
                            Err(e) => return Some(Err(e)),
                        }
                    }
                    Ok(acc)
                }
                _ => refusal("4012", "lists:sum/1 on non-list".to_string()),
            });
        }
        if module == "lists" && name == "nth" && arg_vals.len() == 2 {
            let k = match &arg_vals[0] {
                Value::Int(k) => *k,
                _ => {
                    return Some(refusal(
                        "4012",
                        "lists:nth/2 on non-integer index".to_string(),
                    ))
                }
            };
            return Some(match &arg_vals[1] {
                Value::List(items) => {
                    if k < 1 || k as usize > items.len() {
                        refusal(
                            "4012",
                            format!("lists:nth/2 index {} out of range", k),
                        )
                    } else {
                        Ok(items[(k - 1) as usize].clone())
                    }
                }
                _ => refusal("4012", "lists:nth/2 on non-list".to_string()),
            });
        }
        if module == "lists" && name == "foldl" && arg_vals.len() == 3 {
            let (fun, acc0, lst) = (&arg_vals[0], &arg_vals[1], &arg_vals[2]);
            let lst = match lst {
                Value::List(v) => v.clone(),
                _ => return Some(refusal("4012", "lists:foldl/3 on non-list".to_string())),
            };
            let (params, body, fenv) = match fun {
                Value::Fun(p, b, e) => (p.clone(), b.clone(), e.clone()),
                _ => return Some(refusal("4007", "foldl with non-fun".to_string())),
            };
            let mut acc = acc0.clone();
            for x in lst {
                let mut fenv2 = fenv.clone();
                let mut b: Env = Env::new();
                for (p, v) in params.iter().zip([x, acc.clone()].iter()) {
                    match ev_match(p, v, &fenv2) {
                        Ok(Some(bb)) => b.extend(bb),
                        Ok(None) => {
                            return Some(refusal("4012", "foldl fun match failed".to_string()))
                        }
                        Err(e) => return Some(Err(EvalErr::Ref(e))),
                    }
                }
                fenv2.extend(b);
                match self.ev_body(&body, &mut fenv2) {
                    Ok(v) => acc = v,
                    Err(e) => return Some(Err(e)),
                }
            }
            return Some(Ok(acc));
        }
        if module == "lists" && name == "map" && arg_vals.len() == 2 {
            // G4 item 3: lists:map/2.
            let (fun, lst) = (&arg_vals[0], &arg_vals[1]);
            let lst = match lst {
                Value::List(v) => v.clone(),
                _ => return Some(refusal("4012", "lists:map/2 on non-list".to_string())),
            };
            let mut out = Vec::new();
            for x in &lst {
                match self.apply_fun(fun, &[x.clone()]) {
                    Ok(v) => out.push(v),
                    Err(e) => return Some(Err(e)),
                }
            }
            return Some(Ok(Value::List(out)));
        }
        if module == "lists" && name == "filter" && arg_vals.len() == 2 {
            // G4 item 3: lists:filter/2.
            let (fun, lst) = (&arg_vals[0], &arg_vals[1]);
            let lst = match lst {
                Value::List(v) => v.clone(),
                _ => return Some(refusal("4012", "lists:filter/2 on non-list".to_string())),
            };
            let mut out = Vec::new();
            for x in &lst {
                match self.apply_fun(fun, &[x.clone()]) {
                    Ok(v) => {
                        if is_true(&v) {
                            out.push(x.clone());
                        }
                    }
                    Err(e) => return Some(Err(e)),
                }
            }
            return Some(Ok(Value::List(out)));
        }
        // G13 (C4): lists:duplicate/2, keyfind/3, member/2, seq/2.
        if module == "lists" && name == "duplicate" && arg_vals.len() == 2 {
            return Some(match (&arg_vals[0], &arg_vals[1]) {
                (Value::Int(n), x) => {
                    if *n < 0 {
                        refusal("4012", "lists:duplicate/2 negative count".to_string())
                    } else {
                        Ok(Value::List(vec![x.clone(); *n as usize]))
                    }
                }
                _ => refusal("4012", "lists:duplicate/2 bad args".to_string()),
            });
        }
        if module == "lists" && name == "keyfind" && arg_vals.len() == 3 {
            return Some(match (&arg_vals[0], &arg_vals[1], &arg_vals[2]) {
                (key, Value::Int(pos), Value::List(items)) => {
                    if *pos < 1 {
                        return Some(refusal(
                            "4012",
                            "lists:keyfind/3 position out of range".to_string(),
                        ));
                    }
                    for t in items {
                        match t {
                            Value::Tuple(elems) => {
                                if (*pos as usize) > elems.len() {
                                    return Some(refusal(
                                        "4012",
                                        "lists:keyfind/3 position out of range".to_string(),
                                    ));
                                }
                                if ev_eq(key, &elems[(*pos - 1) as usize]) {
                                    return Some(Ok(t.clone()));
                                }
                            }
                            _ => {
                                return Some(refusal(
                                    "4012",
                                    "lists:keyfind/3 on non-tuple element".to_string(),
                                ));
                            }
                        }
                    }
                    Ok(Value::Atom("false".to_string()))
                }
                _ => refusal("4012", "lists:keyfind/3 bad args".to_string()),
            });
        }
        if module == "lists" && name == "member" && arg_vals.len() == 2 {
            return Some(match &arg_vals[1] {
                Value::List(items) => {
                    Ok(Value::Atom(
                        if items.iter().any(|x| ev_eq(&arg_vals[0], x)) {
                            "true".to_string()
                        } else {
                            "false".to_string()
                        },
                    ))
                }
                _ => refusal("4012", "lists:member/2 on non-list".to_string()),
            });
        }
        if module == "lists" && name == "seq" && arg_vals.len() == 2 {
            return Some(match (&arg_vals[0], &arg_vals[1]) {
                (Value::Int(a), Value::Int(b)) => {
                    let mut out = Vec::new();
                    let mut n = *a;
                    while n <= *b {
                        out.push(Value::Int(n));
                        n += 1;
                    }
                    Ok(Value::List(out))
                }
                _ => refusal("4012", "lists:seq/2 bad args".to_string()),
            });
        }
        // G13 (C7): lists:reverse/1 (needed by remote fun capture).
        if module == "lists" && name == "reverse" && arg_vals.len() == 1 {
            return Some(match &arg_vals[0] {
                Value::List(items) => {
                    Ok(Value::List(items.iter().rev().cloned().collect()))
                }
                _ => refusal("4012", "lists:reverse/1 on non-list".to_string()),
            });
        }
        None
    }

    /// Handle `string:len/1` and `string:concat/2` (G12 L11a).
    /// Returns `Some(result)` when the (module, name, arity) is a
    /// string call, `None` otherwise (the caller falls through to
    /// the next remote-call branch).
    pub(crate) fn ev_string_call(
        &mut self,
        module: &str,
        name: &str,
        arg_vals: &[Value],
    ) -> Option<EvalResult<Value>> {
        if module == "string" && name == "len" && arg_vals.len() == 1 {
            return Some(match &arg_vals[0] {
                Value::List(items) => Ok(Value::Int(items.len() as i64)),
                _ => refusal("4012", "string:len/1 on non-list".to_string()),
            });
        }
        if module == "string" && name == "concat" && arg_vals.len() == 2 {
            return Some(match (&arg_vals[0], &arg_vals[1]) {
                (Value::List(a), Value::List(b)) => {
                    let mut out = a.clone();
                    out.extend(b.iter().cloned());
                    Ok(Value::List(out))
                }
                _ => refusal("4012", "string:concat/2 on non-list".to_string()),
            });
        }
        // G13 (C4): string:tokens/2 — split on any separator char,
        // dropping empty tokens (native string:tokens/2).
        if module == "string" && name == "tokens" && arg_vals.len() == 2 {
            return Some(match (&arg_vals[0], &arg_vals[1]) {
                (Value::List(items), Value::List(seps)) => {
                    let mut sep = std::collections::HashSet::new();
                    for s in seps {
                        match s {
                            Value::Int(n) => {
                                sep.insert(*n as u8);
                            }
                            _ => {
                                return Some(refusal(
                                    "4012",
                                    "string:tokens/2 separators must be chars".to_string(),
                                ));
                            }
                        }
                    }
                    let mut out: Vec<Value> = Vec::new();
                    let mut cur: Vec<Value> = Vec::new();
                    for x in items {
                        match x {
                            Value::Int(n) if sep.contains(&(*n as u8)) => {
                                if !cur.is_empty() {
                                    out.push(Value::List(std::mem::take(&mut cur)));
                                }
                            }
                            Value::Int(_) => cur.push(x.clone()),
                            _ => {
                                return Some(refusal(
                                    "4012",
                                    "string:tokens/2 on non-char list".to_string(),
                                ));
                            }
                        }
                    }
                    if !cur.is_empty() {
                        out.push(Value::List(cur));
                    }
                    Ok(Value::List(out))
                }
                (Value::Bytes(items), Value::List(seps)) => {
                    let mut sep = std::collections::HashSet::new();
                    for s in seps {
                        match s {
                            Value::Int(n) => {
                                sep.insert(*n as u8);
                            }
                            _ => {
                                return Some(refusal(
                                    "4012",
                                    "string:tokens/2 separators must be chars".to_string(),
                                ));
                            }
                        }
                    }
                    let mut out: Vec<Value> = Vec::new();
                    let mut cur: Vec<u8> = Vec::new();
                    for b in items {
                        if sep.contains(b) {
                            if !cur.is_empty() {
                                out.push(Value::Bytes(std::mem::take(&mut cur)));
                            }
                        } else {
                            cur.push(*b);
                        }
                    }
                    if !cur.is_empty() {
                        out.push(Value::Bytes(cur));
                    }
                    Ok(Value::List(out))
                }
                _ => refusal("4012", "string:tokens/2 on non-string".to_string()),
            });
        }
        None
    }
}

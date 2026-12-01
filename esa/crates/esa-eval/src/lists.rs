//! `lists:*` remote-call evaluation (split out of eval.rs in G4:
//! the file would otherwise exceed the 700-line cap).
use crate::eval::{num_add, refusal, EvalErr, EvalResult, Evaluator};
use crate::ev_match;
use esa_ast::value::{ev_num, is_true, Env};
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
        None
    }
}

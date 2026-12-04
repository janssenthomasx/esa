//! `maps:*` remote-call evaluation (G13 K2, muse #26801 ruling A):
//! a map is a `Value::List` of `Value::Tuple([k, v])` pairs, sorted
//! by Erlang term order and deduplicated (the later value wins for a
//! repeated key). Float keys are refused — the ruling forbids
//! inventing float-key semantics.
use crate::eval::{refusal, EvalResult, Evaluator};
use esa_ast::Value;
use std::cmp::Ordering;

/// Erlang term order over the value shapes a map can carry:
/// number < atom < tuple < map < list < bitstring (reference / fun /
/// port / pid have no `Value` form here, so funs sort last). Numbers
/// sort numerically (int/float mixed by value), atoms by name,
/// tuples first by size then element-wise, lists element-wise with a
/// shorter prefix first, binaries byte-wise.
pub fn term_cmp(a: &Value, b: &Value) -> Ordering {
    let rank = |v: &Value| match v {
        Value::Int(_) | Value::Float(_) => 0,
        Value::Atom(_) => 1,
        Value::Tuple(_) => 2,
        Value::List(_) => 3,
        Value::Bytes(_) => 4,
        Value::Fun(..) => 5,
    };
    let (ra, rb) = (rank(a), rank(b));
    if ra != rb {
        return ra.cmp(&rb);
    }
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Float(x), Value::Float(y)) => {
            x.partial_cmp(y).unwrap_or(Ordering::Equal)
        }
        (Value::Int(x), Value::Float(y)) => {
            (*x as f64).partial_cmp(y).unwrap_or(Ordering::Equal)
        }
        (Value::Float(x), Value::Int(y)) => {
            x.partial_cmp(&(*y as f64)).unwrap_or(Ordering::Equal)
        }
        (Value::Atom(x), Value::Atom(y)) => x.cmp(y),
        (Value::Tuple(xs), Value::Tuple(ys)) => seq_cmp(xs, ys),
        // G29: lists order lexicographically (element-wise, first
        // difference decides; shorter prefix first) — NOT size-first
        // like tuples. seq_cmp's size-first rule is correct only for
        // tuples; applying it to lists misordered e.g. [2] vs [1, 9].
        (Value::List(xs), Value::List(ys)) => list_cmp(xs, ys),
        (Value::Bytes(xs), Value::Bytes(ys)) => xs.cmp(ys),
        _ => Ordering::Equal,
    }
}

/// Sequence order (tuples): shorter first, then element-wise by
/// term order.
fn seq_cmp(xs: &[Value], ys: &[Value]) -> Ordering {
    match xs.len().cmp(&ys.len()) {
        Ordering::Equal => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                let c = term_cmp(x, y);
                if c != Ordering::Equal {
                    return c;
                }
            }
            Ordering::Equal
        }
        c => c,
    }
}

/// List order (Erlang): element-wise by term order; the first
/// differing element decides; if all elements agree up to the
/// shorter length, the shorter list is smaller.
fn list_cmp(xs: &[Value], ys: &[Value]) -> Ordering {
    for (x, y) in xs.iter().zip(ys.iter()) {
        let c = term_cmp(x, y);
        if c != Ordering::Equal {
            return c;
        }
    }
    xs.len().cmp(&ys.len())
}

/// Build a map value from a pair list: reject non-pairs and float
/// keys, sort by key term order, deduplicate (the later value wins
/// for a repeated key).
pub fn map_from_pairs(pairs: Vec<Value>) -> EvalResult<Value> {
    let mut out: Vec<(Value, Value)> = Vec::new();
    for p in pairs {
        let (k, v) = match p {
            Value::Tuple(items) if items.len() == 2 => {
                (items[0].clone(), items[1].clone())
            }
            _ => {
                return refusal(
                    "4012",
                    "maps:from_list/1 needs a list of {K, V} tuples".to_string(),
                );
            }
        };
        if matches!(k, Value::Float(_)) {
            return refusal(
                "4012",
                "maps: float map keys are not supported (no float-key semantics)"
                    .to_string(),
            );
        }
        out.push((k, v));
    }
    // Stable sort, so for equal keys the later pair stays later;
    // then keep the LAST of each key run (later wins).
    out.sort_by(|a, b| term_cmp(&a.0, &b.0));
    let mut dedup: Vec<(Value, Value)> = Vec::new();
    for (k, v) in out {
        if let Some(last) = dedup.last_mut() {
            if term_cmp(&last.0, &k) == Ordering::Equal {
                last.1 = v;
                continue;
            }
        }
        dedup.push((k, v));
    }
    Ok(Value::List(
        dedup
            .into_iter()
            .map(|(k, v)| Value::Tuple(vec![k, v]))
            .collect(),
    ))
}

/// Read a map value as (key, value) pairs. A plain list of 2-tuples
/// is accepted as a map (the evaluator cannot tell them apart; the
/// emitter's MapOut type is what marks a value as a map).
fn as_map(v: &Value, name: &str) -> EvalResult<Vec<(Value, Value)>> {
    match v {
        Value::List(items) => {
            let mut out = Vec::new();
            for it in items {
                match it {
                    Value::Tuple(p) if p.len() == 2 => {
                        out.push((p[0].clone(), p[1].clone()))
                    }
                    _ => {
                        return refusal(
                            "4012",
                            format!("{} on non-map", name),
                        );
                    }
                }
            }
            Ok(out)
        }
        _ => refusal("4012", format!("{} on non-map", name)),
    }
}

fn map_get(pairs: &[(Value, Value)], k: &Value, name: &str) -> EvalResult<Value> {
    for (kk, vv) in pairs {
        if term_cmp(kk, k) == Ordering::Equal {
            return Ok(vv.clone());
        }
    }
    refusal("4012", format!("{} key not present", name))
}

impl Evaluator {
    /// Handle a `maps:*` remote call. Returns `Some(result)` when
    /// the (module, name, arity) is a maps call, `None` otherwise
    /// (the caller falls through to the 4010 branch).
    pub(crate) fn ev_maps_call(
        &mut self,
        module: &str,
        name: &str,
        arg_vals: &[Value],
    ) -> Option<EvalResult<Value>> {
        if module != "maps" {
            return None;
        }
        match (name, arg_vals.len()) {
            ("from_list", 1) => Some(match &arg_vals[0] {
                Value::List(items) => map_from_pairs(items.clone()),
                _ => refusal(
                    "4012",
                    "maps:from_list/1 on non-list".to_string(),
                ),
            }),
            ("get", 2) => {
                let pairs = match as_map(&arg_vals[1], "maps:get/2") {
                    Ok(p) => p,
                    Err(e) => return Some(Err(e)),
                };
                Some(map_get(&pairs, &arg_vals[0], "maps:get/2"))
            }
            ("get", 3) => {
                let pairs = match as_map(&arg_vals[1], "maps:get/3") {
                    Ok(p) => p,
                    Err(e) => return Some(Err(e)),
                };
                Some(match map_get(&pairs, &arg_vals[0], "maps:get/3") {
                    Ok(v) => Ok(v),
                    Err(_) => Ok(arg_vals[2].clone()),
                })
            }
            ("put", 3) => {
                let mut pairs = match as_map(&arg_vals[2], "maps:put/3") {
                    Ok(p) => p,
                    Err(e) => return Some(Err(e)),
                };
                let (k, v) = (&arg_vals[0], &arg_vals[1]);
                if matches!(k, Value::Float(_)) {
                    return Some(refusal(
                        "4012",
                        "maps: float map keys are not supported (no float-key semantics)"
                            .to_string(),
                    ));
                }
                let mut done = false;
                for (kk, vv) in pairs.iter_mut() {
                    if term_cmp(kk, k) == Ordering::Equal {
                        *vv = v.clone();
                        done = true;
                    }
                }
                if !done {
                    pairs.push((k.clone(), v.clone()));
                }
                Some(map_from_pairs(
                    pairs
                        .into_iter()
                        .map(|(k, v)| Value::Tuple(vec![k, v]))
                        .collect(),
                ))
            }
            ("update", 3) => {
                let mut pairs = match as_map(&arg_vals[2], "maps:update/3") {
                    Ok(p) => p,
                    Err(e) => return Some(Err(e)),
                };
                let (k, v) = (&arg_vals[0], &arg_vals[1]);
                let mut found = false;
                for (kk, vv) in pairs.iter_mut() {
                    if term_cmp(kk, k) == Ordering::Equal {
                        *vv = v.clone();
                        found = true;
                    }
                }
                if !found {
                    return Some(refusal(
                        "4012",
                        "maps:update/3 key not present".to_string(),
                    ));
                }
                Some(map_from_pairs(
                    pairs
                        .into_iter()
                        .map(|(k, v)| Value::Tuple(vec![k, v]))
                        .collect(),
                ))
            }
            ("remove", 2) => {
                let pairs = match as_map(&arg_vals[1], "maps:remove/2") {
                    Ok(p) => p,
                    Err(e) => return Some(Err(e)),
                };
                let kept: Vec<Value> = pairs
                    .into_iter()
                    .filter(|(k, _)| term_cmp(k, &arg_vals[0]) != Ordering::Equal)
                    .map(|(k, v)| Value::Tuple(vec![k, v]))
                    .collect();
                Some(map_from_pairs(kept))
            }
            ("size", 1) => Some(match as_map(&arg_vals[0], "maps:size/1") {
                Ok(p) => Ok(Value::Int(p.len() as i64)),
                Err(e) => Err(e),
            }),
            ("keys", 1) => Some(match as_map(&arg_vals[0], "maps:keys/1") {
                Ok(p) => Ok(Value::List(p.into_iter().map(|(k, _)| k).collect())),
                Err(e) => Err(e),
            }),
            ("values", 1) => Some(match as_map(&arg_vals[0], "maps:values/1") {
                Ok(p) => Ok(Value::List(p.into_iter().map(|(_, v)| v).collect())),
                Err(e) => Err(e),
            }),
            ("to_list", 1) => Some(match &arg_vals[0] {
                Value::List(items) => Ok(Value::List(items.clone())),
                _ => refusal("4012", "maps:to_list/1 on non-map".to_string()),
            }),
            ("is_key", 2) => Some(match as_map(&arg_vals[1], "maps:is_key/2") {
                Ok(p) => Ok(Value::Atom(
                    p.iter()
                        .any(|(k, _)| term_cmp(k, &arg_vals[0]) == Ordering::Equal)
                        .to_string(),
                )),
                Err(e) => Err(e),
            }),
            _ => None,
        }
    }
}

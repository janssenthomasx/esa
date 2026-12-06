//! G41 A: guard comparison against a static string literal.
//!
//! A guard may compare a runtime char list against a string
//! literal (S equals "ab", S less than "m"). The old code refused
//! every list comparison in a guard (G30) because the while-loop
//! form needs statements. A static literal unrolls to a pure
//! expression over the runtime list (length plus per-char checks),
//! which is guard-legal: equality is a length check plus per-char
//! equality; ordering is the prefix rule expanded over the literal
//! positions, with short-circuit guards so an index is never read
//! past the runtime length.
//!
//! Both sides literal folds to a constant in Rust (indexing a
//! literal array in .sla is avoided). Any other shape returns None
//! and the caller keeps the G30 refusal.
use esa_ast::{Code, Ty, Val, Value};
use std::cmp::Ordering;

/// Chars of a static string value: a List statik of all Ints. A
/// string literal lowers to exactly this; an int-list literal with
/// the same chars is the same Erlang value, so it qualifies too.
fn static_chars(v: &Val) -> Option<Vec<i64>> {
    match &v.statik {
        Some(Value::List(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for it in items {
                match it {
                    Value::Int(n) => out.push(*n),
                    _ => return None,
                }
            }
            Some(out)
        }
        _ => None,
    }
}

/// Lexicographic order of two char lists (Erlang list order:
/// element-wise, the shorter prefix is smaller).
fn cmp_chars(a: &[i64], b: &[i64]) -> Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        match x.cmp(y) {
            Ordering::Equal => {}
            o => return o,
        }
    }
    a.len().cmp(&b.len())
}

/// Pure-expression comparison of a runtime char list against
/// static chars. `arr` and `len` are the Pair array and length
/// expressions of the runtime side. Every subexpression is
/// parenthesised, so .sla operator precedence cannot change the
/// meaning; the `||` guards short-circuit, so an index is never
/// read at or past the runtime length.
fn unroll(op: &str, arr: &str, len: &str, chars: &[i64]) -> Option<String> {
    let n = chars.len();
    // Equality: length plus per-char equality (an empty literal
    // is a length-only check).
    let mut eq_parts = vec![format!("({} == {})", len, n)];
    for (i, c) in chars.iter().enumerate() {
        eq_parts.push(format!("({}[{}] == {})", arr, i, c));
    }
    let eq = format!("({})", eq_parts.join(" && "));
    // Less-than: one term per literal position (equal prefix so
    // far, then a smaller char) plus the strict-prefix term (the
    // runtime list ends first with an equal prefix).
    let mut lt_terms: Vec<String> = Vec::new();
    for k in 0..n {
        let mut term = vec![format!("({} > {})", len, k)];
        for i in 0..k {
            term.push(format!("({}[{}] == {})", arr, i, chars[i]));
        }
        term.push(format!("({}[{}] < {})", arr, k, chars[k]));
        lt_terms.push(format!("({})", term.join(" && ")));
    }
    if n > 0 {
        let mut prefix = vec![format!("({} < {})", len, n)];
        for i in 0..n {
            prefix.push(format!(
                "(({} <= {}) || ({}[{}] == {}))",
                len, i, arr, i, chars[i]
            ));
        }
        lt_terms.push(format!("({})", prefix.join(" && ")));
    }
    let lt = if lt_terms.is_empty() {
        "false".to_string()
    } else {
        format!("({})", lt_terms.join(" || "))
    };
    let inner = match op {
        "==" | "=:=" => eq,
        "/=" | "=/=" => format!("(!({}))", eq),
        "<" => lt,
        "=<" => format!("(({}) || ({}))", lt, eq),
        ">" => format!("(!(({}) || ({})))", lt, eq),
        ">=" => format!("(!({}))", lt),
        _ => return None,
    };
    Some(format!("({})", inner))
}

/// Try a guard string comparison. Returns Some(expression) when one
/// side is a static string (chars known) and the other is a runtime
/// char list, or when both sides are static strings (folded to a
/// constant in Rust). Returns None for any other shape; the caller
/// keeps the G30 refusal. Var-vs-var guard strings stay refused:
/// neither side has known chars, so there is nothing to unroll.
pub(crate) fn try_guard_str(op: &str, l: &Val, r: &Val) -> Option<String> {
    // The lexer sometimes leaves a trailing space on the exact
    // equality operator; trim before matching.
    let op = op.trim();
    match op {
        "==" | "/=" | "=:=" | "=/=" | "<" | "=<" | ">" | ">=" => {}
        _ => return None,
    }
    let lc = static_chars(l);
    let rc = static_chars(r);
    match (lc, rc) {
        (Some(a), Some(b)) => {
            // Both sides static: fold in Rust.
            let ord = cmp_chars(&a, &b);
            let yes = match op {
                "==" | "=:=" => ord == Ordering::Equal,
                "/=" | "=/=" => ord != Ordering::Equal,
                "<" => ord == Ordering::Less,
                "=<" => ord != Ordering::Greater,
                ">" => ord == Ordering::Greater,
                ">=" => ord != Ordering::Less,
                _ => unreachable!(),
            };
            Some(yes.to_string())
        }
        (Some(chars), None) => match (&r.code, &r.ty) {
            (Code::Pair(arr, len), Ty::List(e, _)) if **e == Ty::I64 => {
                unroll(op, arr, len, &chars)
            }
            _ => None,
        },
        (None, Some(chars)) => match (&l.code, &l.ty) {
            (Code::Pair(arr, len), Ty::List(e, _)) if **e == Ty::I64 => {
                unroll(op, arr, len, &chars)
            }
            _ => None,
        },
        (None, None) => None,
    }
}

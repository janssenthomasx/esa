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
//! literal array in .sla is avoided). Var-vs-var (G44) calls a
//! synthesized helper instead of unrolling (see try_guard_str);
//! any other shape returns None and the caller keeps the G30 refusal.
use crate::Translator;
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
/// char list, when both sides are static strings (folded to a
/// constant in Rust), or — G44 — when both sides are runtime char
/// lists (a call to a synthesized `__erlsa_guard_str_ord_N`
/// helper, registered on the translator). Returns None for any other
/// shape; the caller keeps the G30 refusal.
pub(crate) fn try_guard_str(
    op: &str,
    l: &Val,
    r: &Val,
    tr: &mut Translator,
) -> Option<String> {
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
        (None, None) => match (&l.code, &l.ty, &r.code, &r.ty) {
            (
                Code::Pair(arr_l, len_l),
                Ty::List(le, nl),
                Code::Pair(arr_r, len_r),
                Ty::List(re, nr),
            ) if **le == Ty::I64
                && **re == Ty::I64
                && is_direct_param(arr_l, len_l)
                && is_direct_param(arr_r, len_r) =>
            {
                let n = tr.guard_str_helper_n;
                tr.guard_str_helper_n += 1;
                let name = format!("__erlsa_guard_str_ord_{}", n);
                tr.guard_str_helpers
                    .push(guard_str_ord_helper(&name, *nl, *nr));
                let call = format!(
                    "{}({}, {}, {}, {})",
                    name, arr_l, len_l, arr_r, len_r
                );
                Some(match op {
                    "==" | "=:=" => format!("({} == 0)", call),
                    "/=" | "=/=" => format!("({} != 0)", call),
                    "<" => format!("({} < 0)", call),
                    "=<" => format!("({} <= 0)", call),
                    ">" => format!("({} > 0)", call),
                    ">=" => format!("({} >= 0)", call),
                    _ => return None,
                })
            }
            _ => None,
        },
    }
}

/// True iff a Pair operand is a whole list parameter: the array is a
/// plain identifier and the length is exactly its "{name}_len" (see
/// scalarpat.rs: a plain Var list parameter binds as (name, name_len)).
/// A tail view binds (name, "(name_len - k)") and a materialised temp
/// carries a different length name, so both fail here and keep the
/// G30 refusal — the helper reads arr[0..len] and must see the whole
/// array, not a shifted view.
fn is_direct_param(arr: &str, len: &str) -> bool {
    !arr.is_empty()
        && arr
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && len == format!("{}_len", arr)
}

/// The .sla text of one `__erlsa_guard_str_ord_N` helper: the
/// three-way lexicographic comparison of two runtime char lists
/// (Erlang list order: element-wise, the shorter prefix is
/// smaller). Returns -1/0/1; the guard call site compares it
/// against 0 per operator. `nl`/`nr` are the DECLARED array sizes
/// of the two operands (see try_guard_str); the helper reads only
/// arr[0..len], so a shorter runtime length is safe. Shape mirrors
/// the K1 probe (if-blocks end `};`, while does not).
fn guard_str_ord_helper(name: &str, nl: usize, nr: usize) -> String {
    let lines = vec![
        format!(
            "fn {}(a: [i64; {}], an: i64, b: [i64; {}], bn: i64) -> i64 {{",
            name, nl, nr
        ),
        "    let ord = 0;".to_string(),
        "    let i = 0;".to_string(),
        "    let min_len = an;".to_string(),
        "    if bn < an {".to_string(),
        "        min_len = bn;".to_string(),
        "    };".to_string(),
        "    while ord == 0 && i < min_len {".to_string(),
        "        if a[i] < b[i] {".to_string(),
        "            ord = -1;".to_string(),
        "        };".to_string(),
        "        if a[i] > b[i] {".to_string(),
        "            ord = 1;".to_string(),
        "        };".to_string(),
        "        i = i + 1;".to_string(),
        "    }".to_string(),
        "    if ord == 0 {".to_string(),
        "        if an < bn {".to_string(),
        "            ord = -1;".to_string(),
        "        };".to_string(),
        "        if an > bn {".to_string(),
        "            ord = 1;".to_string(),
        "        };".to_string(),
        "    };".to_string(),
        "    return ord;".to_string(),
        "}".to_string(),
    ];
    lines.join("\n")
}

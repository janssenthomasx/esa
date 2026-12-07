//! Late-gate exam cases (G42-G43), split out of cases.rs
//! (700-line file cap). Order and content identical to the
//! pre-split cases(); G44+ stays in cases.rs.

use crate::cases::{Baseline, Case, REPO};

/// G42-G43 cases, in original order.
pub fn cases_late() -> Vec<Case> {
    let mut v = Vec::new();
    // G42: hetero-vs-uniform ordering, hetero flat-list return,
    // nested coerce, cons F64 tail, literal-string call padding.
    // Scope per muse #36655. All Rust baselines.
    for n in [
        "list_ord_hetero_uni",
        "list_ord_hetero_uni_le",
        "list_mk_hetero_ret",
        "list_coerce_nested",
        "list_cons_f64_head",
        "list_str_call_pad",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G43: hetero-vs-hetero ordering (literal + =<) and hetero
    // return printed directly. Scope per muse #37185. All Rust
    // baselines.
    for n in [
        "list_ord_hetero_hetero",
        "list_ord_hetero_hetero_le",
        "list_print_hetero_ret",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    v
}

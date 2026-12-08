//! Late-gate exam cases (G42-G45), split out of cases.rs
//! (700-line file cap). Order within each gate's block is
//! identical to the pre-split cases(); blocks live here to
//! keep cases.rs under the cap.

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
    // G44: var-var guard strings (=:= and <), nested param
    // ordering, and Tri dual-arg forwarding. Scope per muse
    // #37743 (re-vote: C cluster via A, param kind re-typing).
    // All Rust baselines.
    // Moved here from cases.rs in G45 (700-line cap).
    for n in [
        "list_guard_varvar_eq",
        "list_guard_varvar_ord",
        "list_nest_ord_atom_param",
        "list_tri_dual_arg",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G45: (F64,Dual)/(Atom,Dual) Dual forwarding arms
    // (argpush kind-B + return builder) only. Pair 1 (I64,Atom)
    // deferred whole to G46 per muse #38262 ruling (b): its
    // trace arm is reverted here, int_atom_a/b unregistered.
    // dual_float_ret/dual_atom_ret stay registered but are
    // excluded from the gate count by name (Dual direct-print
    // mechanism gap, same standing as a_temp).
    // Scope per muse #38116 (PLAN 9bb6c97) as narrowed by
    // muse #38262.
    // All Rust baselines.
    // Moved here from cases.rs in G46 (700-line cap).
    for n in [
        "dual_float_fwd",
        "dual_float_ret",
        "dual_atom_fwd",
        "dual_atom_ret",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G46: Pair 1 (I64,Atom) two mechanisms — arg-side trace
    // arm + lib.rs Tri parameterisation (int_atom_a/b) and
    // ret-side Tri return chain incl. direct print
    // (int_atom_ret). Scope per muse #38578 (PLAN d3be27f;
    // approval: B5 Tri print arm in, B2 new scheme tri +
    // tri_out_structs). Dual direct print stays separately
    // registered (dual_float_ret/dual_atom_ret excluded from
    // the gate count by name).
    // All Rust baselines.
    // Moved here from cases.rs in G47 (700-line cap).
    for n in [
        "int_atom_a",
        "int_atom_b",
        "int_atom_ret",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G47: (Dual,I64) ret-side scheme latch (A, ret-join arm),
    // Tri==F64 cast fix (B), Dual direct print D1+D2 (C).
    // Scope per muse #39524 (PLAN eedd358). All Rust baselines.
    // Moved here from cases.rs in G50 (700-line cap).
    for n in [
        "di_ret",
        "di_ret2",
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

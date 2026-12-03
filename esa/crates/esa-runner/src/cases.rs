//! esa-check case list: the exam cases (name, source, golden,
//! generated dir, baseline kind) and the repo path. Split out of
//! main.rs (700-line file cap); the runner logic stays in main.rs.

pub const REPO: &str = "/media/vdb/erlsa";
pub const TRIAL: &str = "/media/vdb/beacon-erlang-trial";

/// Where a case's byte-compare baseline comes from (G4).
/// Python: the frozen translator's output (esa/py-baseline/<name>.sla).
/// Rust: reviewed Rust expected output (esa/expected-rust/<name>.sla),
/// for new-capability cases the frozen Python translator cannot
/// express (it refuses them or mistranslates them the same way the
/// old Rust code did). Independent verification still applies to both:
/// evaluator + @test + build-exe stdout byte-identical to the native
/// golden. Each Rust-baseline case records its divergence reason in
/// its exam README and in RESULT-gate4.md.
#[derive(Clone, Copy, PartialEq)]
pub enum Baseline {
    Python,
    Rust,
}

pub struct Case {
    pub name: &'static str,
    pub src: String,
    pub golden: String,
    pub gen_dir: String,
    pub baseline: Baseline,
}

pub fn cases() -> Vec<Case> {
    let mut v = vec![
        Case {
            name: "a_temp",
            src: format!("{}/a_temp.erl", TRIAL),
            golden: format!("{}/golden-a.txt", TRIAL),
            gen_dir: format!("{}/gen", TRIAL),
            baseline: Baseline::Python,
        },
        Case {
            name: "b_actor",
            src: format!("{}/b_actor.erl", TRIAL),
            golden: format!("{}/golden-b.txt", TRIAL),
            gen_dir: format!("{}/gen", TRIAL),
            baseline: Baseline::Python,
        },
        Case {
            name: "c_bits",
            src: format!("{}/c_bits.erl", TRIAL),
            golden: format!("{}/golden-c.txt", TRIAL),
            gen_dir: format!("{}/gen", TRIAL),
            baseline: Baseline::Python,
        },
        Case {
            name: "actor_msg",
            src: format!("{}/exam/actor_msg/actor_msg.esa", REPO),
            golden: format!("{}/exam/actor_msg/golden.txt", REPO),
            gen_dir: format!("{}/exam/actor_msg/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "actor_two",
            src: format!("{}/exam/actor_two/actor_two.esa", REPO),
            golden: format!("{}/exam/actor_two/golden.txt", REPO),
            gen_dir: format!("{}/exam/actor_two/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "binary2",
            src: format!("{}/exam/binary2/binary2.esa", REPO),
            golden: format!("{}/exam/binary2/golden.txt", REPO),
            gen_dir: format!("{}/exam/binary2/gen", REPO),
            baseline: Baseline::Python,
        },
        // G13: error_map moved from the Python baseline to a Rust
        // baseline. The frozen Python translator emits each case
        // clause as an independent `if`, so a statically-true guard
        // plus a catch-all both execute (it prints the catch-all's
        // output too). The G13 case fix chains clauses with
        // else-if/else, so only the first matching branch runs.
        // The Python baseline keeps the buggy emission; the Rust
        // expected output is the corrected one (stdout still
        // byte-identical to the native golden).
        Case {
            name: "error_map",
            src: format!("{}/exam/error_map/error_map.esa", REPO),
            golden: format!("{}/exam/error_map/golden.txt", REPO),
            gen_dir: format!("{}/exam/error_map/gen", REPO),
            baseline: Baseline::Rust,
        },
        Case {
            name: "exc_mixed",
            src: format!("{}/exam/exc_mixed/exc_mixed.esa", REPO),
            golden: format!("{}/exam/exc_mixed/golden.txt", REPO),
            gen_dir: format!("{}/exam/exc_mixed/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "guard",
            src: format!("{}/exam/guard/guard_case.esa", REPO),
            golden: format!("{}/exam/guard/golden.txt", REPO),
            gen_dir: format!("{}/exam/guard/gen", REPO),
            // Rust (G9 L8): the frozen Python translator emits the
            // old single-slot dual form; the Rust output uses the
            // (flag, int slot, float slot) triple. The Rust baseline
            // was reviewed byte-by-byte — the diff is the triple
            // only (signature, slot reads, call-site triples).
            baseline: Baseline::Rust,
        },
        Case {
            name: "list_ops",
            src: format!("{}/exam/list_ops/list_ops.esa", REPO),
            golden: format!("{}/exam/list_ops/golden.txt", REPO),
            gen_dir: format!("{}/exam/list_ops/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "list_bif",
            src: format!("{}/exam/list_bif/list_bif.esa", REPO),
            golden: format!("{}/exam/list_bif/golden.txt", REPO),
            gen_dir: format!("{}/exam/list_bif/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "match_depth",
            src: format!("{}/exam/match_depth/match_depth.esa", REPO),
            golden: format!("{}/exam/match_depth/golden.txt", REPO),
            gen_dir: format!("{}/exam/match_depth/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "str_bif",
            src: format!("{}/exam/str_bif/str_bif.esa", REPO),
            golden: format!("{}/exam/str_bif/golden.txt", REPO),
            gen_dir: format!("{}/exam/str_bif/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "try2",
            src: format!("{}/exam/try2/try2.esa", REPO),
            golden: format!("{}/exam/try2/golden.txt", REPO),
            gen_dir: format!("{}/exam/try2/gen", REPO),
            baseline: Baseline::Python,
        },
        // G4: +8 (14 -> 22).
        Case {
            name: "tag_nested",
            src: format!("{}/exam/tag_nested/tag_nested.esa", REPO),
            golden: format!("{}/exam/tag_nested/golden.txt", REPO),
            gen_dir: format!("{}/exam/tag_nested/gen", REPO),
            // Rust: nested-tuple tag fix (item 1); the frozen Python
            // translator has the same bug and emits the contradictory
            // `inp.tag == 1 && inp.tag == 2` condition.
            baseline: Baseline::Rust,
        },
        Case {
            name: "tag_two",
            src: format!("{}/exam/tag_two/tag_two.esa", REPO),
            golden: format!("{}/exam/tag_two/golden.txt", REPO),
            gen_dir: format!("{}/exam/tag_two/gen", REPO),
            // Rust: per-function clause_conds fix (item 1); Python
            // shares the shared-slot bug, so its output drops f's
            // LenEq/HeadEq conditions.
            baseline: Baseline::Rust,
        },
        Case {
            name: "clauses_guard",
            src: format!("{}/exam/clauses_guard/clauses_guard.esa", REPO),
            golden: format!("{}/exam/clauses_guard/golden.txt", REPO),
            gen_dir: format!("{}/exam/clauses_guard/gen", REPO),
            // Rust: `=:=` guard (item 2); the frozen Python parser
            // cannot parse `=:=` (same trailing-space quirk the Rust
            // parser had before this gate's fix).
            baseline: Baseline::Rust,
        },
        Case {
            name: "case_deep",
            src: format!("{}/exam/case_deep/case_deep.esa", REPO),
            golden: format!("{}/exam/case_deep/golden.txt", REPO),
            gen_dir: format!("{}/exam/case_deep/gen", REPO),
            // Rust: case deep tuple/list patterns (item 2); Python
            // refuses them 4014.
            baseline: Baseline::Rust,
        },
        Case {
            name: "fun_lists",
            src: format!("{}/exam/fun_lists/fun_lists.esa", REPO),
            golden: format!("{}/exam/fun_lists/golden.txt", REPO),
            gen_dir: format!("{}/exam/fun_lists/gen", REPO),
            // Rust: lists:map/2 + lists:filter/2 (item 3); Python
            // refuses them 4010.
            baseline: Baseline::Rust,
        },
        Case {
            name: "fun_capture",
            src: format!("{}/exam/fun_capture/fun_capture.esa", REPO),
            golden: format!("{}/exam/fun_capture/golden.txt", REPO),
            gen_dir: format!("{}/exam/fun_capture/gen", REPO),
            // Rust: `fun name/arity` capture (item 3); Python refuses
            // the capture 4007 (and 4011 for the uncaptured function).
            baseline: Baseline::Rust,
        },
        Case {
            name: "comp_basic",
            src: format!("{}/exam/comp_basic/comp_basic.esa", REPO),
            golden: format!("{}/exam/comp_basic/golden.txt", REPO),
            gen_dir: format!("{}/exam/comp_basic/gen", REPO),
            baseline: Baseline::Python,
        },
        Case {
            name: "comp_sum",
            src: format!("{}/exam/comp_sum/comp_sum.esa", REPO),
            golden: format!("{}/exam/comp_sum/golden.txt", REPO),
            gen_dir: format!("{}/exam/comp_sum/gen", REPO),
            baseline: Baseline::Python,
        },
        // G5: +8 (22 -> 30). All Rust baselines: the frozen Python
        // translator has no mailbox model (multi-clause receive,
        // after, link/monitor/trap_exit are all refused there).
        Case {
            name: "sel_multi",
            src: format!("{}/exam/sel_multi/sel_multi.esa", REPO),
            golden: format!("{}/exam/sel_multi/golden.txt", REPO),
            gen_dir: format!("{}/exam/sel_multi/gen", REPO),
            // Rust: multi-clause selective receive (item 1).
            baseline: Baseline::Rust,
        },
        Case {
            name: "sel_guard",
            src: format!("{}/exam/sel_guard/sel_guard.esa", REPO),
            golden: format!("{}/exam/sel_guard/golden.txt", REPO),
            gen_dir: format!("{}/exam/sel_guard/gen", REPO),
            // Rust: guard-split receive clauses (item 1).
            baseline: Baseline::Rust,
        },
        Case {
            name: "sel_skip",
            src: format!("{}/exam/sel_skip/sel_skip.esa", REPO),
            golden: format!("{}/exam/sel_skip/golden.txt", REPO),
            gen_dir: format!("{}/exam/sel_skip/gen", REPO),
            // Rust: non-matching message stays queued, later message
            // skips past it (item 1).
            baseline: Baseline::Rust,
        },
        Case {
            name: "sel_after",
            src: format!("{}/exam/sel_after/sel_after.esa", REPO),
            golden: format!("{}/exam/sel_after/golden.txt", REPO),
            gen_dir: format!("{}/exam/sel_after/gen", REPO),
            // Rust: main-side after 0 + after 100 timeouts (item 1).
            baseline: Baseline::Rust,
        },
        Case {
            name: "sel_after_inf",
            src: format!("{}/exam/sel_after_inf/sel_after_inf.esa", REPO),
            golden: format!("{}/exam/sel_after_inf/golden.txt", REPO),
            gen_dir: format!("{}/exam/sel_after_inf/gen", REPO),
            // Rust: after infinity with a matching message (item 1).
            baseline: Baseline::Rust,
        },
        Case {
            name: "trap_exit",
            src: format!("{}/exam/trap_exit/trap_exit.esa", REPO),
            golden: format!("{}/exam/trap_exit/golden.txt", REPO),
            gen_dir: format!("{}/exam/trap_exit/gen", REPO),
            // Rust: link + trap_exit + normal exit (items 2-3).
            baseline: Baseline::Rust,
        },
        Case {
            name: "mon_down",
            src: format!("{}/exam/mon_down/mon_down.esa", REPO),
            golden: format!("{}/exam/mon_down/golden.txt", REPO),
            gen_dir: format!("{}/exam/mon_down/gen", REPO),
            // Rust: monitor + DOWN on exit(boom) (item 2).
            baseline: Baseline::Rust,
        },
        Case {
            name: "unlink_demo",
            src: format!("{}/exam/unlink_demo/unlink_demo.esa", REPO),
            golden: format!("{}/exam/unlink_demo/golden.txt", REPO),
            gen_dir: format!("{}/exam/unlink_demo/gen", REPO),
            // Rust: unlink + demonitor, no EXIT/DOWN (items 2-3).
            baseline: Baseline::Rust,
        },
    ];
    // G6: +5 (30 -> 35). All Rust baselines: the frozen Python
    // translator has no mailbox model (multi-clause receive, after,
    // receive-as-value, link/monitor/trap_exit are all refused there).
    for n in ["after_wait_hit", "after_wait_timeout", "after_inf_wait", "after_inf_end", "fan_sum"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G7 item A: +2 (35 -> 37). Main-side receive-after true wait:
    // the server replies late (self-send + next-round reply) and
    // main waits after 5 / after infinity for it. Rust baselines:
    // the frozen Python translator has no mailbox model.
    for n in ["main_after_wait", "main_after_inf"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G7 item B: +2 (37 -> 39). Receive-as-value in client
    // functions: the client collects the server reply from the
    // caller's mailbox (MbRet threads the updated mailbox back) and
    // returns it; main prints it. Rust baselines: the frozen Python
    // translator has no mailbox model.
    for n in ["client_recv", "client_two"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G7 item C: +3 (39 -> 42). Non-trap abnormal exit kills main:
    // the linked worker's exit(boom) ends main with the reason code
    // printed (ruling A); trap and normal-exit controls keep native
    // goldens. Rust baselines: the frozen Python translator has no
    // mailbox model (link/monitor/trap_exit are all refused there).
    for n in ["kill_boom", "trap_boom", "link_normal"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G8: +3 (42 -> 45). Parameter runtime representation (D):
    // D1 tuple parameter as (tag, payload), D2 list parameter as
    // (arr, len). Rust baselines: the frozen Python translator
    // refuses both shapes 4012 (TupleVal has no rendering; a list
    // parameter has no array pair).
    for n in ["tuple_param", "list_param_head", "list_param_sum"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G9: +3 (45 -> 48). Value-representation typing (L6 + L8):
    // L6 tagchain field typing (Atom joins into I64 as code),
    // L8 dual-param triple slots (int slot, float slot, flag).
    // Rust baselines: the frozen Python translator refuses the
    // tagchain shape 4011 and mistranslates dual float values
    // (passes 0 in the i64 slot) the same way the old Rust code did.
    for n in ["tag_chain", "dual_float", "dual_guard_order"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G10: +1 (48 -> 49). L7 other_tag fallback mis-trigger: a struct
    // function with a tag-less guarded clause; tuple-literal call
    // sites only (a non-struct call site is refused 4011, see
    // neg_tagless_fallback). Rust baseline: the frozen Python
    // translator cannot parse `=:=` guards (same as clauses_guard).
    for n in ["tagless_guard"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G11: +5 (49 -> 54). Cross-eval 4012 gaps, now implemented:
    // accumulator return derivation (sum100k/nested), deep
    // evaluator (strcat/bubble sizes), scalar list patterns +
    // runtime cons + list-returning scalar fns
    // (bubble/wordfreq). Rust baselines: the frozen Python
    // translator refuses all five (4012) the same way the old
    // Rust code did; each .esa is byte-identical to its cross/
    // source (muse #26503: no reshaping).
    for n in ["x_sum100k", "x_nested", "x_strcat", "x_bubble", "x_wordfreq"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G12: +2 (54 -> 56). Fresh gap census (PLAN-gate12.md):
    // C1 listrec out-struct as a list value (length/lists:sum/
    // map source), C2 string:len/1 + string:concat/2. Rust
    // baselines: the frozen Python translator refuses both shapes
    // (listrec result is not a list there; string:* is 4010).
    for n in ["listrec_len", "str_len_concat"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G13: +13 (56 -> 69). C1 conv BIFs, C2 numeric BIFs, C3 tuple
    // BIFs, C4 lists/string BIFs, C5 guard BIFs, C6 ~s, C7 remote
    // fun capture, C8 try..of, C9 spawn_link/monitor, K2 maps
    // (sorted assoc-list, muse #26801 ruling A). Rust baselines:
    // the frozen Python translator refuses all thirteen (BIFs 4011,
    // remote calls 4010, maps 4001/4010, try..of and fun capture
    // unimplemented there). The PLAN's "56 -> 66 (+10)" counts the
    // ten C1-C9 cases; the three K2 cases are the +3 the PLAN adds
    // when ruling A lands, so the total is 69 (the a_temp known base
    // defect is not counted in the gate calibre).
    for n in [
        "conv_bifs",
        "num_bifs",
        "tuple_bifs",
        "list_bifs",
        "str_tokens",
        "guard_bifs",
        "fmt_sw",
        "fun_capture_remote",
        "try_of",
        "spawn_link_monitor",
        "maps_basic",
        "maps_literal",
        "maps_nested",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G14: +18 (69 -> 87). C1 L14 receive leak, C2 L17 link
    // helpers, C3 records, C5 case catch-all not last, C6 case in
    // expression position, C7 is_* in expression position, C8
    // maps:get nested is_map (already passing), C9 empty map.
    // Rust baselines: the frozen Python translator refuses
    // seventeen of the eighteen (exit/1 4009 in the actor servers,
    // records 4002, case-expr 4012, maps 4001); the eighteenth,
    // case_catchall_mid, it emits with independent `if`s (the same
    // bug G13 fixed for error_map), so its exe prints "b" and "c"
    // while the golden is "b" alone — the Rust expected output is
    // the corrected else-if chain. The PLAN's "69 -> 86 (+17)"
    // counts the seventeen named there; rec_fn is the +1: its probe
    // passed full 4-stage on re-test (the tracer did not refuse),
    // so it is locked as a positive per the G13 C8 precedent.
    for n in [
        "recv_bind",
        "recv_tuple",
        "recv_multi",
        "link_client",
        "link_client_ret",
        "unlink_client",
        "monitor_client",
        "rec_basic",
        "rec_default",
        "rec_update",
        "rec_match",
        "rec_age",
        "rec_fn",
        "case_expr",
        "case_catchall_mid",
        "pred_expr",
        "maps_empty",
        "maps_nested_ismap",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G15: +12 (87 -> 99). K11 already-passing locks (5):
    // atom_literal_print, map_intkeys, map_strtolist, rec_print,
    // rec_update_nonvar. Implementation (7): K4 lists:nth/2
    // (nth_literal, nth_param, str_tokens_idx — the last also
    // retires the G13 string:tokens zero-placeholder, replaced by
    // a real nested array); K3 maps:keys/values on string maps
    // (map_strkeys, map_strvals — the result is a list of char
    // lists, not Bytes, so the nested-array form in
    // render_static_value carries it); K9 numeric predicates and
    // bare fun literal in expression position (pred_num — the
    // exam file also covers is_number/1, which the census probe
    // did not — pred_num, funlit_isfunc). All Rust baselines.
    for n in [
        "atom_literal_print",
        "map_intkeys",
        "map_strtolist",
        "rec_print",
        "rec_update_nonvar",
        "nth_literal",
        "nth_param",
        "str_tokens_idx",
        "map_strkeys",
        "map_strvals",
        "pred_num",
        "funlit_isfunc",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G16: +2 (99 -> 101). K9 guard is_number (numeric call sites)
    // and expression-position is_binary (guard_isnum_num,
    // expr_isbinary). Guard-position is_binary stays refused 4003
    // (neg_guard repurposed to it); the mixed numeric+atom
    // is_number probe q_guard_isnumber is pinned as negative
    // neg_guard_isnumber in G17 (4011; dual params cannot carry
    // atoms — same pre-existing limit as is_integer with an atom
    // call site). All Rust baselines.
    for n in ["guard_isnum_num", "expr_isbinary"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G18: +11 (101 -> 112). K1 map across function boundaries
    // (map_arg, map_arg_upd, map_ret, map_ret_put, map_arg_multi,
    // map_fwd, map_nested_arg, map_ret_var, map_id, map_ret_nested)
    // and the K4 static-index control (nth_static_rt_ok). The
    // nested-map return (map_ret_nested) passed the census four
    // stages with no double-free, so the shallow pair copy in
    // build_map_return_struct stands. All Rust baselines.
    for n in [
        "map_arg",
        "map_arg_upd",
        "map_ret",
        "map_ret_put",
        "map_arg_multi",
        "map_fwd",
        "map_nested_arg",
        "map_ret_var",
        "map_id",
        "map_ret_nested",
        "nth_static_rt_ok",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G20: +3 (128 -> 131). Item 1 maps:get 3+ deep copy incl.
    // helper-return classification (map_get_deep3, map_get_deep3b);
    // Item 2 binary literal map keys (map_bin_keys). All Rust
    // baselines.
    // G21: +2 (131 -> 133). Item 1 Bytes ordering via bytes_cmp
    // (bytes_ord); Item 2 mixed binary/non-binary fold by Erlang
    // term order (bytes_mixed). All Rust baselines.
    for n in ["bytes_ord", "bytes_mixed"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G23: +2 (133 -> 135). ByteSlice comparisons: slice vs Bytes /
    // slice ordering and equality via materialization (slice_cmp);
    // slice vs non-binary mixed fold by Erlang term order
    // (slice_mixed). All Rust baselines. No native goldens (see
    // PLAN-gate23 §2: binary patterns on strings are badmatch in
    // Erlang; esa treats a string as a byte array).
    for n in ["slice_cmp", "slice_mixed"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G24: +2 (135 -> 137). Dual (float/atom) vs Bytes: guarded
    // direct comparisons (dual_cmp: <, ==, /=, > both sides) and
    // the trace-Dual helper shape (dual_helper: guard-less helper
    // + two-param alignment shape, Dual vs ByteSlice). All Rust
    // baselines. dual_cmp has a native golden; dual_helper's slice
    // lines are exe first-run (binary patterns on strings are
    // badmatch in Erlang; esa treats a string as a byte array).
    for n in ["dual_cmp", "dual_helper"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    for n in ["map_get_deep3", "map_get_deep3b", "map_bin_keys"] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G19: +16 (112 -> 128). Item 1 runtime maps ops on parameter
    // maps (map_rt_keys, map_rt_values, map_rt_tolist, map_rt_size,
    // map_rt_iskey, map_rt_remove); Item 2 string-keyed maps as
    // parameters (map_rt_byteskey, map_rt_byteskey_size,
    // map_rt_byteskey_iskey); Item 3 nested map values in runtime
    // put (map_rt_put_nested); Item 4 cross-call-site inner-capacity
    // widening (map_rt_widen_cap); Item 5 guard is_binary
    // (guard_isbinary); Item 6 Bytes == and list printing
    // (bytes_eq, bytes_list_print, list_str, list_nested). The
    // runtime list-return machinery also fixed three pre-existing
    // shared gaps (helper functions returning maps:keys/to_list/
    // is_key on static maps failed the same way). All Rust baselines.
    for n in [
        "map_rt_keys",
        "map_rt_values",
        "map_rt_tolist",
        "map_rt_size",
        "map_rt_iskey",
        "map_rt_remove",
        "map_rt_byteskey",
        "map_rt_byteskey_size",
        "map_rt_byteskey_iskey",
        "map_rt_put_nested",
        "map_rt_widen_cap",
        "guard_isbinary",
        "bytes_eq",
        "bytes_list_print",
        "list_str",
        "list_nested",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G25: +9 (137 -> 146). Tri three-form params (tri_param,
    // tri_helper), is_number via Tri (guard_isnumber), binary/list
    // union (guard_isbinary_mixed, guard_isbinary_helper), Bytes
    // keys/values op consumed by length (keys_len, values_len),
    // Dual returns (dual_ret, dual_ret_helper). All Rust baselines.
    for n in [
        "tri_param",
        "tri_helper",
        "guard_isnumber",
        "guard_isbinary_mixed",
        "guard_isbinary_helper",
        "keys_len",
        "values_len",
        "dual_ret",
        "dual_ret_helper",
    ] {
        v.push(Case {
            name: n,
            src: format!("{}/exam/{}/{}.esa", REPO, n, n),
            golden: format!("{}/exam/{}/golden.txt", REPO, n),
            gen_dir: format!("{}/exam/{}/gen", REPO, n),
            baseline: Baseline::Rust,
        });
    }
    // G26: +1 (146 -> 147). Item A maps:keys on a string-keyed
    // runtime (parameter) map returned from a helper (keys_ret),
    // consumed by length/1. All Rust baselines.
    for n in ["keys_ret"] {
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

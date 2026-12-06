# Gate 1 negative set (ERLSA-xxxx expected refusal codes)

Each case must be refused at translation time with exactly the
code listed below; a silent translation or a wrong code fails.

- neg_map.esa -> ERLSA-4012
- neg_record.esa -> ERLSA-4002
- neg_binseg.esa -> ERLSA-4004
- neg_comp2.esa -> ERLSA-4005
- neg_try.esa -> ERLSA-4006
- neg_fun.esa -> ERLSA-4007
- neg_if.esa -> ERLSA-4008
- neg_throw.esa -> ERLSA-4009
- neg_remote.esa -> ERLSA-4010
- neg_untypable.esa -> ERLSA-4011
- neg_macro.esa -> ERLSA-4012
- neg_dynprint.esa -> ERLSA-4013
- neg_pattern.esa -> ERLSA-4014

Codes: 4001 maps, 4002 records, 4003 unsupported guard,
4004 binary segment, 4005 comprehension, 4006 try/catch,
4007 higher-order fun, 4008 Erlang if, 4009 throw/exit/error,
4010 unsupported remote call, 4011 untypable, 4012 unrecognized
shape, 4013 dynamic list print, 4014 unsupported pattern.

- neg_record_field.esa -> ERLSA-4012
- neg_map_get.esa -> ERLSA-4012
- neg_string.esa -> ERLSA-4010

- neg_actor_multi.esa -> ERLSA-3002
- neg_actor_after.esa -> ERLSA-3003
- neg_actor_self.esa -> ERLSA-3002
- neg_actor_link.esa -> ERLSA-3004
- neg_actor_norecv.esa -> ERLSA-3005
- neg_exit.esa -> ERLSA-4009
- neg_error_call.esa -> ERLSA-4009
- neg_catch_throw.esa -> ERLSA-4006

- neg_comp_pat.esa -> ERLSA-4005
- neg_map_nonfun.esa -> ERLSA-4007
- neg_funref_multi.esa -> ERLSA-4007
- neg_foldl_arity.esa -> ERLSA-4007
- neg_case_list_tail.esa -> ERLSA-4012
- neg_case_errbind.esa -> ERLSA-4014

- neg_after_neg.esa -> ERLSA-3003
- neg_after_float.esa -> ERLSA-3003
- neg_recv_list.esa -> ERLSA-3003
- neg_recv_bin.esa -> ERLSA-3003
- neg_demonitor_bare.esa -> ERLSA-3004
- neg_monitor_port.esa -> ERLSA-3004
- neg_link_nonpid.esa -> ERLSA-3004

- neg_recv_value_client.esa -> ERLSA-3002
- neg_recv_value_server.esa -> ERLSA-3002
- neg_recv_value_server_call.esa -> ERLSA-3002

- neg_dual_unguarded_use.esa -> ERLSA-4011
- neg_dual_int_arg.esa -> ERLSA-4011
- neg_dual_fa_unguarded.esa -> ERLSA-4011
- neg_dual_cmp.esa -> ERLSA-4012
- neg_tri_dual_arg.esa -> ERLSA-4011
- neg_bl_int_arg.esa -> ERLSA-4011
- neg_rt_byteskey_print.esa -> ERLSA-4013
- neg_try_stacktrace.esa -> ERLSA-4006
- neg_record_default.esa -> ERLSA-4002

- neg_tagless_fallback.esa -> ERLSA-4011
- neg_tagless_literal.esa -> ERLSA-4011
- neg_tagless_empty_list.esa -> ERLSA-4011

- neg_deep_recursion.esa -> ERLSA-4012
- neg_nested_list_head.esa -> ERLSA-4014
- neg_cons_non_scalar.esa -> ERLSA-4012

- neg_map_value_type.esa -> ERLSA-4012
- neg_pid_print.esa -> ERLSA-4013
- neg_recv_bind.esa -> ERLSA-4011
- neg_link_client.esa -> ERLSA-3004
- neg_mb_g3_send.esa -> ERLSA-3002
- neg_l12_helper.esa -> ERLSA-3002
- neg_server_params.esa -> ERLSA-3002

- neg_map_list_tuple_arg.esa -> ERLSA-4012
- neg_map_arg_listuse.esa -> ERLSA-4012
- neg_map_ret_mixed.esa -> ERLSA-4012
- neg_nest_ord_cons_mixed.esa -> ERLSA-4012
- neg_nest_ord_atom_param.esa -> ERLSA-4012
- neg_str_guard_varvar.esa -> ERLSA-4012

Gate 14 notes (2026-12-02):
- neg_recv_bind REPURPOSED (same code 4011): the old shape (a
  receive clause binding used after the receive) is now valid G14
  C1 coverage (exam recv_bind). The case now registers receive
  clauses binding different variable sets with one used after the
  receive -> 4011 ("receive clause bindings differ: X is not bound
  in every clause"). Erlang itself refuses to compile it too
  (variable 'X' unsafe in 'receive'), so there is no native
  golden file.
- neg_link_client REPURPOSED (same code 3004): the old shape
  (link/1 inside a client function called from main) is now valid
  G14 C2 coverage (exam link_client). The case now registers a
  link helper called from another non-main function (`mid/1`
  calls `setup/1`) -> 3004 ("link helper setup must be called
  from main/0"). No native golden file (refusal case; Erlang
  itself prints boom).
- neg_record_field REPURPOSED (4002 -> 4012): the old shape (any
  `#` record syntax) is now valid G14 C3 coverage (exam
  rec_basic). The case now registers a record field holding a
  tuple value (`#person{name={a, b}}`) -> 4012 ("tuple literal
  without a target struct": a tuple has no record field
  representation). Native golden: neg_record_field.golden.txt
  ("{a,b}").
- neg_record_default REPURPOSED (same code 4002): the old shape
  (a record definition with default field values) is now valid
  G14 C3 coverage (exam rec_default). The case now registers an
  unknown field name in a record construction
  (`#person{nam = "Ann"}`) -> 4002 ("unknown field nam in record
  person"). Erlang itself rejects it at compile time too (field
  nam undefined in record person), so there is no native golden
  file. neg_record (use without any -record definition) stays
  4002 unchanged.

Batch 2 notes (2026-11-30):
- neg_record_field: see Gate 14 notes — repurposed in G14 C3
  (tuple field value -> 4012); the old 4002 shape (any `#`
  record syntax) is now positive coverage (exam rec_basic).
- neg_guard (G16 K9): the old `is_number(X)` guard shape is now
  implemented (see positive case guard_isnum_num), so this case was
  repurposed to `is_binary(X)` -> 4003 ("guard call is_binary
  not supported"). The code stays 4003; the shape changes (same
  G12 neg_string precedent). No native golden file (refusal case;
  Erlang itself prints 0).
- neg_guard_isnumber (G17): mixed numeric+atom call sites on an
  is_number/1 guard (`f(3)/f(1.5)/f(a)`) -> 4011 ("cannot coerce Atom
  to F64"). The trace joins the param to F64 (the F64-vs-Atom join
  failure is swallowed while recording the trace) and the dual
  representation cannot carry an atom; passing it needs a
  representation ruling. The numeric-only shape is positive coverage
  (exam guard_isnum_num). No native golden file (refusal case;
  Erlang itself prints 1, 1, 0).
- neg_map (G13 K2): a map literal with a float key `#{1.5 => 1}`
  -> 4012 ("maps: float map keys are not supported", muse #26801
  ruling A — no invented float-key semantics). The old 4001 shape
  (any map literal) is implemented in G13; this case now registers
  the float-key boundary. No native golden file (refusal case;
  Erlang itself prints #{1.5 => 1}).
- neg_map_get (G13 K2): a map built from a function parameter
  (`build(N) -> maps:from_list([{a, N}])`) -> 4012 ("maps:from_list
  requires a statically known map (dynamic maps are not
  supported)"). The parameter has no static value in the builder's
  scope. The old 4010 shape (from_list/get on literals) is
  implemented in G13. No native golden file (refusal case; Erlang
  itself prints 5).
- neg_string: `string:substr/3` -> 4010. G12 repurpose: the old
  `string:concat/2` shape is now implemented (see positive case
  str_len_concat); this registers another string-module shape.
  `string:len/1` was in neg_remote (4010) until G12 repurposed
  that case to `string:to_upper/1`. Native golden:
  neg_string.golden.txt ("ell").
- Negative goldens (`neg/<name>.golden.txt`) record what Erlang itself
  prints for the construct, i.e. the behaviour the refusal cannot reach.

Gate 3 notes (2026-11-30, #24598):
- neg_actor_multi: two sequential `receive` blocks in one server.
  Old translator silently kept only the first clause (wrong code);
  fixed in esa-emit/src/actor.rs to refuse 3002 ("multiple receives
  in actor server"). Native golden: got-a / got-b.
- neg_actor_after: `receive ... after 1000 -> ...` -> parser 3002
  ("receive after not supported"). Native golden: got-a.
- neg_actor_self: bare `self()` outside a send target -> parser 3002
  ("self() outside actor lowering"). Native golden: pid `<0.9.0>`,
  the number varies per run; only the `<0.N.0>` shape is stable.
- neg_actor_link: `link/1` -> 4011 ("unknown function link/1").
  Native golden: linked.
- neg_actor_norecv: spawn of a non-server fn + send -> 3005
  ("send to spawned function worker without receive"). G8 L15:
  the dedicated code replaces the opaque 4012 ("cannot render
  type Unknown") the case used to produce. Spawn without a send
  is a different shape and keeps 4012. Native golden: work.
- neg_exit: `exit/1` -> parser 4009 ("exit/1 not supported"). The
  exit call sits in a worker (exit(normal) directly in main makes
  `erl -s` hang: init waits and never reaches `init stop`).
  Native golden: spawned.
- neg_error_call: `error/1` -> parser 4009 ("error/1 not supported").
  Native golden is the `init terminating in do_boot` badarg report;
  the file path in it is the /tmp temp copy used for the golden run.
- neg_catch_throw: `try 1 + 2 catch throw:X -> ...` -> parser 4006
  ("only catch error:badarith supported"). Only the error:badarith
  catch class is supported; throw/exit classes are refused at parse
  time. Note: writing `throw(boom)` inside the try body would be
  refused 4009 first (throw/1 is refused globally by the parser);
  that shape is already registered by neg_throw. Native golden: 3.
- neg_try_stacktrace (G13 C8): `try ... catch C:R:S -> ...` (the
  stacktrace catch form) -> parser 4006 ("only catch
  error:badarith supported"). The C:R:S shape is refused at parse
  time; only `catch error:badarith -> ...` is supported.
- neg_record_default (G13 C10): see Gate 14 notes — repurposed
  in G14 C3 (unknown field name -> 4002); the old shape (a record
  definition with default field values plus a `#person{}`
  constructor) is now positive coverage (exam rec_default).

Gate 4 notes (2026-11-30, #24669):
- neg_pattern REPURPOSED (same code 4014): the old shape (case with
  a tuple pattern on a var, `case X of {a, Y} -> Y`) is now positive
  coverage (exam case_deep). The case now registers the shape that
  is still refused: a binary pattern in a case clause
  (`<<X:8, _/binary>>` -> 4014 "binary pattern in case not
  supported").
- neg_comp_pat: comprehension with a tuple-pattern generator
  (`[X || {A, X} <- [1, 2, 3]]`) -> 4005 "comprehension pattern
  must be a var". Distinct from neg_comp2 (multi-generator). The
  source is a plain list on purpose: a tuple list literal would fail
  earlier with 4012 and hide the 4005.
- neg_map_nonfun: `lists:map(42, [1, 2, 3])` -> 4007
  "lists:map/2 with non-fun". A fun bound to a variable and passed
  the same way is refused with the same code (p10 probe).
- neg_funref_multi: `fun f/1` capture of a two-clause function ->
  4007 "fun capture of multi-clause function not supported". Only a
  single-clause named function can be inlined at a capture site.
- neg_foldl_arity: `lists:foldl/3` with a 1-arity fun -> 4007
  "lists:foldl/3 needs a 2-arity fun".
- neg_case_list_tail: case list pattern `[H | T]` with T used ->
  4012 "list tail as value not supported in case". `[H | _]` is fine.
- neg_case_errbind: case `{error, R}` binding the reason variable
  -> 4014 "error reason binding in case not supported". Binding it
  would hand out the numeric err code, not the atom; use
  `{error, _}` or `{error, Atom}` instead.

Gate 5 notes (2026-11-30, #24757):
- neg_actor_after REPURPOSED (3002 -> 3003): the old shape
  (`receive ... after 1000 -> ...`, literal timeout) is now valid
  G5 coverage (exam sel_after). The case now registers a variable
  timeout (`after T`, T = 100) -> 3003 "receive after timeout must
  be an int literal or infinity". Native golden: pong / done (the
  reply arrives before the 100ms timeout).
- neg_actor_link REPURPOSED (4011 -> 3004): the old shape
  (`link(S)`, S a spawn pid) is now valid G5 coverage (exam
  trap_exit). The case now registers linking a non-spawn variable
  (`P = 42, link(P)`) -> 3004 "link/1 target must be a spawn pid
  variable". Native golden: the badarg crash report (link/1 on a
  non-pid raises badarg in Erlang too).
- neg_exit REPURPOSED (same code 4009): the old shape (exit/1 in a
  worker function) is now refused by the collect-time exit scan
  instead of the parser. The case now registers exit/1 directly in
  main/0 -> 4009 "exit/1 only in actor server body". Native
  golden: before-exit (erl -s hangs at exit(normal): init waits
  for main to return and never reaches `init stop`; the SIGTERM
  shutdown report from the `timeout 5` kill is stripped, the golden
  holds only the output printed before the exit call).
- neg_after_neg: `after -1` (unary minus on a literal) -> 3003
  "receive after timeout must be >= 0". Native golden: the
  timeout_value crash report — a negative timeout is invalid in
  Erlang too (it is not treated as 0).
- neg_after_float: `after 1.5` -> 3003 "receive after timeout must
  be an int literal or infinity". Native golden: the timeout_value
  crash report — a float timeout is invalid in Erlang too.
- neg_recv_list: receive with a list pattern (`[H | _]`) -> 3003
  "receive pattern must be an atom, int or {Tag, ...} tuple".
  Native golden: empty (the server replies pong, which is not a
  list, so the receive blocks forever; run under `timeout 5`, the
  SIGTERM shutdown report is stripped).
- neg_recv_bin: receive with a binary pattern
  (`<<X:8, _/binary>>`) -> 3003 (same message). Native golden:
  empty (same blocking reason as neg_recv_list).
- neg_demonitor_bare: `demonitor(99)` (a ref no monitor ever
  produced) -> 3004 "demonitor of a ref this module never
  monitored". Native golden: the badarg crash report (demonitor/1
  on a non-reference raises badarg).
- neg_monitor_port: `monitor(port, W)` -> 3004 "only
  monitor(process, Pid) supported". Native golden: the badarg
  crash report (a process cannot be monitored as a port). The pid
  in the report varies per run; only the badarg shape is stable.
- neg_link_nonpid: `link(42)` (an integer literal, not a pid
  variable) -> 3004 "link/1 target must be a pid variable".
  Native golden: the badarg crash report.

Gate 6 notes (2026-12-01, #25113):
- neg_recv_value_client: `V = receive {res, X} -> X end` inside a
  client function -> 3002 "receive outside actor lowering"
  (lower_expr). Receive-as-value is only supported in main/0 of a
  mailbox module. Native golden: got 42 / done (the server replies
  {res, 42}; the construct is valid Erlang, just outside the sim).
  G7 item B update (2026-12-01): B lifts the client restriction when
  the module HAS a mailbox model, but this case's server is a
  single-clause G3 server, so the module still has no mailbox model
  and the refusal stands (now "mailbox client without a mailbox
  server in the module").
- neg_recv_value_server_call (G7 item B, 2026-12-01): a client
  containing a receive-as-value, called from a server body -> 3002
  ("call to mailbox client from a function without a mailbox"). The
  client IS an mb-client (it is main-reachable through the spawn ->
  server path), but a server body holds no mailbox to pass, so the
  call itself is refused.
- neg_recv_value_server: `V = receive ... end` as a server body ->
  3002. The server body must be a single receive statement; a Match
  whose RHS is a receive is not one (lower_expr refuses the receive
  outside main/0). Native golden: pong / done.

Gate 9 notes (2026-12-01, #26273):
- neg_dual_unguarded_use: a dual-param function whose third clause
  has no type guard on X but uses X in its body -> 4011. The value
  slot cannot be determined without a guard (int slot vs float slot);
  the old code bound it silently to the last guard's slot. Clauses
  that bind the var but never use it are unaffected. No native golden
  file (refusal case; Erlang itself prints 4).

Gate 10 notes (2026-12-01, #26524):
- neg_tagless_fallback: tag-less guarded clause (`{X, Y} when X =:= 0`) + scalar call site -> 4011. The other_tag fallback (zeroed fields) would spuriously match the guard clause instead of the catch-all; the old code emitted it silently (exe gave 1, native golden 0). No native golden file (refusal case; Erlang itself prints 0).
- neg_tagless_literal: literal clause `describe(0)` (LitEq(f0, 0), no Tag condition) + scalar call site -> 4011. Same root cause, exercises the LitEq zero-satisfiability path. No native golden file (refusal case; Erlang itself prints 9).
- neg_tagless_empty_list: the [] clause shape from the G4 L7 note. A bare [] pattern mixed with tuple patterns is refused 4011 at layout (type conflict List vs TupleVal), before any fallback is emitted; pre-existing behaviour, locked in here. No native golden file (refusal case; Erlang itself prints empty / 6 / 0).

Gate 11 notes (2026-12-01, #26588):
- neg_deep_recursion: non-terminating recursion `loop() -> loop().` -> 4012 at the evaluator depth cap (200000 levels, G11 Item 4). The evaluator refuses instead of overflowing the stack; a terminating 100001-level recursion (x_sum100k) passes, so the cap is a safety bound, not a coverage limit. No native golden file (refusal case; Erlang itself loops forever).
- neg_nested_list_head: nested list pattern `[[H]|T]` -> 4014. A list pattern whose head item is itself a list pattern is outside the scalar-pattern subset (G11 Item 2 covers one-level [H|T] only). No native golden file (refusal case; Erlang itself prints 1).
- neg_cons_non_scalar: runtime cons whose head is a struct value (`[make(N)|Acc]` where make/1 returns a tuple) -> 4012. G11 Item 3 runtime cons only materialises scalar-element lists; struct-element cons stays refused. No native golden file (refusal case; Erlang itself prints [{1,1},{2,2},{3,3}]).

Gate 12 notes (2026-12-01, #26721):
- neg_map_value_type: `lists:map(fun(X) -> describe(X) end, [1,20,3])` where describe/1 returns int for X < 10 and float otherwise -> 4012. The dummy-element inference (I64) disagrees with the lowered body type (F64); the old code emitted it and the base type-checker rejected the .sla (TypeMismatch). No native golden file (refusal case; Erlang itself prints [1,20.0,3]).
- neg_pid_print: printing a spawned pid variable `S` -> 4013. The old code refused 4011 "unbound variable" (spawn bindings never enter env); the code is now the accurate 4013. A pid's number is VM-assigned, so no golden can be byte-matched. No native golden file (refusal case; Erlang itself prints <0.N.0>).
- neg_recv_bind: using a receive clause binding `X` after the receive -> 4011. Bindings do not leak out of the receive loop; take values out with `V = receive ... end` (G7-B). No native golden file (refusal case; Erlang itself prints 42).
- neg_link_client: `link/1` inside a client function, pid passed in from main -> 3004. link/monitor/process_flag stay main/0 straight-line only. No native golden file (refusal case; Erlang itself prints boom).
- neg_mb_g3_send: main (mailbox context) sends `{ping, self()}` to a G3 single-clause server and awaits the reply in main's receive -> 3002 (muse #26741 ruling A). The reply never enters mb_main, so the old code emitted it and the exe panicked 3001 at runtime. Fire-and-forget sends (no self(), or no later receive) are not blocked. No native golden file (refusal case; Erlang itself prints got).
- neg_l12_helper: main sends to a G3 server through a helper `cli(S)` (`S ! {ping, self()}`, reply awaited in the helper's receive-as-value) -> 3002 (muse #26801 ruling A). The L12 guard only scans main/0, so this shape is locked by the G13 collect-time check `check_l12_interop`; the old code refused it only via the generic "send to unknown pid". No native golden file (refusal case; Erlang itself prints 1).
- neg_server_params: a mailbox server takes the G3 server pid as a parameter and forwards to it (`G ! {dbl, N, self()}`, reply relayed to main) -> 3002 (muse #26801 ruling A; L12 互通未立项). The parameterised-server refusal now carries the interop reason when the parameter pid is used to forward. No native golden file (refusal case; Erlang itself prints 10).

Gate 18 notes (2026-12-02):
- neg_map_list_tuple_arg (G18 K1): a genuine list of 2-tuples passed as a map
  parameter (`f([{a, 1}])`, `f(L) -> hd(L)`) -> 4012 ("map parameter got
  non-map value"). The param's traced type converts to a MapOut only for map
  values; a list of tuples stays a list and the call site refuses it instead
  of mistaking it for a map. No native golden file (refusal case; Erlang
  itself prints {a,1}).
- neg_map_arg_listuse (G18 K1): a map parameter used as a list (`f(M) ->
  hd(M)`, `f(#{a => 1})`) -> 4012 ("cannot render type Unknown"). The param
  is a MapOut struct; list operations on it have no rendering. No native
  golden file (refusal case; Erlang itself crashes, badarg on a map).
- neg_map_ret_mixed (G18 K1): one clause returns a map, another returns an
  int (`mk(1) -> #{a => 1}; mk(2) -> 42`) -> 4012 ("mixed map and non-map
  results"). The trace only records the exercised clause, so the mix is
  detected from the result shapes, not the trace. No native golden file
  (refusal case; Erlang itself prints #{a => 1}).
- neg_map_rt_keys (G18 K1): maps:keys on a runtime (parameter) map ->
  4012 ("maps:keys requires a statically known map (dynamic maps are not
  supported)"). Runtime maps:keys/values/to_list/size/is_key/remove are not
  implemented in G18 (only get/put have runtime paths). No native golden
  file (refusal case; Erlang itself prints [a,b]).
- neg_map_rt_remove (G18 K1): maps:remove on a runtime (parameter) map ->
  4012 ("maps:remove requires a statically known map (dynamic maps are not
  supported)"). Same reason as neg_map_rt_keys. No native golden file
  (refusal case; Erlang itself prints 2).
- neg_map_rt_byteskey (G18 K1): a string-keyed map as a parameter
  (`get_s(M) -> maps:get("a", M)`) -> 4012 ("cannot render type
  TupleVal([List(I64, 1), I64])"). The evaluator stores string keys as char
  lists, so the traced key type is a list with no pair struct and the
  parameter never converts to a MapOut. No native golden file (refusal case;
  Erlang itself prints 1).
Gate 19 notes (2026-12-02):
- neg_map_rt_keys, neg_map_rt_remove, neg_map_rt_byteskey, neg_guard
  CONVERTED to positives (map_rt_keys, map_rt_remove, map_rt_byteskey,
  guard_isbinary): the runtime maps ops, string-keyed map parameters, and
  guard is_binary are implemented in G19, so the refusal files are deleted
  and the entry lines above are removed. No native golden file for the
  deleted shapes (they are positives now; see their exam goldens).
- neg_str_eq (G19 Item 6): `==` on char lists (strings) (`"a" == "a"`,
  `"a" == "b"`) -> 4012 ("equality comparison on lists not supported").
  Element-wise list comparison is not implemented; the emitter used to
  crash here ("Val.code is not a plain string"). No native golden file
  (refusal case; Erlang itself prints true, false).
- bytes_list_print (G19 Item 6): the crash probe `[<<"a">>, <<"b">>]`
  (emitter panic "Val.code is not a plain string") is implemented, not
  refused — it becomes positive bytes_list_print, so no new negative was
  added for it. Same for the string/nested list literals (list_str,
  list_nested).
Gate 22 notes (2026-12-03):
- neg_nth_static_rt_use RETIRED (G18 K4): static index 2 into a
  runtime-length 1-element list, value used (`f(T) -> lists:nth(2, T)`,
  `f([7])`). The pinned 4012 ("cannot render type Unknown") was a
  tracer limitation, not a designed restriction: the G22 lists:nth type
  arm in retderive.rs derives the element type, so the value-used shape
  now reaches the runtime bounds check like its discarded sibling
  (q_nth_static_rt, exe rc=116 PANIC code=500). The refusal file is
  deleted and the entry lines above are removed; the shape stays covered
  by census probe q_nth_static_rt_use (g18-probe). No native golden
  file (Erlang itself crashes, function_clause).

Gate 24 notes (2026-12-03):
- neg_dual_int_arg: int literal passed to a Dual (float/atom) param
  -> 4011 ("dual param needs float/atom value"). A kind-B triple has
  no int form. No native golden file (refusal case; Erlang itself
  prints true).
- neg_dual_fa_unguarded: a kind-B function whose third clause has no
  type guard on X but uses X -> 4011 (unbound variable). Same rule as
  neg_dual_unguarded_use (kind A). No native golden file (refusal
  case; Erlang itself prints true).
- neg_dual_cmp: Dual vs Dual comparison (two pure-trace Dual params)
  -> 4012 ("comparison on dual value not supported"). Comparing two
  Dual values needs a runtime tag dispatch, not a constant fold. No
  native golden file (refusal case; Erlang itself prints false,
  false).
- neg_dual_return: a function returning a Dual value -> 4011 ("cannot
  coerce Atom to F64"). The return type join stays first-wins, so the
  atom clause's return cannot coerce. No native golden file (refusal
  case; Erlang itself prints true).

Gate 25 notes (2026-12-03):
- neg_guard_isnumber RETIRED (G17): is_number/1 in guard position
  is now implemented (see positive case guard_isnumber). The Tri
  triple carries the runtime tag, so the mixed numeric+atom shape
  no longer refuses. The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive
  now; Erlang itself prints 1, 1, 0).
- neg_dual_return RETIRED (G24): a function returning a Dual value
  is now implemented (see positive case dual_ret). The ret-join
  gains the (F64,Atom)->Dual arm and the return travels as the
  out-struct triple. The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive
  now; Erlang itself prints true, true).
- neg_tri_dual_arg: passing an unguarded pure-trace Dual value to
  a Tri param -> 4011 ("cannot pass unguarded dual value"). The
  Tri triple needs a discriminated form (int/float/atom slot), and
  an unguarded Dual carries no tag. No native golden file
  (refusal case; Erlang itself prints 2, 3).
- neg_bl_int_arg: an int argument to a binary/list param -> 4011
  ("binary/list param needs binary or list value"). A BL param
  travels as (flag, Bytes, list array, list len); an int is
  neither form, so the call site refuses instead of coercing it
  (coercing would repeat the G19 silent miscompilation). The
  param is genuinely BL here (binary + list call sites), so the
  refusal comes from the BL slot push, not the general coerce
  path. No native golden file (refusal case; Erlang itself
  prints 1, 0, 0).
- neg_rt_byteskey_print: printing a runtime List(Bytes) (the
  maps:keys result on a parameter map) -> 4013 ("dynamic print of
  List(Bytes, 2) not supported"). The keys op itself works now
  (see keys_len); the printer has no runtime form for a List(Bytes)
  because SLA has no bytes-to-string constructor
  (sla_std/bytes.sla:43, G21). The map must arrive as a parameter:
  a literal map in main takes the static path and prints from its
  static value. The io:format sits in statement position: in return
  position the call refuses 4012 in lower_call instead of reaching
  the print lowering. No native golden file (refusal case; Erlang
  itself prints ["a","b"]).
- neg_dual_ret_unguarded: arithmetic on an unguarded Dual return
  value -> 4011 ("cannot coerce Struct(\"FOut\") to I64"). The
  triple has no single numeric slot until a guard discriminates
  it. The first line forces the atom call site so the trace types
  f's return Dual; without it the atom clause itself would refuse.
  No native golden file (refusal case; Erlang itself prints true,
  2.5).
- neg_dual_ret_order: ordering comparison on a Dual return value
  -> 4012 ("ordering comparison on dual return value not
  supported"). ==/= work on the triple (see dual_ret); <, >, =<, >=
  need a runtime branch across the two forms and are not emitted
  yet. The first line forces the atom call site so the trace types
  f's return Dual. No native golden file (refusal case; Erlang
  itself prints true, true).

Gate 27 notes (2026-12-04):
- neg_dual_ret_order RETIRED (G27): ordering comparison on a Dual
  return value is now implemented (see positive case
  dual_ret_order). <, >, =<, >= lower by Erlang term order
  (number < atom) over the out-struct triple. The refusal file is
  deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints true, true,
  true, true, true, true, true, false, true).
- neg_dual_ret_unguarded RETIRED (G27): arithmetic on an
  unguarded Dual return value is now implemented (see positive
  case dual_ret_arith). +, -, *, / guard the float form at
  statement level and use the .f slot (an atom form panics, by
  the runtime-type-failure convention). The refusal file is
  deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints true, true,
  true, true, true).

Gate 28 notes (2026-12-04):
- neg_str_eq RETIRED (G28): element-wise list equality (==, /=) is
  now implemented (see positive cases list_eq, list_eq_rt). Two
  lists lower to a length check plus a while loop comparing elements
  pairwise (numbers coerce, atoms compare by code, Bytes go through
  bytes_eq). The refusal file is deleted and the entry line above
  is removed. No native golden file (it is a positive now; Erlang
  itself prints true, false, true, true, false, false for list_eq
  and true, true, false, true for list_eq_rt).

Gate 29 notes (2026-12-04):
- neg_list_ord_atom: ordering comparison on lists of atoms
  (`[foo] < [bar]`) -> 4012. Atom codes are first-appearance order,
  not alphabetical (G27); runtime list elements carry only codes, so
  atom ordering cannot be emitted correctly. No native golden file
  (refusal case; Erlang itself prints true).
- neg_list_ord_nested RETIRED (G33): ordering comparison on lists
  of lists (`[[1]] < [[2]]`) is now implemented (see positive
  cases list_nest_ord, list_nest_ord_bytes, list_nest_ord_rt).
  The refusal file is deleted and the entry line above is
  removed. No native golden file (it is a positive now; Erlang
  itself prints true).
- neg_list_exact RETIRED (G30): exact equality (`=:=`, `=/=`) on lists
  is now implemented (see positive cases str_exact, str_exact_rt).
  Two lists lower to a length check plus a while loop comparing
  elements exactly (numbers never coerce; I64-vs-F64 folds false;
  F64-involved pairs stay refused, see neg_str_exact_mixed). The
  refusal file is deleted and the entry line above is removed. No
  native golden file (it is a positive now; Erlang itself prints
  true, true, false, false, true, true for str_exact and true, true,
  true for str_exact_rt).

Gate 30 notes (2026-12-04):
- neg_str_guard_ord: ordering comparison on strings in a guard
  (`S < "m"`) -> 4012. Guards are single expressions; the list
  while-loop form cannot live there (was a translator panic pre-G30:
  `Val.code is not a plain string`). No native golden file
  (refusal case; Erlang itself prints small).
- neg_str_guard_eq: exact equality on strings in a guard
  (`S =:= "ab"`) -> 4012. Same boundary as ordering. No native
  golden file (refusal case; Erlang itself prints yes).
- neg_str_exact_mixed: exact equality on lists with mixed int/float
  elements (`[1, 2.5] =:= [1.0, 2.5]`) -> 4012. The literal joins
  to F64 at emission, so exactness is already lost. No native golden
  file (refusal case; Erlang itself prints false).

Gate 31 notes (2026-12-04):
- neg_list_eq_bytes_nested RETIRED (G32): equality comparison on lists
  of Bytes lists is now implemented (see positive cases
  list_nest_eq_bytes, list_nest_exact). The refusal file is deleted
  and the entry line above is removed. No native golden file (it is a
  positive now; Erlang itself prints true).

Gate 32 notes (2026-12-04):
- neg_nest_ord RETIRED (G33): ordering comparison on nested lists
  is now implemented (see positive cases list_nest_ord,
  list_nest_ord_bytes, list_nest_ord_rt). The refusal file is
  deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints true).
- neg_nest_bytes_ord RETIRED (G33): ordering comparison on nested
  Bytes lists is now implemented (see positive case
  list_nest_ord_bytes). The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive
  now; Erlang itself prints true).
- neg_nest_param RETIRED (G34): equality comparison on nested lists
  passed directly as parameters (`f(X, Y) -> [[X]] == [[Y]]` called
  with lists) is now implemented (see positive case
  list_nest_eq_param). The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive
  now; Erlang itself prints false, true).
- neg_nest_ord_mk RETIRED (G35): ordering comparison on nested lists
  built by a helper (`mk(A) -> [[A]]`, compared directly as `L1 < L2`)
  is now implemented (see positive case list_nest_ord_mk). The refusal
  file is deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints false, true).
- neg_nest_ord_bytes_mk RETIRED (G35): ordering comparison on nested
  Bytes lists built by a helper is now implemented (see positive case
  list_nest_ord_bytes_mk). The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive now;
  Erlang itself prints true, false).

Gate 33 notes (2026-12-05):
- neg_nest_ord_mk: ordering comparison on nested lists built by a
  helper (`mk(A) -> [[A]]`, compared directly as `L1 < L2`) ->
  4012. Inner runtime lengths are unavailable at the comparison
  site (muse #32393). Only static-length forms (literals and [A]
  forms) land in G33. No native golden file (refusal case;
  Erlang itself prints true).
- neg_nest_ord_bytes_mk: ordering comparison on nested Bytes lists
  built by a helper (`mk(A) -> [[A]]` with binary arguments) ->
  4012. Same boundary as neg_nest_ord_mk. No native golden file
  (refusal case; Erlang itself prints true).

Gate 34 notes (2026-12-05):
- neg_nest_param RETIRED (G34): see above.
- neg_nest_eq_cons: equality comparison on a nested list built by
  runtime cons (`f(T) -> [[1] | T] == [[1] | T]`) -> 4012. The cons
  tail path carries no threaded shape. No native golden file
  (refusal case; Erlang itself prints true).
- neg_nest_eq_atom_direct: mixed atom/number elements in a nested
  list, direct form (`mk(A, B) -> [[A, B]]` called with an atom and
  a number) -> 4012 (cannot render type Unknown). Pure atom direct
  forms now pass via the runtime arm. No native golden file
  (refusal case; Erlang itself prints true).

Gate 35 notes (2026-12-05):
- neg_nest_ord_mk RETIRED (G35): see above.
- neg_nest_ord_bytes_mk RETIRED (G35): see above.
- neg_nest_ord_cons: ordering comparison on a nested list built by
  runtime cons (`f(T) -> [[1] | T] < [[1] | T]`) -> 4012. The cons
  tail path carries no threaded shape. No native golden file
  (refusal case; Erlang itself prints false).
- neg_nest_ord_atom_direct: atom elements in a nested list, direct
  form ordering (`mk(A) -> [[A]]` called with atoms) -> 4012
  (list_elem_ord has no atom arm). No native golden file
  (refusal case; Erlang itself prints true).

Gate 36 notes (2026-12-05):
- neg_nest_ord_cons RETIRED (G36): ordering comparison on nested lists
  built by a runtime cons is now implemented (see positive case
  list_nest_ord_cons). The refusal file is deleted and the entry line
  above is removed. No native golden file (it is a positive now;
  Erlang itself prints false, true, false, true).
- neg_nest_ord_cons_mixed: mixed head kinds in a runtime cons
  ([[1], 2 | T], a list head with a scalar head) -> 4012 (runtime
  cons with mixed element types). No native golden file
  (refusal case; Erlang itself prints false).
- neg_nest_eq_cons RETIRED (G36): equality comparison on nested lists
  built by a runtime cons is now implemented (see positive case
  list_nest_eq_cons). The refusal file is deleted and the entry line
  above is removed. No native golden file (it is a positive now;
  Erlang itself prints true, false, true, false, false, true).

Gate 37 notes (2026-12-05):
- neg_list_ord_atom RETIRED (G37): ordering comparison on lists of
  atoms, literal forms, is now implemented via the statik rank
  expansion (see positive case list_ord_atom). The refusal file is
  deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints false, true).
- neg_str_exact_mixed RETIRED (G37): exact equality on lists with
  mixed int/float elements is now implemented via the statik
  per-index arm (see positive cases list_exact_mixed,
  list_exact_mixed_eq). The refusal file is deleted and the entry
  line above is removed. No native golden file (it is a positive
  now; Erlang itself prints false for list_exact_mixed and true
  for list_exact_mixed_eq).
- neg_nest_ord_atom_param: ordering comparison on a nested list
  with a runtime atom element (`f(A) -> [[A]] < [[b]]`) -> 4012.
  A param has no statik, so the rank expansion cannot cover it;
  the refusal pins the literal/var boundary (muse #34344 (a)). No
  native golden file (refusal case; Erlang itself prints true).
- neg_nest_ord_atom_direct: G37 keeps this refusal (mk form).
  The atom arm now exists, but mk(a)/mk(b) still refuse via the
  statik gate (call results carry no statik); the underlying
  reason is base issue (1) — call-boundary atom collapse
  (call.rs input_atom_code maps every pattern-less atom to
  other_atom_code; mk(a)/mk(b) both emit as mk(1)) — not fixed
  this gate, per muse #34344. See RESULT-gate37.md.
- neg_nest_eq_atom_direct: G37 keeps this refusal (mk form).
  Heterogeneous-list element join stays Unknown
  (retderive.rs:99), base issue (2), not fixed this gate, per
  muse #34344. See RESULT-gate37.md.

Gate 38 notes (2026-12-05):
- neg_nest_ord_atom_direct RETIRED (G38): ordering comparison on
  nested lists of atoms, mk form, is now implemented via the
  call-boundary atom passthrough (A1: the callee passes the
  caller's codes, see positive case list_nest_ord_atom_mk).
  The refusal file is deleted and the entry line above is
  removed. No native golden file (it is a positive now;
  Erlang itself prints true, false).
- neg_nest_eq_atom_direct RETIRED (G38): equality comparison on
  nested lists with heterogeneous (atom+number) inner lists,
  mk form, is now implemented via the fixed-length hetero list
  type (B1: Ty::HeteroList, per-position comparison, see
  positive case list_nest_eq_atom_hetero). The refusal file is
  deleted and the entry line above is removed. No native golden
  file (it is a positive now; Erlang itself prints true, false).

Gate 41 notes (2026-12-06):
- neg_str_guard_ord RETIRED (G41): ordering comparison on strings
  in a guard is now implemented via the static-literal unrolling
  (guard_str.rs: length plus per-char checks, prefix rule expanded;
  see positive case list_guard_str_ord). The refusal file is deleted
  and the entry line above is removed. No native golden file (it is
  a positive now; Erlang itself prints small, big, yes, no, yes,
  yes, no, no).
- neg_str_guard_eq RETIRED (G41): exact equality on strings in a
  guard is now implemented via the same unrolling (see positive case
  list_guard_str_eq). The refusal file is deleted and the entry line
  above is removed. No native golden file (it is a positive now;
  Erlang itself prints yes, no, no, no, yes).
- neg_str_guard_varvar: var-vs-var guard string comparison still
  refuses 4012. Neither side has known chars, so there is nothing
  to unroll; the G41 unrolling admits only a static-literal side.
  No native golden file (refusal case; Erlang itself prints yes).

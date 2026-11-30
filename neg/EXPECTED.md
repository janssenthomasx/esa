# Gate 1 negative set (ERLSA-xxxx expected refusal codes)

Each case must be refused at translation time with exactly the
code listed below; a silent translation or a wrong code fails.

- neg_map.esa -> ERLSA-4001
- neg_record.esa -> ERLSA-4002
- neg_guard.esa -> ERLSA-4003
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

- neg_record_field.esa -> ERLSA-4002
- neg_map_get.esa -> ERLSA-4010
- neg_string.esa -> ERLSA-4010

- neg_actor_multi.esa -> ERLSA-3002
- neg_actor_after.esa -> ERLSA-3002
- neg_actor_self.esa -> ERLSA-3002
- neg_actor_link.esa -> ERLSA-4011
- neg_actor_norecv.esa -> ERLSA-4012
- neg_exit.esa -> ERLSA-4009
- neg_error_call.esa -> ERLSA-4009
- neg_catch_throw.esa -> ERLSA-4006

Batch 2 notes (2026-11-30):
- neg_record_field: record field access `P#person.name` (constructor
  `-record(person, {name})` in the same module). The parser refuses any
  `#` record syntax with 4002, so the first `#` (in the constructor)
  triggers it; the field-access shape is registered under the same
  code. Pure-construction shape already in neg_record. Native golden:
  neg_record_field.golden.txt ("Ann").
- neg_map_get: maps-module calls `maps:from_list/1` + `maps:get/2`.
  First trigger is maps:from_list, refused 4010. The `#{...}` literal
  shape is already in neg_map (4001). Native golden:
  neg_map_get.golden.txt (1).
- neg_string: `string:concat/2` -> 4010. `string:len/1` is already in
  neg_remote (4010); this registers another string-module shape.
  Native golden: neg_string.golden.txt ("foobar").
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
- neg_actor_norecv: spawn of a non-server fn + send -> 4012
  ("cannot render type Unknown"). The 4012 code is an opaque
  type-render failure, not a dedicated actor code; registered here
  to guard against regressing to silent wrong code. Native golden: work.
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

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

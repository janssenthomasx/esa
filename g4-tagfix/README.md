# G4 item 1: fail-before / pass-after corpus for the nested-tuple tag bug

- Bug (G3 known-unrepaired item): `esa-emit/src/layout.rs`
  `pattern_conds` treated ANY tuple's first atom (at any nesting
  depth) as the input struct's discriminant tag. `tag({ok, {a, V}})`
  generated `if inp.tag == 1 && inp.tag == 2` (same field, two
  mutually exclusive values) — the clause could never match — and
  the `error` branch landed on tag 3. `sa sla test` FAILED with
  panic code=500.
- Fix: only the TOP-LEVEL (empty path) tuple's first atom emits
  `Cond::Tag`; nested first atoms fall through to recursion and
  become a field (e.g. `f1_f0`) + `Cond::AtomEq`. A second bug in
  the same area was fixed alongside: the shared `clause_conds`
  slot (`Translator.clause_conds`) was replaced by per-function
  `FnInfo.clause_conds` (see `exam/tag_two` for its regression
  case).
- `fail_before/`: `t_tag8.esa` + the `.sla` the PRE-FIX binary
  generated + `sa-test.txt` (FAILED, panic code=500). The pre-fix
  output was regenerated from the true pre-fix tree (git stash of
  all tracked G4 modifications, rebuild, translate) after the
  original local copy was lost in the 2026-11-30 evening VM restart.
- `pass_after/`: same source + the FIXED binary's `.sla` +
  `sa-test.txt` (ok, 1 passed) + `golden.txt` (exe stdout `5` / `0`,
  byte-identical to the native Erlang golden).
- `run.sh`: re-runs the pass-after check on 25027 (translate ->
  diff against the stored `.sla` -> `sa sla test` -> build-exe ->
  cmp stdout against `golden.txt`).

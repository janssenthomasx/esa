//! G18 (K1): runtime maps operations — maps:get/put/update on a
//! MapOut value with no static value (a function parameter, or a
//! value returned by a map-returning call). The static path in
//! maps.rs handles statically known maps; this file handles the
//! rest. Split out of maps.rs (700-line file cap).
use crate::expr::VEnv;
use crate::{Translator, Writer};
use esa_ast::{Code, Node, Refusal, Ty, Val};

impl Translator {
    /// Fallback for lower_maps_call when map_static fails: if the
    /// call is get/put/update, try the runtime path; otherwise
    /// return the original static refusal unchanged.
    pub(crate) fn maps_rt(
        &mut self,
        name: &str,
        args: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        err: Refusal,
    ) -> Result<Val, Refusal> {
        match (name, args.len()) {
            ("get", 2) | ("get", 3) | ("put", 3) | ("update", 3) => {
                self.lower_maps_runtime(name, args, env, w, atoms)
            }
            _ => Err(err),
        }
    }

    fn lower_maps_runtime(
        &mut self,
        name: &str,
        args: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        // The map argument: get -> args[1], put/update -> args[2].
        let m_node = match (name, args.len()) {
            ("get", 2) | ("get", 3) => &args[1],
            ("put", 3) | ("update", 3) => &args[2],
            _ => unreachable!(),
        };
        let m = self.lower_expr(m_node, env, w, atoms, None)?;
        if !self.is_map_out_ty(&m.ty) {
            return Err(Refusal::new(
                "4012",
                format!("maps:{} on non-map", name),
            ));
        }
        match (name, args.len()) {
            ("get", 2) => {
                self.lower_maps_runtime_get(&args[0], &m, None, env, w, atoms)
            }
            ("get", 3) => {
                self.lower_maps_runtime_get(&args[0], &m, Some(&args[2]), env, w, atoms)
            }
            ("put", 3) | ("update", 3) => {
                self.lower_maps_runtime_put(name, &args[0], &args[1], &m, env, w, atoms)
            }
            _ => unreachable!(),
        }
    }

    /// The runtime key code for a get/put on a runtime map: an atom
    /// or integer key lowers to an i64 expression (the pair's k
    /// field is I64). Any other key type is refused 4012 — a Bytes
    /// key would need Bytes equality, and a float key has no
    /// defined term order at runtime.
    fn lower_maps_runtime_key(
        &mut self,
        k_node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<String, Refusal> {
        let kv = self.lower_expr(k_node, env, w, atoms, None)?;
        if kv.ty == Ty::Atom || kv.ty == Ty::I64 {
            return Ok(kv.code.as_str().to_string());
        }
        Err(Refusal::new(
            "4012",
            "maps:get/put on a runtime map needs an atom/integer key".to_string(),
        ))
    }

    /// Runtime maps:get on a non-static map: linear search over the
    /// MapOut vals by key code. A scalar result is read straight
    /// out of the pair; a nested-map result is deep-copied into a
    /// fresh MapOut (G11 rule: never alias an array — the pair
    /// lives inside the source map, which drops at frame exit). A
    /// missing key panics with an esa diagnostic (get/2; native
    /// raises badkey — crash against crash), or yields the default
    /// (get/3).
    pub(crate) fn lower_maps_runtime_get(
        &mut self,
        k_node: &Node,
        m: &Val,
        default_node: Option<&Node>,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let (_, _kty, vty) = self.map_pair_of(m)?;
        let key_code = self.lower_maps_runtime_key(k_node, env, w, atoms)?;
        let m_tmp = self.materialize(m.code.as_str(), w);
        let nested = self.is_map_out_ty(&vty);
        // res: the result temp (default, or zero when there is none).
        let res = self.tmp();
        if let Some(dn) = default_node {
            let dv = self.lower_expr(dn, env, w, atoms, None)?;
            let dv = self.coerce(&dv, &vty).map_err(|_| {
                Refusal::new(
                    "4012",
                    "maps:get/3 default type does not match the map value type".to_string(),
                )
            })?;
            w.w(&format!("let {} = {};", res, dv.code.as_str()));
        } else {
            let zero = self.zero_map_value(&vty)?;
            w.w(&format!("let {} = {};", res, zero));
        }
        // ridx: the matched pair index, -1 when absent.
        let ridx = self.tmp();
        w.w(&format!("let {} = -1;", ridx));
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}.n", idx, m_tmp));
        w.open(&format!(
            "if {}.vals[{}].k == {}",
            m_tmp, idx, key_code
        ));
        w.w(&format!("{} = {};", ridx, idx));
        w.close();
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        if default_node.is_none() {
            let p = self.panic();
            w.w(&format!("if {} == -1 {{ panic({}); }};", ridx, p));
        }
        if nested {
            // Deep-copy the matched nested map into a fresh MapOut
            // (the source pair's array belongs to the source map).
            let nested_name = match &vty {
                Ty::Struct(s) => s.clone(),
                _ => unreachable!(),
            };
            let nfields = self.struct_fields(&nested_name)?;
            let (npair, ncap) = match &nfields[0].1 {
                Ty::List(e, n) => match &**e {
                    Ty::Struct(p) => (p.clone(), *n),
                    _ => {
                        return Err(Refusal::new(
                            "4012",
                            "runtime maps:get on bad nested MapOut".to_string(),
                        ))
                    }
                },
                _ => {
                    return Err(Refusal::new(
                        "4012",
                        "runtime maps:get on bad nested MapOut".to_string(),
                    ))
                }
            };
            let narr = self.tmp();
            let nzero = self.zero_map_pair(&npair)?;
            let nzeros: Vec<String> = (0..ncap).map(|_| nzero.clone()).collect();
            w.w(&format!("let {} = [{}];", narr, nzeros.join(", ")));
            let nidx = self.tmp();
            w.w(&format!("let {} = 0;", nidx));
            w.open(&format!(
                "while {} < {}.vals[{}].v.n",
                nidx, m_tmp, ridx
            ));
            w.w(&format!(
                "{}[{}] = {}.vals[{}].v.vals[{}];",
                narr, nidx, m_tmp, ridx, nidx
            ));
            w.w(&format!("{} = {} + 1;", nidx, nidx));
            w.close_nosemi();
            w.w(&format!(
                "{} = {} {{ vals: {}, n: {}.vals[{}].v.n }};",
                res, nested_name, narr, m_tmp, ridx
            ));
        } else {
            w.w(&format!("{} = {}.vals[{}].v;", res, m_tmp, ridx));
        }
        // The static value is unknown at runtime; downstream
        // static-only operations (print, keys/values) on this Val
        // refuse loudly, as with any dynamic value.
        Ok(Val::new(Code::Str(res), vty, None))
    }

    /// Runtime maps:put/update on a non-static map: rebuild the
    /// MapOut with cap+1 (the new pair may or may not be present
    /// already — n is the runtime count). A matching key is
    /// replaced in place, otherwise the new pair is appended at
    /// position n. The pair order is the source order plus an
    /// unsorted tail — no runtime consumer depends on the sorted
    /// order (static consumers use the tracer's static pairs), and
    /// every later runtime operation searches by key equality.
    /// Nested-map values are refused 4012: copying a pair would
    /// alias its nested array (G11 rule) and a deep copy is not
    /// implemented in this gate.
    pub(crate) fn lower_maps_runtime_put(
        &mut self,
        name: &str,
        k_node: &Node,
        v_node: &Node,
        m: &Val,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let (pair_name, kty, vty) = self.map_pair_of(m)?;
        if self.is_map_out_ty(&vty) {
            return Err(Refusal::new(
                "4012",
                "runtime maps:put with nested map values is not supported".to_string(),
            ));
        }
        let key_code = self.lower_maps_runtime_key(k_node, env, w, atoms)?;
        let vv = self.lower_expr(v_node, env, w, atoms, None)?;
        let vv = self.coerce(&vv, &vty).map_err(|_| {
            Refusal::new(
                "4012",
                format!(
                    "maps:{} value type does not match the map's value type",
                    name
                ),
            )
        })?;
        // The key must coerce to the pair's key type (atom keys are
        // stored as I64 codes; integer keys already are).
        let key_ty_ok = kty == Ty::I64;
        if !key_ty_ok {
            return Err(Refusal::new(
                "4012",
                format!(
                    "maps:{} key type does not match the map's key type",
                    name
                ),
            ));
        }
        let m_tmp = self.materialize(m.code.as_str(), w);
        let mfields = self.struct_fields(match &m.ty {
            Ty::Struct(s) => s,
            _ => unreachable!(),
        })?;
        let src_cap = match &mfields[0].1 {
            Ty::List(_, n) => *n,
            _ => unreachable!(),
        };
        let out_name = self.map_out_struct(&pair_name, src_cap + 1)?;
        let tmp = self.tmp();
        let zero = self.zero_map_pair(&pair_name)?;
        let zeros: Vec<String> = (0..src_cap + 1).map(|_| zero.clone()).collect();
        w.w(&format!("let {} = [{}];", tmp, zeros.join(", ")));
        let i = self.tmp();
        let j = self.tmp();
        let found = self.tmp();
        w.w(&format!("let {} = 0;", i));
        w.w(&format!("let {} = 0;", j));
        w.w(&format!("let {} = 0;", found));
        w.open(&format!("while {} < {}.n", i, m_tmp));
        w.open(&format!(
            "if {}.vals[{}].k == {}",
            m_tmp, i, key_code
        ));
        w.w(&format!(
            "{}[{}] = {} {{ k: {}, v: {} }};",
            tmp, j, pair_name, key_code, vv.code.as_str()
        ));
        w.w(&format!("{} = 1;", found));
        w.else_();
        w.w(&format!("{}[{}] = {}.vals[{}];", tmp, j, m_tmp, i));
        w.close();
        w.w(&format!("{} = {} + 1;", i, i));
        w.w(&format!("{} = {} + 1;", j, j));
        w.close_nosemi();
        w.open(&format!("if {} == 0", found));
        w.w(&format!(
            "{}[{}] = {} {{ k: {}, v: {} }};",
            tmp, j, pair_name, key_code, vv.code.as_str()
        ));
        w.w(&format!("{} = {} + 1;", j, j));
        w.close();
        Ok(Val::new(
            Code::Str(format!("{} {{ vals: {}, n: {} }}", out_name, tmp, j)),
            Ty::Struct(out_name),
            None,
        ))
    }
}

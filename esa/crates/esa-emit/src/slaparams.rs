//! SLA parameter-list derivation (G25: split out of
//! fnlower.rs — 700-line file cap).
use crate::Translator;
use esa_ast::{ FnInfo, FnKey, Refusal, Ty };
use esa_ast::ty::sla_type;

impl Translator {
    pub(crate) fn sla_params(&self, key: &FnKey, info: &FnInfo) -> Result<Vec<(String, String)>, Refusal> {
        let names = self.sla_param_names(key, info);
        let mut params = Vec::new();
        for (j, nm) in names.iter().enumerate() {
            // G9 (L8) + G24: a dual parameter travels as a triple
            // (flag, int slot, float slot). Kind B (float/atom)
            // names its flag isfa_<nm> ("is float"); kind A keeps
            // is_<nm> ("is int"); a pure-trace Dual param (no guard
            // marks) is a kind-B triple too. The flag name carries
            // the kind. G25: kind T (tri) names its flag
            // istr_<nm> ("is int") and reuses the triple; kind BL
            // travels as four slots (flag isbin_<nm> "is binary",
            // Bytes slot <nm>_b, list array <nm>, list len
            // <nm>_len). Tri wins over BL when a param carries
            // both marks (see scalar_clause_env): the BL block
            // below is skipped for Tri params.
            if info.is_bl(j) && !info.is_tri(j) {
                let lt = info
                    .bl_list_ty(j)
                    .unwrap_or(Ty::List(Box::new(Ty::I64), 1));
                params.push((format!("isbin_{}", nm), "bool".to_string()));
                params.push((format!("{}_b", nm), sla_type(&Ty::Bytes)?));
                params.push((nm.clone(), sla_type(&lt)?));
                params.push((Self::list_len_name(nm), "i64".to_string()));
                continue;
            }
            let flag = if info.is_tri(j) {
                Some(format!("istr_{}", nm))
            } else {
                match info.dual_kind(j) {
                    Some("B") => Some(format!("isfa_{}", nm)),
                    Some(_) => Some(format!("is_{}", nm)),
                    None if info.param_types.get(j) == Some(&Ty::Dual) => {
                        Some(format!("isfa_{}", nm))
                    }
                    None => None,
                }
            };
            if let Some(flag) = flag {
                params.push((flag, "bool".to_string()));
                params.push((Self::dual_int_name(nm), "i64".to_string()));
                params.push((Self::dual_float_name(nm), "f64".to_string()));
            } else {
                let t = info
                    .param_types
                    .get(j)
                    .cloned()
                    .unwrap_or(Ty::I64);
                match &t {
                    // D2 (G8): a list parameter travels as (arr, len)
                    // — the call site already pushes the pair (see
                    // lower_local_call); the signature declares both.
                    Ty::List(_, _) => {
                        params.push((nm.clone(), sla_type(&t)?));
                        params.push((Self::list_len_name(nm), "i64".to_string()));
                        // G34: a nested-list parameter additionally
                        // travels with its inner lengths, one
                        // `<nm>_lens` array per inner level.
                        for (lname, lty) in crate::nest_pair::lens_param_tys(nm, &t) {
                            params.push((lname, sla_type(&lty)?));
                        }
                    }
                    // D1 (G8): a tagged-tuple parameter travels as
                    // (tag, payload) — the call site pushes the tag
                    // code plus the payload (see lower_local_call).
                    Ty::TupleVal(ts)
                        if ts.len() == 2 && ts[0] == Ty::Atom =>
                    {
                        params.push((Self::tuple_tag_name(nm), "i64".to_string()));
                        params.push((Self::tuple_val_name(nm), sla_type(&ts[1])?));
                    }
                    // G53 (D2): a union parameter travels as (flag,
                    // container payload, scalar i64, scalar f64).
                    // The flag iscont_<nm> means "is the container
                    // side"; the scalar slots reuse the dual slot
                    // names (<nm>_i, <nm>_f). All three container
                    // forms (list, tagged tuple, MapOut) are
                    // declared here.
                    Ty::Union(c, _) => {
                        params.push((Self::union_flag_name(nm), "bool".to_string()));
                        match c.as_ref() {
                            Ty::List(..) => {
                                params.push((nm.clone(), sla_type(c)?));
                                params.push((Self::list_len_name(nm), "i64".to_string()));
                            }
                            // Tuple stage: a tagged-tuple container
                            // travels as (tag, payload) (see the
                            // plain TupleVal arm above).
                            Ty::TupleVal(ts)
                                if ts.len() == 2 && ts[0] == Ty::Atom =>
                            {
                                params.push((Self::tuple_tag_name(nm), "i64".to_string()));
                                params.push((Self::tuple_val_name(nm), sla_type(&ts[1])?));
                            }
                            // Map stage: a MapOut container travels
                            // as its out-struct (see the plain
                            // Struct arm in call.rs).
                            Ty::Struct(sname) if self.is_map_out_ty(c) => {
                                params.push((nm.clone(), sname.clone()));
                            }
                            _ => {
                                return Err(Refusal::new(
                                    "4012",
                                    "union container side not yet supported".to_string(),
                                ));
                            }
                        }
                        params.push((Self::dual_int_name(nm), "i64".to_string()));
                        params.push((Self::dual_float_name(nm), "f64".to_string()));
                    }
                    _ => params.push((nm.clone(), sla_type(&t)?)),
                }
            }
        }
        Ok(params)
    }

}

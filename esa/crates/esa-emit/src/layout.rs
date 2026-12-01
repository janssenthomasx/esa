//! Struct layout derivation and result-shape analysis
//! (mirrors Python Translator._derive_input_layout etc.).
use crate::{node_children, Translator};
use esa_ast::value::{type_of_value, Env};
use esa_ast::{
    Cond, Field, FnKey, Node, PathStep, Refusal, Ty, Value, VarMapEntry,
};
use esa_ast::ty::join_types;

#[derive(Debug, Clone)]
pub enum Shape {
    Atom(String),
    TupleAtom(String, Vec<Node>),
    TuplePlain(Vec<Node>),
    Scalar(Node),
}

impl Shape {
    pub fn kind(&self) -> &'static str {
        match self {
            Shape::Atom(_) => "atom",
            Shape::TupleAtom(_, _) => "tuple-atom",
            Shape::TuplePlain(_) => "tuple-plain",
            Shape::Scalar(_) => "scalar",
        }
    }
}

/// Field typing join for `derive_input_layout`'s call-site-value
/// fill-in (G9 L6). Same as `join_types`, except an Atom joins into
/// I64 (atom-as-code: struct fields store atoms as their global
/// codes). Atom vs F64 and every other conflict still refuse 4011
/// via `join_types`.
fn join_field_types(a: &Ty, b: &Ty) -> Result<Ty, Refusal> {
    if matches!((a, b), (Ty::Atom, Ty::I64) | (Ty::I64, Ty::Atom)) {
        return Ok(Ty::I64);
    }
    join_types(a, b)
}

impl Translator {
    // ---------- struct layout derivation ----------
    pub fn derive_input_layout(&mut self, key: &FnKey) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        if clauses[0].args.len() != 1 {
            return Err(Refusal::new(
                "4012",
                format!("struct fn {}/{} must have arity 1", key.0, key.1),
            ));
        }
        let mut fields: Vec<Field> = Vec::new();
        let mut by_name: Vec<(String, usize)> = Vec::new();
        let mut tag_atoms: Vec<String> = Vec::new();
        let mut clause_conds: Vec<Vec<Cond>> = Vec::new();
        let mut varmaps: Vec<Vec<(String, VarMapEntry)>> = Vec::new();
        for cl in &clauses {
            let mut varmap: Vec<(String, VarMapEntry)> = Vec::new();
            let conds = self.pattern_conds(
                &cl.args[0],
                &mut fields,
                &mut by_name,
                &mut tag_atoms,
                &[],
                &mut varmap,
            )?;
            if let Node::Var(v) = &cl.args[0] {
                if v != "_" {
                    varmap.push((v.clone(), VarMapEntry::Whole));
                }
            }
            clause_conds.push(conds);
            varmaps.push(varmap);
        }
        self.fn_info_mut(key).clause_varmaps = varmaps;
        // fill in types for var fields from traced call-site values
        let arg_vals = self.call_site_values(key);
        for fi in 0..fields.len() {
            let fty = fields[fi].ty.clone();
            if let Some(t) = &fty {
                if !matches!(t, Ty::List(_, _)) {
                    continue;
                }
            }
            let mut t: Option<Ty> = None;
            for v in &arg_vals {
                let pv = match self.value_at_path(v, &fields[fi].path) {
                    Ok(pv) => pv,
                    Err(_) => continue,
                };
                let tt = match type_of_value(&pv) {
                    Ok(tt) => tt,
                    Err(_) => continue,
                };
                t = Some(match t {
                    None => tt,
                    // G9 (L6): an atom value joins into I64 here — an
                    // atom stored in a struct field is its global code
                    // (see sla_literal: a non-Bool Atom renders as its
                    // code), so a field that holds an int at one call
                    // site and an atom at another (e.g. div_safe's
                    // second element: i64 in the ok branch, atom in
                    // the error branch) is an i64 field. This is
                    // deliberately NOT a change to the global
                    // join_types lattice: an atom code colliding with
                    // an integer literal would silently mistranslate
                    // comparisons elsewhere; only this call-site-value
                    // typing point converges Atom into I64.
                    Some(prev) => join_field_types(&prev, &tt)?,
                });
            }
            if let Some(t) = t {
                match &fty {
                    Some(Ty::List(_, size)) => {
                        let size = *size;
                        let elem = match &t {
                            Ty::List(e, _) => (**e).clone(),
                            other => other.clone(),
                        };
                        fields[fi].ty = Some(Ty::List(Box::new(elem), size));
                    }
                    _ => {
                        fields[fi].ty = Some(t);
                    }
                }
            }
        }
        for f in &fields {
            if f.ty.is_none() {
                return Err(Refusal::new(
                    "4011",
                    format!("cannot type struct field {}", f.name),
                ));
            }
        }
        self.fn_info_mut(key).clause_conds = clause_conds;
        self.in_fields
            .retain(|(k, _)| k != key);
        self.in_fields.push((key.clone(), fields.clone()));
        let in_name = self.in_struct_name(key);
        let mut flist = vec![("tag".to_string(), Ty::I64)];
        for f in &fields {
            flist.push((f.name.clone(), f.ty.clone().unwrap()));
        }
        self.add_struct(&in_name, flist)?;
        let info = self.fn_info_mut(key);
        info.in_struct = Some(in_name.clone());
        info.param_types = vec![Ty::Struct(in_name)];
        info.in_fields = fields;
        info.tag_atoms = tag_atoms;
        let other = info.tag_atoms.len() as i64 + 1;
        info.other_tag = other;
        Ok(())
    }

    fn pattern_conds(
        &mut self,
        pat: &Node,
        fields: &mut Vec<Field>,
        by_name: &mut Vec<(String, usize)>,
        tag_atoms: &mut Vec<String>,
        path: &[PathStep],
        varmap: &mut Vec<(String, VarMapEntry)>,
    ) -> Result<Vec<Cond>, Refusal> {
        match pat {
            Node::Var(v) => {
                if v == "_" {
                    return Ok(Vec::new());
                }
                let name = v.to_lowercase();
                reg_field(fields, by_name, name, None, path)?;
                Ok(Vec::new())
            }
            Node::Atom(name) => {
                let fname = path_name(path);
                let fname = if fname.is_empty() { "f0".to_string() } else { fname };
                reg_field(fields, by_name, fname.clone(), Some(Ty::I64), path)?;
                Ok(vec![Cond::AtomEq(fname, name.clone())])
            }
            Node::Int(n) => {
                let fname = path_name(path);
                let fname = if fname.is_empty() { "f0".to_string() } else { fname };
                reg_field(fields, by_name, fname.clone(), Some(Ty::I64), path)?;
                Ok(vec![Cond::LitEq(fname, Value::Int(*n))])
            }
            Node::Float(f) => {
                let fname = path_name(path);
                let fname = if fname.is_empty() { "f0".to_string() } else { fname };
                reg_field(fields, by_name, fname.clone(), Some(Ty::F64), path)?;
                Ok(vec![Cond::LitEq(fname, Value::Float(*f))])
            }
            Node::Tuple(items) => {
                let mut conds = Vec::new();
                for (i, item) in items.iter().enumerate() {
                    // Only the TOP-LEVEL tuple's first atom is the input
                    // struct discriminant (Cond::Tag). A nested tuple's
                    // first atom is an ordinary field value: fall through
                    // to the recursion so it registers a field (e.g.
                    // f1_f0) plus a Cond::AtomEq on it. Treating it as a
                    // tag used to emit contradictory conditions such as
                    // `inp.tag == 1 && inp.tag == 2` (G4 item 1: nested
                    // tuple-pattern function params, e.g. tag({ok,{a,V}})).
                    if i == 0 && path.is_empty() {
                        if let Node::Atom(a) = item {
                            if !tag_atoms.contains(a) {
                                tag_atoms.push(a.clone());
                            }
                            let idx = tag_atoms.iter().position(|x| x == a).unwrap() + 1;
                            conds.push(Cond::Tag(idx as i64));
                            continue;
                        }
                    }
                    let mut sub_path = path.to_vec();
                    sub_path.push(PathStep::Idx(i));
                    let mut sub = self.pattern_conds(
                        item, fields, by_name, tag_atoms, &sub_path, varmap,
                    )?;
                    conds.append(&mut sub);
                }
                Ok(conds)
            }
            Node::List { items, tail } => {
                let base = path_name(path);
                let head_name = if base.is_empty() {
                    "head".to_string()
                } else {
                    format!("{}_head", base)
                };
                let n_name = if base.is_empty() {
                    "n".to_string()
                } else {
                    format!("{}_n", base)
                };
                let mut et = Ty::I64;
                for it in items {
                    match it {
                        Node::Var(_) => {}
                        Node::Int(_) => et = Ty::I64,
                        Node::Float(_) => et = Ty::F64,
                        _ => {}
                    }
                }
                let n_head = items.len() as i64;
                let mut list_path = path.to_vec();
                list_path.push(PathStep::List);
                reg_field(
                    fields,
                    by_name,
                    head_name.clone(),
                    Some(Ty::List(Box::new(et.clone()), 4)),
                    &list_path,
                )?;
                let mut len_path = path.to_vec();
                len_path.push(PathStep::Len);
                reg_field(
                    fields,
                    by_name,
                    n_name.clone(),
                    Some(Ty::I64),
                    &len_path,
                )?;
                let mut conds = Vec::new();
                if tail.is_none() {
                    conds.push(Cond::LenEq(n_name.clone(), n_head));
                } else {
                    conds.push(Cond::LenGe(n_name.clone(), n_head));
                }
                for (j, it) in items.iter().enumerate() {
                    match it {
                        Node::Var(v) => {
                            if v != "_" {
                                varmap.push((
                                    v.clone(),
                                    VarMapEntry::Head(head_name.clone(), j, et.clone()),
                                ));
                            }
                        }
                        Node::Int(n) => {
                            conds.push(Cond::HeadEq(head_name.clone(), j, Value::Int(*n)));
                        }
                        Node::Float(f) => {
                            conds.push(Cond::HeadEq(head_name.clone(), j, Value::Float(*f)));
                        }
                        Node::Atom(a) => {
                            conds.push(Cond::HeadAtomEq(head_name.clone(), j, a.clone()));
                        }
                        _ => {}
                    }
                }
                if let Some(t) = tail {
                    if let Node::Var(v) = &**t {
                        if v != "_" {
                            return Err(Refusal::new(
                                "4012",
                                "list tail as value not supported in struct lowering"
                                    .to_string(),
                            ));
                        }
                    }
                }
                Ok(conds)
            }
            Node::Bin { .. } => Err(Refusal::new(
                "4012",
                "binary pattern in struct fn".to_string(),
            )),
            Node::Str(_) => Err(Refusal::new(
                "4012",
                "string pattern in struct fn".to_string(),
            )),
            _ => Err(Refusal::new(
                "4014",
                format!("unsupported pattern {} in struct fn", pat.kind()),
            )),
        }
    }

    pub fn value_at_path(&self, val: &Value, path: &[PathStep]) -> Result<Value, Refusal> {
        let mut cur = val.clone();
        for step in path {
            match step {
                PathStep::Idx(i) => {
                    match &cur {
                        Value::Tuple(items) => {
                            cur = items
                                .get(*i)
                                .cloned()
                                .ok_or_else(|| {
                                    Refusal::new(
                                        "4012",
                                        format!("tuple index {} out of range", i),
                                    )
                                })?;
                        }
                        _ => {
                            return Err(Refusal::new(
                                "4012",
                                format!("not a tuple value: {:?}", cur),
                            ))
                        }
                    }
                }
                PathStep::List => {}
                PathStep::Len => {
                    let n = match &cur {
                        Value::List(v) => v.len() as i64,
                        Value::Tuple(v) => v.len() as i64,
                        Value::Bytes(v) => v.len() as i64,
                        _ => {
                            return Err(Refusal::new(
                                "4012",
                                format!("no length for {:?}", cur),
                            ))
                        }
                    };
                    cur = Value::Int(n);
                }
                PathStep::HeadIdx(j) => match &cur {
                    Value::List(v) => {
                        cur = v.get(*j).cloned().ok_or_else(|| {
                            Refusal::new("4012", format!("list index {} out of range", j))
                        })?;
                    }
                    _ => {
                        return Err(Refusal::new(
                            "4012",
                            format!("not a list value: {:?}", cur),
                        ))
                    }
                },
            }
        }
        Ok(cur)
    }

    fn call_site_values(&mut self, key: &FnKey) -> Vec<Value> {
        let mut vals: Vec<Value> = Vec::new();
        let (name, arity) = key.clone();
        let funcs = self.module.funcs.clone();
        for (_k2, clauses) in &funcs {
            for cl in clauses {
                let mut env = Env::new();
                for e in &cl.body {
                    if let Node::Match { pat, expr } = e {
                        if let Node::Var(v) = &**pat {
                            if let Ok(vv) = self.ev.ev(expr, &mut env.clone()) {
                                env.insert(v.clone(), vv);
                            }
                        }
                    }
                    self.walk_call_sites(e, &env, &name, arity, &mut vals);
                }
            }
        }
        vals
    }

    fn walk_call_sites(
        &mut self,
        node: &Node,
        env: &Env,
        name: &str,
        arity: usize,
        vals: &mut Vec<Value>,
    ) {
        if let Node::Call { module, name: n, args } = node {
            if module.is_none() && n == name && args.len() == arity {
                let mut env2 = env.clone();
                if let Ok(v) = self.ev.ev(&args[0], &mut env2) {
                    vals.push(v);
                }
            }
        }
        for child in node_children(node) {
            self.walk_call_sites(&child, env, name, arity, vals);
        }
    }

    // ---------- output layout ----------
    pub fn derive_output_layout(&mut self, key: &FnKey) -> Result<(), Refusal> {
        let shapes = self.collect_result_shapes(key);
        if shapes.is_empty() {
            self.fn_info_mut(key).ret_type = None;
            return Ok(());
        }
        let kinds: Vec<&str> = {
            let mut k: Vec<&str> = shapes.iter().map(|s| s.kind()).collect();
            k.sort();
            k.dedup();
            k
        };
        if kinds == ["atom"] {
            let info = self.fn_info_mut(key);
            info.out_scheme = Some("atom".to_string());
            info.ret_type = Some(Ty::Atom);
            for s in &shapes {
                if let Shape::Atom(a) = s {
                    if !info.atom_codes.iter().any(|(n, _)| n == a) {
                        let c = info.atom_codes.len() as i64 + 1;
                        info.atom_codes.push((a.clone(), c));
                    }
                }
            }
            return Ok(());
        }
        if kinds.iter().all(|k| *k == "tuple-atom" || *k == "atom") {
            let mut atoms: Vec<String> = Vec::new();
            for s in &shapes {
                match s {
                    Shape::TupleAtom(a, _) => {
                        if !atoms.contains(a) {
                            atoms.push(a.clone());
                        }
                    }
                    Shape::Atom(a) => {
                        if !atoms.contains(a) {
                            atoms.push(a.clone());
                        }
                    }
                    _ => {}
                }
            }
            let all_ok_err = atoms.iter().all(|a| a == "ok" || a == "error");
            let has_ok_tuple = shapes.iter().any(|s| {
                matches!(s, Shape::TupleAtom(a, _) if a == "ok")
            });
            if all_ok_err && has_ok_tuple {
                self.add_struct(
                    "Res",
                    vec![
                        ("ok".to_string(), Ty::Bool),
                        ("v".to_string(), Ty::I64),
                        ("err".to_string(), Ty::I64),
                    ],
                )?;
                let info = self.fn_info_mut(key);
                info.out_scheme = Some("res".to_string());
                info.ret_type = Some(Ty::Res);
                for s in &shapes {
                    if let Shape::TupleAtom(a, rest) = s {
                        if a == "error" && !rest.is_empty() {
                            if let Node::Atom(r) = &rest[0] {
                                self.res_err_code(r);
                            }
                        }
                    }
                }
                return Ok(());
            }
            let out_name = self.out_struct_name(key);
            self.add_struct(
                &out_name,
                vec![
                    ("tag".to_string(), Ty::I64),
                    ("v".to_string(), Ty::I64),
                ],
            )?;
            let info = self.fn_info_mut(key);
            info.out_struct = Some(out_name.clone());
            info.ret_type = Some(Ty::Struct(out_name));
            info.out_scheme = Some("tagged".to_string());
            for a in atoms {
                if !info.atom_codes.iter().any(|(n, _)| n == &a) {
                    let c = info.atom_codes.len() as i64 + 1;
                    info.atom_codes.push((a, c));
                }
            }
            return Ok(());
        }
        if kinds == ["tuple-plain"] {
            let arity = match &shapes[0] {
                Shape::TuplePlain(items) => items.len(),
                _ => unreachable!(),
            };
            for s in &shapes {
                if let Shape::TuplePlain(items) = s {
                    if items.len() != arity {
                        return Err(Refusal::new(
                            "4012",
                            "result tuple arity differs".to_string(),
                        ));
                    }
                }
            }
            let out_name = self.out_struct_name(key);
            let rt = self.trace_get(key).map(|t| t.ret.clone());
            let mut elem_types: Option<Vec<Ty>> = None;
            if let Some(Ty::TupleVal(ts)) = rt {
                if ts.len() == arity {
                    elem_types = Some(ts);
                }
            }
            let mut fields = Vec::new();
            for i in 0..arity {
                let ft = match &elem_types {
                    Some(ts) => ts[i].clone(),
                    None => Ty::I64,
                };
                fields.push((format!("f{}", i), ft));
            }
            self.add_struct(&out_name, fields)?;
            let info = self.fn_info_mut(key);
            info.out_struct = Some(out_name.clone());
            info.ret_type = Some(Ty::Struct(out_name));
            info.out_scheme = Some("plain".to_string());
            return Ok(());
        }
        if kinds == ["scalar"] {
            let ret = self.trace_get(key).map(|t| t.ret.clone());
            let info = self.fn_info_mut(key);
            info.out_scheme = Some("scalar".to_string());
            info.ret_type = ret;
            return Ok(());
        }
        Err(Refusal::new(
            "4012",
            format!("mixed result shapes for {}/{}", key.0, key.1),
        ))
    }

    fn collect_result_shapes(&self, key: &FnKey) -> Vec<Shape> {
        let mut shapes = Vec::new();
        if let Some(clauses) = self.module.get_func(key) {
            for cl in clauses {
                let last = &cl.body[cl.body.len() - 1];
                shapes.extend(self.result_shapes_of(last));
            }
        }
        shapes
    }

    fn result_shapes_of(&self, node: &Node) -> Vec<Shape> {
        match node {
            Node::Tuple(items) => {
                if !items.is_empty() {
                    if let Node::Atom(a) = &items[0] {
                        return vec![Shape::TupleAtom(a.clone(), items[1..].to_vec())];
                    }
                }
                vec![Shape::TuplePlain(items.clone())]
            }
            Node::Atom(a) => vec![Shape::Atom(a.clone())],
            Node::Case { clauses, .. } => {
                let mut out = Vec::new();
                for cl in clauses {
                    out.extend(self.result_shapes_of(&cl.body[cl.body.len() - 1]));
                }
                out
            }
            Node::Begin { body } => self.result_shapes_of(&body[body.len() - 1]),
            _ => vec![Shape::Scalar(node.clone())],
        }
    }

    // ---------- input atom tables ----------
    pub fn collect_input_atoms(&mut self) {
        let keys: Vec<FnKey> = self.fns.iter().map(|(k, _)| k.clone()).collect();
        for key in &keys {
            let mut codes: Vec<(String, i64)> = Vec::new();
            let clauses = self.module.get_func(key).unwrap().clone();
            for cl in &clauses {
                for p in &cl.args {
                    pattern_atoms(p, &mut codes);
                }
                for e in &cl.body {
                    case_pattern_atoms(e, &mut codes);
                }
            }
            let info = self.fn_info_mut(key);
            info.other_atom_code = codes.len() as i64 + 1;
            info.input_atom_codes = codes;
        }
    }
}

fn pattern_atoms(pat: &Node, codes: &mut Vec<(String, i64)>) {
    if let Node::Atom(a) = pat {
        if a != "true" && a != "false" && !codes.iter().any(|(n, _)| n == a) {
            let c = codes.len() as i64 + 1;
            codes.push((a.clone(), c));
        }
    }
    for child in node_children(pat) {
        pattern_atoms(&child, codes);
    }
}

fn case_pattern_atoms(node: &Node, codes: &mut Vec<(String, i64)>) {
    if let Node::Case { clauses, .. } = node {
        for cl in clauses {
            pattern_atoms(&cl.pat, codes);
            for e in &cl.body {
                case_pattern_atoms(e, codes);
            }
        }
        return;
    }
    for child in node_children(node) {
        case_pattern_atoms(&child, codes);
    }
}

/// _path_name: join 'f{i}' for idx steps with '_'.
pub fn path_name(path: &[PathStep]) -> String {
    let mut parts = Vec::new();
    for step in path {
        if let PathStep::Idx(i) = step {
            parts.push(format!("f{}", i));
        }
    }
    parts.join("_")
}

fn reg_field(
    fields: &mut Vec<Field>,
    by_name: &mut Vec<(String, usize)>,
    mut name: String,
    typ: Option<Ty>,
    path: &[PathStep],
) -> Result<(), Refusal> {
    if let Some(&(_, idx)) = by_name.iter().find(|(n, _)| *n == name) {
        if fields[idx].path != path {
            let pn = path_name(path);
            if !pn.is_empty() {
                name = pn;
            }
        }
    }
    if let Some(&(_, idx)) = by_name.iter().find(|(n, _)| *n == name) {
        let old_ty = fields[idx].ty.clone();
        if let Some(t) = &typ {
            if let Some(old) = &old_ty {
                if old != t {
                    return Err(Refusal::new(
                        "4011",
                        format!("field {} type conflict", name),
                    ));
                }
            }
        }
        if typ.is_some() {
            fields[idx].ty = typ;
        }
        return Ok(());
    }
    by_name.push((name.clone(), fields.len()));
    fields.push(Field { name, ty: typ, path: path.to_vec() });
    Ok(())
}

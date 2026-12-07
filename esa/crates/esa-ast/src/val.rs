//! Lowered values and function info (mirrors Python Val / FnInfo).
use crate::ty::Ty;
use crate::value::Value;
use crate::ast::FnKey;

/// Code of a lowered value: a plain string, a list pair (array, len),
/// or a byte-slice triple (array, offset, len). Mirrors Python, where
/// Val.code is a str or a 2-/3-tuple of strs.
#[derive(Debug, Clone, PartialEq)]
pub enum Code {
    Str(String),
    Pair(String, String),
    Slice(String, String, String),
}

impl Code {
    pub fn as_str(&self) -> &str {
        match self {
            Code::Str(s) => s,
            _ => panic!("Val.code is not a plain string"),
        }
    }
    pub fn pair(&self) -> (&str, &str) {
        match self {
            Code::Pair(a, b) => (a, b),
            _ => panic!("Val.code is not a list pair"),
        }
    }
    pub fn slice(&self) -> (&str, &str, &str) {
        match self {
            Code::Slice(a, b, c) => (a, b, c),
            _ => panic!("Val.code is not a byte slice"),
        }
    }
    pub fn is_pair(&self) -> bool {
        matches!(self, Code::Pair(_, _))
    }
    pub fn is_slice(&self) -> bool {
        matches!(self, Code::Slice(_, _, _))
    }
}

/// G34: the runtime true-length shape of a nested list value.
///
/// Unlike `NestShape` (esa-emit, static-only: `len: usize` plus one
/// shape per element), a runtime shape must survive values whose
/// lengths are only known at runtime (parameters, mk returns,
/// runtime-built literals). A per-element `Vec` cannot be indexed
/// by a runtime index, so each list node carries:
///   * `elem`: the shape of the elements (uniform per level,
///     following the element type);
///   * `lens`: when the elements are lists, an expression for the
///     array holding each element's length (a literal array, a
///     `<nm>_lens` parameter, or an out-struct field); `None` when
///     the elements are scalars.
/// The list's own length is NOT stored here: the top level uses
/// the Pair len code and inner levels use the parent's `lens[i]`.
/// This refines PLAN section 4's `RuntimeShape` (which kept
/// NestShape's `len: String` + `elems: Vec`): the `Vec` cannot
/// express a runtime-indexed inner length, and the lens array is
/// what the runtime comparison loop actually needs. Scope, iron
/// rule and acceptance are unchanged; the deviation is recorded
/// in RESULT-gate34.md.
#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeShape {
    Scalar,
    List {
        elem: Box<RuntimeShape>,
        lens: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Val {
    pub code: Code,
    pub ty: Ty,
    pub statik: Option<Value>,
    /// G34: runtime true-length shape of a nested list value, when
    /// threading has established it (literals, nested-list params,
    /// mk returns). `None` means "no threaded shape": a nested
    /// comparison on it refuses 4012 unless the static arm
    /// (nest_shape) derives the shape. Bindings clone the Val, so
    /// a shape survives `Y = X` forwarding unchanged.
    pub shape: Option<RuntimeShape>,
}

impl Val {
    pub fn new(code: Code, ty: Ty, statik: Option<Value>) -> Val {
        Val { code, ty, statik, shape: None }
    }
    pub fn str(code: String, ty: Ty, statik: Option<Value>) -> Val {
        Val { code: Code::Str(code), ty, statik, shape: None }
    }
    /// Attach a threaded runtime shape to this value.
    pub fn with_shape(mut self, shape: RuntimeShape) -> Val {
        self.shape = Some(shape);
        self
    }
    /// The rendered code as a plain string (only for Str codes).
    pub fn code_str(&self) -> &str {
        self.code.as_str()
    }
}

/// One struct field: (name, type, path). Mirrors Python's mutable
/// [name, type, path] field lists.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: Option<Ty>,
    pub path: Vec<PathStep>,
}

/// A path step into a value: ('idx', i) / ('list',) / ('len',) /
/// ('headidx', j) in Python.
#[derive(Debug, Clone, PartialEq)]
pub enum PathStep {
    Idx(usize),
    List,
    Len,
    HeadIdx(usize),
}

/// A match condition registered by _pattern_conds.
#[derive(Debug, Clone, PartialEq)]
pub enum Cond {
    Tag(i64),
    LenEq(String, i64),
    LenGe(String, i64),
    HeadEq(String, usize, Value),
    HeadAtomEq(String, usize, String),
    LitEq(String, Value),
    AtomEq(String, String),
}

impl Cond {
    /// Whether this condition holds when every struct field carries
    /// its zero value (the other_tag fallback encoding: tag =
    /// other_tag, i64 fields 0, f64 fields 0.0, list heads all 0).
    /// Used by the G10 (L7) fallback guard: a clause whose
    /// conditions are all zero-satisfiable would spuriously match a
    /// fallback-encoded value. The comparison semantics mirror the
    /// SLA the conditions lower to (structfn.rs): `inp.tag == n`,
    /// `inp.f == v`, `inp.n == 0`, `inp.head[j] == v` (HeadEq floats
    /// are cast to i64). Atom codes start at 1, so an AtomEq or a
    /// HeadAtomEq can never hold on a zeroed field; a Tag condition
    /// can never hold either, since other_tag is tag_atoms.len()+1.
    pub fn zero_satisfied(&self, other_tag: i64) -> bool {
        match self {
            Cond::Tag(n) => *n == other_tag,
            Cond::LenEq(_, n) => *n == 0,
            Cond::LenGe(_, n) => *n <= 0,
            Cond::HeadEq(_, _, Value::Int(m)) => *m == 0,
            Cond::HeadEq(_, _, Value::Float(f)) => (*f as i64) == 0,
            Cond::HeadEq(_, _, _) => true,
            Cond::HeadAtomEq(_, _, _) => false,
            Cond::LitEq(_, Value::Int(n)) => *n == 0,
            Cond::LitEq(_, Value::Float(f)) => *f == 0.0,
            Cond::LitEq(_, _) => true,
            Cond::AtomEq(_, _) => false,
        }
    }
}

/// A varmap entry: ('whole', ...) or ('head', field, index, elem type).
#[derive(Debug, Clone, PartialEq)]
pub enum VarMapEntry {
    Whole,
    Head(String, usize, Ty),
}

/// Function info (mirrors Python FnInfo plus its dynamic attributes).
#[derive(Debug, Clone)]
pub struct FnInfo {
    pub key: FnKey,
    pub kind: String,
    pub param_types: Vec<Ty>,
    pub ret_type: Option<Ty>,
    pub in_struct: Option<String>,
    pub out_struct: Option<String>,
    /// Result-atom codes, in first-seen order.
    pub atom_codes: Vec<(String, i64)>,
    /// param idx -> guard set ("is_integer" / "is_float",
    /// '+'-joined, first-seen order) for dual params (G9; G24:
    /// the set, not the last guard, so a three-form param is
    /// detectable — the string value is write-only, every reader
    /// uses is_some() only).
    pub is_int_param: Vec<(usize, String)>,
    /// param idxs with an is_atom guard (G24: float/atom dual,
    /// kind B). A param is kind B iff it is in this set and its
    /// guard set is exactly {"is_float"} (see dual_kind).
    pub is_fa_param: Vec<usize>,
    /// param idxs with an is_binary guard (G25: binary/list
    /// union, kind BL). Recorded separately from is_int_param
    /// because is_binary is not a numeric guard.
    pub is_bin_param: Vec<usize>,
    /// param idxs with an is_number guard (G25: recorded
    /// separately, NOT in is_int_param, so the param_types push
    /// keeps the trace type — an is_number-only param is Dual
    /// only when the trace says so; see is_tri).
    pub is_number_param: Vec<usize>,
    /// param idx -> the List type a BL param's list form carries
    /// (G25): the tracer's arg-join loses the List side when the
    /// first-seen type is Bytes, so infer re-scans the call sites
    /// for List-typed args and records the joined type here. None
    /// when no call site passes a list (a dummy [i64; 1] is then
    /// used for the slot, never indexed, len 0).
    pub bl_list_ty: Vec<(usize, Ty)>,
    /// param idxs that are genuinely mixed binary/list (G25 fix):
    /// at least one call site passes a Bytes value and at least
    /// one passes a List value, or some call site is not
    /// statically knowable (a variable, e.g. a helper forwarding
    /// a BL value — the re-scan cannot see through it). A param
    /// whose literal call sites are all one form is NOT mixed:
    /// it keeps its single type (G19 guard_isbinary fb/fl — a
    /// binary-only param stays Bytes, a list-only one stays a
    /// list). Computed by collect_bl_list_ty; is_bl reads this.
    pub bl_mixed: Vec<usize>,
    pub actor: bool,
    /// out_scheme: "atom" | "res" | "tagged" | "plain" | "scalar" |
    /// "list" (a scalar function returning a list via the out-struct
    /// {vals, n}, G11 Item 5).
    pub out_scheme: Option<String>,
    /// Input-atom codes (call sites + case patterns share codes).
    pub input_atom_codes: Vec<(String, i64)>,
    pub other_atom_code: i64,
    pub tag_atoms: Vec<String>,
    pub other_tag: i64,
    pub clause_varmaps: Vec<Vec<(String, VarMapEntry)>>,
    /// Per-clause match conditions, one Vec<Cond> per clause, in
    /// clause order. Stored per function: the old shared
    /// Translator.clause_conds slot was overwritten by each
    /// derive_input_layout call, so a module with two struct
    /// functions lowered the first with the second's conditions
    /// (G4 item 1: silent wrong code, e.g. missing LenEq/HeadEq).
    pub clause_conds: Vec<Vec<Cond>>,
    pub in_fields: Vec<Field>,
}

impl FnInfo {
    pub fn new(key: FnKey) -> FnInfo {
        FnInfo {
            key,
            kind: String::new(),
            param_types: Vec::new(),
            ret_type: None,
            in_struct: None,
            out_struct: None,
            atom_codes: Vec::new(),
            is_int_param: Vec::new(),
            is_fa_param: Vec::new(),
            is_bin_param: Vec::new(),
            is_number_param: Vec::new(),
            bl_list_ty: Vec::new(),
            bl_mixed: Vec::new(),
            actor: false,
            out_scheme: None,
            input_atom_codes: Vec::new(),
            other_atom_code: 1,
            tag_atoms: Vec::new(),
            other_tag: 1,
            clause_varmaps: Vec::new(),
            clause_conds: Vec::new(),
            in_fields: Vec::new(),
        }
    }
    pub fn is_int_param(&self, j: usize) -> Option<&str> {
        self.is_int_param
            .iter()
            .find(|(k, _)| *k == j)
            .map(|(_, v)| v.as_str())
    }
    /// Dual kind of param j (G24): "A" (int/float) or "B"
    /// (float/atom), if dual. B iff the guard set is exactly
    /// {"is_float"} and an is_atom guard exists; any other
    /// int/float-guarded param is A — including {is_integer,
    /// is_float} with no atom (the ordinary G9 shape). A
    /// three-form param (is_integer + is_float + is_atom) is
    /// neither — it is Tri (see is_tri), not a dual kind.
    pub fn dual_kind(&self, j: usize) -> Option<&'static str> {
        let set = self.is_int_param(j)?;
        let kinds: Vec<&str> = set.split('+').collect();
        let has_float = kinds.contains(&"is_float");
        let has_int = kinds.contains(&"is_integer");
        if has_float && has_int && self.is_fa_param.contains(&j) {
            return None;
        }
        if has_float && self.is_fa_param.contains(&j) {
            return Some("B");
        }
        Some("A")
    }
    /// True iff param j carries all three type guards
    /// (is_integer + is_float + is_atom): not a dual kind.
    pub fn is_three_form(&self, j: usize) -> bool {
        let Some(set) = self.is_int_param(j) else {
            return false;
        };
        let kinds: Vec<&str> = set.split('+').collect();
        kinds.contains(&"is_float")
            && kinds.contains(&"is_integer")
            && self.is_fa_param.contains(&j)
    }
    /// True iff param j is a Tri param (G25, G44): it takes three
    /// shapes (int | float | atom) in one triple (flag istr_,
    /// i64 slot, f64 slot). Either a three-form guard set, or
    /// an is_number guard on a trace-Dual param (is_number is
    /// int|float|atom; Tri is a superset of Dual-B, so a
    /// float|atom-only value still travels correctly, the int
    /// state simply unused). Checked BEFORE dual_kind at every
    /// dispatch site: dual_kind answers "A" for an is_number-only
    /// param (is_number is neither is_float nor is_integer).
    pub fn is_tri(&self, j: usize) -> bool {
        if self.is_three_form(j) {
            return true;
        }
        if self.is_number_param.contains(&j)
            && self.param_types.get(j) == Some(&Ty::Dual)
        {
            return true;
        }
        // G44: a pure-trace Tri parameter — the trace joined
        // int/float/atom call sites into Ty::Tri (see the trace
        // arm in eval_call.rs). No guard marks are involved.
        self.param_types.get(j) == Some(&Ty::Tri)
    }

    /// True iff param j carries exactly the two-form guard set
    /// {is_integer, is_atom} (is_integer marked, is_atom marked,
    /// no is_float): a Tri parameter (G46), not a Dual one.
    /// Three-form params and kind-B params answer false here.
    pub fn is_int_atom_param(&self, j: usize) -> bool {
        let Some(set) = self.is_int_param(j) else {
            return false;
        };
        let kinds: Vec<&str> = set.split('+').collect();
        kinds.contains(&"is_integer")
            && !kinds.contains(&"is_float")
            && self.is_fa_param.contains(&j)
    }
    /// True iff param j is a BL param (G25): a genuinely mixed
    /// binary/list union (see bl_mixed). The flag isbin_ means
    /// "is binary"; the param travels as (flag, Bytes slot, list
    /// array, list len). A merely is_binary-guarded param is NOT
    /// BL unless its call sites mix the two forms — a binary-only
    /// param stays Bytes, a list-only one stays a list (G19
    /// guard_isbinary fb/fl).
    pub fn is_bl(&self, j: usize) -> bool {
        self.bl_mixed.contains(&j)
    }
    /// The List type a BL param's list form carries, if recorded
    /// (see bl_list_ty).
    pub fn bl_list_ty(&self, j: usize) -> Option<Ty> {
        self.bl_list_ty
            .iter()
            .find(|(k, _)| *k == j)
            .map(|(_, t)| t.clone())
    }
    pub fn atom_code(&self, name: &str) -> Option<i64> {
        self.atom_codes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, c)| *c)
    }
    pub fn input_atom_code(&self, name: &str) -> i64 {
        match self
            .input_atom_codes
            .iter()
            .find(|(n, _)| n == name)
        {
            Some((_, c)) => *c,
            None => self.other_atom_code,
        }
    }
}

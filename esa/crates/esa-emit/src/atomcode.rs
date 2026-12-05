//! Atom-code helpers for local calls (G38: split out of call.rs --
//! 700-line file cap).
use crate::Translator;

impl Translator {
    pub(crate) fn input_atom_code(&self, info: &esa_ast::FnInfo, atom_name: &str) -> i64 {
        info.input_atom_code(atom_name)
    }

    /// G38 (A1): the code for an atom argument to a callee with
    /// no pattern atoms (empty input table): the caller's own
    /// code for the atom -- the enclosing function's input-table
    /// code when the name is in it, else the GLOBAL code (the
    /// same rule expr.rs Node::Atom uses, so the passed code and
    /// any literal use of the atom agree). A callee WITH pattern
    /// atoms keeps the old input_atom_code convention (its case
    /// dispatch compares against input codes); only the
    /// empty-table path changes, so no case-dispatch callee is
    /// affected. Without this, every atom argument to such a
    /// callee collapsed to other_atom_code (1) -- mk(a)/mk(b)
    /// both emitted mk(1), a silent wrong answer.
    pub(crate) fn caller_atom_code(
        &mut self,
        info: &esa_ast::FnInfo,
        atom_name: &str,
        atoms: Option<&[(String, i64)]>,
    ) -> i64 {
        if !info.input_atom_codes.is_empty() {
            return self.input_atom_code(info, atom_name);
        }
        if let Some(table) = atoms {
            if let Some((_, c)) = table.iter().find(|(n, _)| n == atom_name) {
                return *c;
            }
        }
        self.atom_code_global(atom_name)
    }
}

//! SLA text writer (mirrors Python Writer).
pub struct Writer {
    pub lines: Vec<String>,
    pub ind: usize,
}

impl Writer {
    pub fn new() -> Writer {
        Writer { lines: Vec::new(), ind: 0 }
    }

    pub fn w(&mut self, s: &str) {
        let mut line = String::new();
        for _ in 0..self.ind {
            line.push_str("    ");
        }
        line.push_str(s);
        self.lines.push(line);
    }

    pub fn open(&mut self, s: &str) {
        self.w(&format!("{} {{", s));
        self.ind += 1;
    }

    /// close() defaults to a semicolon (mirrors Python close(semi=True)).
    pub fn close(&mut self) {
        self.ind -= 1;
        self.w("};");
    }

    pub fn close_nosemi(&mut self) {
        self.ind -= 1;
        self.w("}");
    }

    pub fn else_if(&mut self, s: &str) {
        self.ind -= 1;
        self.w(&format!("}} else if {} {{", s));
        self.ind += 1;
    }

    pub fn else_(&mut self) {
        self.ind -= 1;
        self.w("} else {");
        self.ind += 1;
    }

    pub fn text(&self) -> String {
        let mut out = self.lines.join("\n");
        out.push('\n');
        out
    }
}

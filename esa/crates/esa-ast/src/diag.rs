//! Diagnostics: refusal with an ERLSA-xxxx code (mirrors Python Refusal).
use std::fmt;

#[derive(Debug, Clone)]
pub struct Refusal {
    pub code: String,
    pub msg: String,
}

impl Refusal {
    pub fn new(code: &str, msg: String) -> Refusal {
        Refusal { code: code.to_string(), msg }
    }
    pub fn display(&self) -> String {
        format!("[ERLSA-{}] {}", self.code, self.msg)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.msg)
    }
}

impl std::error::Error for Refusal {}

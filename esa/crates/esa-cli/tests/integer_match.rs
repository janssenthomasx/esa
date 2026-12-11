use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        loop {
            let dir = std::env::temp_dir().join(format!(
                "esa-int-match-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create scratch: {e}"),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn emit(case: &str) -> String {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../harness/probes/integer-match")
        .join(format!("{case}.esa"));
    let scratch = Scratch::new();
    let out = scratch.0.join("case.sla");
    let result = Command::new(env!("CARGO_BIN_EXE_esa"))
        .arg(input)
        .arg("-o")
        .arg(&out)
        .current_dir(&scratch.0)
        .output()
        .expect("run ESA");
    assert!(
        result.status.success(),
        "{case}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::read_to_string(out).expect("read emitted SLA")
}

fn main_body(text: &str) -> &str {
    let (_, after) = text.split_once("fn main() -> i32 {").unwrap();
    after.split_once("\n}").unwrap().0
}

#[test]
fn matching_literal_has_no_failure_check() {
    let sla = emit("q_match_equal");
    let body = main_body(&sla);
    assert!(body.contains("kept"));
    assert!(!body.contains("badmatch"));
}

#[test]
fn wrong_integer_or_float_does_not_fall_through_silently() {
    for case in ["q_match_fail", "q_match_float"] {
        let sla = emit(case);
        let body = main_body(&sla);
        let failure = body.find("panic(").expect("runtime failure path");
        let after = body.find("continued").expect("later statement emitted");
        assert!(failure < after);
    }
}

#[test]
fn runtime_rhs_is_checked_once_and_match_produces_its_value() {
    let sla = emit("q_match_once");
    let (_, checked) = sla.split_once("fn checked(").unwrap();
    let body = checked.split_once("\n}").unwrap().0;
    assert_eq!(body.matches("amount(").count(), 1, "{body}");
    assert!(body.contains("!= 1 { panic("), "{body}");
    assert!(body.contains("return "), "{body}");
}

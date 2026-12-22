use super::fixtures::{file_code, project, session};

#[test]
fn python_bodies_are_elided_and_methods_nest_under_class() {
    let dir = project();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();
    let code = file_code(&s, "calc.py");

    assert!(code.contains("class Calculator:"), "{code}");
    assert!(code.contains("    def add(self, a, b):"), "{code}");
    assert!(code.contains("    def scale(self, x):"), "{code}");
    assert!(code.contains("def main():"), "{code}");
    assert!(!code.contains("return a + b"), "body leaked: {code}");
    assert!(
        !code.contains("import os"),
        "imports are not entities: {code}"
    );
    assert!(code.contains("…"), "elision marker missing: {code}");
}

#[test]
fn rust_and_typescript_files_compress_to_signatures() {
    let dir = project();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();

    let rs = file_code(&s, "lib.rs");
    assert!(rs.contains("pub struct Cache {"), "{rs}");
    assert!(rs.contains("    pub fn new(size: usize) -> Self {"), "{rs}");
    assert!(!rs.contains("Cache { size }"), "body leaked: {rs}");

    let ts = file_code(&s, "app.ts");
    assert!(ts.contains("export class Service {"), "{ts}");
    assert!(ts.contains("  run(input: string): void {"), "{ts}");
    assert!(ts.contains("export function build(opts"), "{ts}");
    assert!(!ts.contains("console.log"), "body leaked: {ts}");
    assert!(!ts.contains("return new Service"), "body leaked: {ts}");
}

#[test]
fn non_code_files_keep_full_contents() {
    let dir = project();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();
    let md = file_code(&s, "README.md");
    assert!(md.contains("Some prose that is not code."), "{md}");
    assert!(md.contains("# Title"), "{md}");
    let hbs = file_code(&s, "template.hbs");
    assert!(
        hbs.contains("kept body text"),
        "unsupported language elided: {hbs}"
    );
}

#[test]
fn code_without_declarations_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let source = "print('Hello')\n";
    std::fs::write(dir.path().join("app.py"), source).unwrap();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();
    assert_eq!(file_code(&s, "app.py"), source);
}

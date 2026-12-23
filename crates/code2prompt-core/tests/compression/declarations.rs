use super::fixtures::{file_code, session};
use rstest::rstest;
use std::fs;
use tempfile::TempDir;

#[rstest]
#[case::identical_methods(
    "lib.rs",
    "mod a { fn run() { secret(); } } mod b { fn run() { secret(); } }",
    &["mod a {", "    fn run() {", "mod b {", "    fn run() {"],
)]
#[case::comment_before_declaration(
    "app.ts",
    "/* function late() { secret(); } */ function late() { secret(); }",
    &["function late() {"],
)]
#[case::string_before_declaration(
    "app.ts",
    "log('function late() { secret(); }'); function late() { secret(); }",
    &["function late() {"],
)]
#[case::rust(
    "lib.rs",
    "fn first() { secret(); } fn second() { secret(); }",
    &["fn first() {", "fn second() {"],
)]
#[case::python(
    "app.py",
    "def tiny(): return 'secret'",
    &["def tiny():"],
)]
#[case::typescript(
    "app.ts",
    "export function tiny() { return 'secret'; }",
    &["export function tiny() {"],
)]
#[case::default_export(
    "app.js",
    "export default function tiny() { return 'secret'; }",
    &["export default function tiny() {"],
)]
#[case::arrow(
    "app.ts",
    "export const twice = (x: number) => secret(x);",
    &["export const twice = (x: number) =>"],
)]
#[case::generic(
    "lib.rs",
    "#[inline]\npub fn id<\n T: Copy,\n>(x: T) -> T\nwhere\n T: Clone,\n{ secret(x) }",
    &["#[inline]", "pub fn id<", "T: Copy,", ">(x: T) -> T", "where", "T: Clone,", "{"],
)]
#[case::constraint(
    "app.ts",
    "export function parse<\n T extends string,\n>(x: T): T { return secret(x); }",
    &["export function parse<", "T extends string,", ">(x: T): T {"],
)]
#[case::literal(
    "app.py",
    "def paren(value='('):\n    return 'secret'",
    &["def paren(value='('):"],
)]
#[case::trait_methods(
    "lib.rs",
    "trait Reader {\n fn read(&self) -> usize;\n fn ok(&self) -> bool { secret() }\n}",
    &["trait Reader {", "    fn read(&self) -> usize;", "    fn ok(&self) -> bool {"],
)]
#[case::interface(
    "app.ts",
    "export interface Reader {\n read(input: string): number;\n label: string;\n}",
    &["export interface Reader {", "    read(input: string): number;", "    label: string;"],
)]
#[case::decorator(
    "app.py",
    "class Calc:\n    @property\n    def total(self): return 'secret'",
    &["class Calc:", "    @property", "    def total(self):"],
)]
#[case::attribute(
    "lib.rs",
    "#[cfg_attr(\n test, inline\n)]\nfn run<'a>(\n s: &'a str,\n) -> &'a str { secret(s) }",
    &["#[cfg_attr(", "test, inline", ")]", "fn run<'a>(", "s: &'a str,", ") -> &'a str {"],
)]
#[case::callback(
    "app.ts",
    "describe('suite',()=>{\n it('works',()=>{ secret(); });\n});",
    &["describe('suite',()=>{", "    it('works',()=>{"],
)]
#[case::unicode(
    "lib.rs",
    "fn café() { secret(); } fn résumé() { secret(); }",
    &["fn café() {", "fn résumé() {"],
)]
#[case::ts_decorator(
    "app.ts",
    "class C {\n @memo\n f() { secret(); }\n}",
    &["class C {", "    @memo", "    f() {"],
)]
#[case::destructured(
    "app.ts",
    "function f({\n a,\n b,\n}: Props): void { secret(); }",
    &["function f({", "a,", "b,", "}: Props): void {"],
)]
fn keeps_only_signatures(#[case] path: &str, #[case] source: &str, #[case] expected: &[&str]) {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(path), source).unwrap();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();
    let code = file_code(&s, path);
    let headers: Vec<_> = code.lines().filter(|line| line.trim() != "…").collect();
    assert_eq!(headers, expected, "{code}");
    assert!(!code.contains("secret"), "{code}");
}

#[test]
fn long_parameter_list_keeps_return_type() {
    let dir = TempDir::new().unwrap();
    let args: String = (0..40).map(|i| format!("arg{i}: usize,\n")).collect();
    let source = format!("fn long(\n{args}) -> usize {{ secret() }}");
    fs::write(dir.path().join("lib.rs"), source).unwrap();
    let mut s = session(&dir, true);
    s.load_codebase().unwrap();
    let code = file_code(&s, "lib.rs");
    assert!(code.contains("arg39: usize,\n) -> usize {"));
    assert!(!code.contains("secret"));
}

#[test]
fn preserves_nested_scopes_and_original_positions() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("app.py"),
        "import sys\n\ndef outer():\n    def inner():\n        return 1\n    return inner()\n\ndef other():\n    pass\n").unwrap();
    let mut s = session(&dir, true);
    s.config.line_numbers = true;
    s.load_codebase().unwrap();
    assert_eq!(
        file_code(&s, "app.py"),
        "     | …\n   3 | def outer():\n   4 |     def inner():\n     |         …\n   8 | def other():\n     |     …\n"
    );
}

#[rstest]
#[case::primitive("app.ts", "export type Id = string;")]
#[case::object("app.ts", "type Point = { x: number; y: number };")]
#[case::union("app.ts", "type Result = 'ok' | 'error';")]
#[case::generic("app.ts", "type Pair<T> = [T, T];")]
#[case::rust("lib.rs", "pub type Id = u64;")]
#[case::rust_generic("lib.rs", "type Pair<T> = (T, T);")]
fn preserves_type_aliases_in_code_and_map(#[case] path: &str, #[case] alias: &str) {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(path), alias).unwrap();
    let mut s = session(&dir, true);
    s.config.entity_map = true;
    s.load_codebase().unwrap();

    assert_eq!(file_code(&s, path).trim_end(), alias);
    let entities = &s.data.files.as_ref().unwrap()[0].entities;
    assert_eq!(entities[0].signature.as_deref(), Some(alias));
}

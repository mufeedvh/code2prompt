//! Integration tests for `compress`: file bodies replaced by entity signatures.

use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::session::Code2PromptSession;
use std::fs;
use tempfile::TempDir;

const CALC_PY: &str = "import os\n\nclass Calculator:\n    rate = 3\n\n    def add(self, a, b):\n        return a + b\n\n    def scale(self, x):\n        return x * self.rate\n\ndef main():\n    print(Calculator().add(1, 2))\n";
const LIB_RS: &str = "use std::fmt;\n\npub struct Cache {\n    size: usize,\n}\n\nimpl Cache {\n    pub fn new(size: usize) -> Self {\n        Cache { size }\n    }\n}\n";
const APP_TS: &str = "import { x } from \"./x\";\n\nexport class Service {\n  run(input: string): void {\n    console.log(input);\n  }\n}\n\nexport function build(opts: object) {\n  return new Service();\n}\n";
const README: &str = "# Title\n\nSome prose that is not code.\n";
const UNKNOWN_LANG: &str = "{{#if code}}\n  kept body text\n{{/if}}\n";

fn project() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("calc.py"), CALC_PY).unwrap();
    fs::write(dir.path().join("lib.rs"), LIB_RS).unwrap();
    fs::write(dir.path().join("app.ts"), APP_TS).unwrap();
    fs::write(dir.path().join("README.md"), README).unwrap();
    fs::write(dir.path().join("template.hbs"), UNKNOWN_LANG).unwrap();
    dir
}

fn session(dir: &TempDir, compress: bool) -> Code2PromptSession {
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .compress(compress)
        .build()
        .unwrap();
    Code2PromptSession::new(config)
}

fn file_code(s: &Code2PromptSession, name: &str) -> String {
    s.data
        .files
        .as_ref()
        .unwrap()
        .iter()
        .find(|f| f.path == name)
        .unwrap_or_else(|| panic!("{name} not in loaded files"))
        .code
        .clone()
}

#[cfg(feature = "entity-map")]
mod signatures {
    use super::*;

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
}

#[cfg(feature = "entity-map")]
mod fallback {
    use super::*;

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
}

#[cfg(feature = "entity-map")]
mod formatting {
    use super::*;
    use code2prompt_core::tokenizer::{TokenizerType, count_tokens};

    #[test]
    fn line_numbers_keep_original_source_lines() {
        let dir = project();
        let config = Code2PromptConfig::builder()
            .path(dir.path().to_path_buf())
            .compress(true)
            .line_numbers(true)
            .build()
            .unwrap();
        let mut s = Code2PromptSession::new(config);
        s.load_codebase().unwrap();
        let code = file_code(&s, "calc.py");
        assert!(code.contains("   3 | class Calculator:"), "{code}");
        assert!(code.contains("   6 |     def add(self, a, b):"), "{code}");
        // Lines 4 and 7 are elided bodies: the compressed file must not show them.
        assert!(!code.contains("rate = 3"), "{code}");
        assert!(!code.contains("return a + b"), "{code}");
    }

    #[test]
    fn token_counts_describe_the_compressed_text() {
        let dir = project();
        let mut plain = session(&dir, false);
        plain.load_codebase().unwrap();
        let mut compressed = session(&dir, true);
        compressed.load_codebase().unwrap();

        let tok = TokenizerType::default();
        for f in compressed.data.files.as_ref().unwrap().iter() {
            assert_eq!(f.token_count, count_tokens(&f.code, &tok), "{}", f.path);
        }
        let sum = |s: &Code2PromptSession| -> usize {
            s.data
                .files
                .as_ref()
                .unwrap()
                .iter()
                .map(|f| f.token_count)
                .sum()
        };
        let (full, cut) = (sum(&plain), sum(&compressed));
        assert!(cut < full, "compressed {cut} should be below full {full}");
    }
}

#[cfg(feature = "entity-map")]
mod output {
    use super::*;
    use code2prompt_core::template::OutputFormat;

    #[test]
    fn every_output_format_carries_the_compressed_text() {
        for format in [
            OutputFormat::Markdown,
            OutputFormat::Xml,
            OutputFormat::Json,
        ] {
            let dir = project();
            let config = Code2PromptConfig::builder()
                .path(dir.path().to_path_buf())
                .compress(true)
                .output_format(format)
                .build()
                .unwrap();
            let mut s = Code2PromptSession::new(config);
            let out = s.generate_prompt().unwrap();
            assert!(out.prompt.contains("def add(self, a, b):"), "{format:?}");
            assert!(
                !out.prompt.contains("return a + b"),
                "{format:?} leaked body"
            );
        }
    }

    #[test]
    fn omits_unrequested_code_map() {
        let dir = project();
        let config = Code2PromptConfig::builder()
            .path(dir.path().to_path_buf())
            .compress(true)
            .build()
            .unwrap();
        let mut s = Code2PromptSession::new(config);
        let out = s.generate_prompt().unwrap();
        assert!(!out.prompt.contains("Code Map:"), "{}", out.prompt);
    }
}

mod configuration {
    use super::*;
    #[cfg(not(feature = "entity-map"))]
    #[test]
    fn requires_entity_map_build() {
        let dir = project();
        let mut s = session(&dir, true);
        let err = s.load_codebase().unwrap_err().to_string();
        assert!(
            err.contains("entity-map"),
            "error should name the feature: {err}"
        );
    }

    #[test]
    fn disabled_keeps_original_source() {
        let dir = project();
        let mut s = session(&dir, false);
        s.load_codebase().unwrap();
        let code = file_code(&s, "calc.py");
        assert!(code.contains("return a + b"), "{code}");
    }
}

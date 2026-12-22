use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::session::Code2PromptSession;
use std::fs;
use tempfile::TempDir;

const CALC_PY: &str = "import os\n\nclass Calculator:\n    rate = 3\n\n    def add(self, a, b):\n        return a + b\n\n    def scale(self, x):\n        return x * self.rate\n\ndef main():\n    print(Calculator().add(1, 2))\n";
const LIB_RS: &str = "use std::fmt;\n\npub struct Cache {\n    size: usize,\n}\n\nimpl Cache {\n    pub fn new(size: usize) -> Self {\n        Cache { size }\n    }\n}\n";
const APP_TS: &str = "import { x } from \"./x\";\n\nexport class Service {\n  run(input: string): void {\n    console.log(input);\n  }\n}\n\nexport function build(opts: object) {\n  return new Service();\n}\n";
const README: &str = "# Title\n\nSome prose that is not code.\n";
const UNKNOWN_LANG: &str = "{{#if code}}\n  kept body text\n{{/if}}\n";

pub(super) fn project() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("calc.py"), CALC_PY).unwrap();
    fs::write(dir.path().join("lib.rs"), LIB_RS).unwrap();
    fs::write(dir.path().join("app.ts"), APP_TS).unwrap();
    fs::write(dir.path().join("README.md"), README).unwrap();
    fs::write(dir.path().join("template.hbs"), UNKNOWN_LANG).unwrap();
    dir
}

pub(super) fn session(dir: &TempDir, compress: bool) -> Code2PromptSession {
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .compress(compress)
        .build()
        .unwrap();
    Code2PromptSession::new(config)
}

pub(super) fn file_code<'a>(s: &'a Code2PromptSession, name: &str) -> &'a str {
    &s.data
        .files
        .as_ref()
        .unwrap()
        .iter()
        .find(|f| f.path == name)
        .unwrap_or_else(|| panic!("{name} not in loaded files"))
        .code
}

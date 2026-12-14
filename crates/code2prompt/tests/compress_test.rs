//! CLI behaviour of `--compress`.

mod common;

use common::*;
use std::fs;

const CALC_PY: &str = "class Calc:\n    def add(self, a, b):\n        return a + b\n";

#[test]
#[cfg(not(feature = "entity-map"))]
fn compress_fails_loudly_without_entity_map_feature() {
    use predicates::str::contains;
    let env = BasicTestEnv::new();
    fs::write(env.dir.path().join("calc.py"), CALC_PY).unwrap();

    env.command()
        .arg("--compress")
        .assert()
        .failure()
        .stderr(contains(
            "needs code2prompt built with the `entity-map` feature",
        ));
}

#[test]
#[cfg(feature = "entity-map")]
fn compress_prints_signatures_instead_of_bodies() {
    let env = BasicTestEnv::new();
    fs::write(env.dir.path().join("calc.py"), CALC_PY).unwrap();

    env.command().arg("--compress").assert().success();

    let output = env.read_output();
    assert!(output.contains("    def add(self, a, b):"), "{output}");
    assert!(!output.contains("return a + b"), "body leaked: {output}");
}

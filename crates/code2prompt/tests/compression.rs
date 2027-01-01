//! CLI behaviour of `--compress` and `--entity-map`.

mod common;

mod flag {
    use super::common::BasicTestEnv;
    use std::fs;

    const CALC_PY: &str = "class Calc:\n    def add(self, a, b):\n        return a + b\n";

    #[test]
    #[cfg(not(feature = "entity-map"))]
    fn reports_missing_feature() {
        use predicates::str::contains;
        let env = BasicTestEnv::new();
        fs::write(env.dir.path().join("calc.py"), CALC_PY).unwrap();

        for flag in ["--compress", "--entity-map"] {
            env.command().arg(flag).assert().failure().stderr(contains(
                "needs code2prompt built with the `entity-map` feature",
            ));
        }
    }

    #[test]
    #[cfg(feature = "entity-map")]
    fn prints_signatures_instead_of_bodies() {
        let env = BasicTestEnv::new();
        fs::write(env.dir.path().join("calc.py"), CALC_PY).unwrap();

        env.command().arg("--compress").assert().success();

        let output = env.read_output();
        assert!(output.contains("    def add(self, a, b):"), "{output}");
        assert!(!output.contains("return a + b"), "body leaked: {output}");
    }
}

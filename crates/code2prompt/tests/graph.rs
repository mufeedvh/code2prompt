//! Graph subcommand behavior through the compiled CLI.

mod common;

use assert_cmd::Command;
use common::{GitTestEnv, create_temp_file};
use predicates::str::contains;
use rstest::rstest;

fn project() -> GitTestEnv {
    let env = GitTestEnv::new();
    create_temp_file(
        env.dir.path(),
        "app.py",
        "from util import leaf\ndef start():\n    middle()\ndef middle():\n    leaf()",
    );
    create_temp_file(env.dir.path(), "util.py", "def leaf(): pass");
    env
}

fn graph(env: &GitTestEnv, kind: &str) -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(env.dir.path())
        .env("HOME", env.home.path())
        .env("USERPROFILE", env.home.path())
        .env("XDG_CONFIG_HOME", env.home.path())
        .env("APPDATA", env.home.path())
        .env("GIT_CONFIG_GLOBAL", env.home.path().join("gitconfig"))
        .args(["graph", kind]);
    cmd
}

#[rstest]
#[case(&["--depth","2"], "--entry")]
#[case(&["--limit","2"], "--entry")]
#[case(&["--reverse"], "--entry")]
#[case(&["--entry","middle","--both","--reverse"], "--both")]
#[case(&["--entry","middle","--limit","0"], "--limit")]
#[case(&["--format","xml"], "--format")]
fn rejects_invalid_queries(#[case] args: &[&str], #[case] message: &str) {
    let env = project();
    graph(&env, "calls")
        .arg(".")
        .args(args)
        .assert()
        .failure()
        .stdout("")
        .stderr(contains(message));
}

#[cfg(not(feature = "entity-map"))]
#[test]
fn explains_how_to_enable_graphs() {
    let env = project();
    graph(&env, "calls")
        .args([".", "--entry", "start"])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("--features entity-map"));
}

#[cfg(feature = "entity-map")]
mod enabled {
    use super::*;
    use predicates::prelude::PredicateBooleanExt;
    use serde_json::Value;
    use std::fs;

    #[test]
    fn default_mermaid_includes_all_imports() {
        let env = project();
        graph(&env, "imports")
            .arg(".")
            .assert()
            .success()
            .stdout("flowchart TD\n    n0[\"app.py\"]\n    n1[\"util.py\"]\n    n0 --> n1\n")
            .stderr(contains("nodes=2, edges=1"));
    }

    #[rstest]
    #[case(false)]
    #[case(true)]
    fn explicit_stdout_keeps_diagnostics_out_of_json(#[case] quiet: bool) {
        let env = project();
        let mut cmd = graph(&env, "calls");
        cmd.args([
            ".",
            "--entry",
            "leaf",
            "--dfs",
            "--reverse",
            "--limit",
            "2",
            "--format",
            "json",
            "--output-file",
            "-",
        ]);
        if quiet {
            cmd.arg("--quiet");
        }
        let output = cmd.assert().success();
        let json: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
        assert_eq!(json["nodes"][0]["name"], "leaf");
        assert_eq!(json["nodes"][1]["name"], "middle");
        assert_eq!(json["edges"][0]["to"], json["entry"]);
        assert_eq!(json["stats"]["truncated"], true);
        if quiet {
            output.stderr("");
        } else {
            output.stderr(contains("truncated"));
        }
    }

    #[test]
    fn dfs_visits_a_branch_before_siblings_within_the_budget() {
        let env = project();
        create_temp_file(
            env.dir.path(),
            "branch.rs",
            "fn root(){a();b();}\nfn a(){c();}\nfn b(){}\nfn c(){}",
        );
        for (extra, expected) in [(None, "b"), (Some("--dfs"), "c")] {
            let output = graph(&env, "calls")
                .args([".", "--entry", "root", "--limit", "3", "--format", "json"])
                .args(extra)
                .assert()
                .success();
            let json: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
            assert_eq!(json["nodes"][2]["name"], expected);
        }
    }

    #[test]
    fn both_directions_and_depth_are_applied() {
        let env = project();
        let output = graph(&env, "calls")
            .args([
                ".", "--entry", "middle", "--both", "--depth", "1", "--format", "json",
            ])
            .assert()
            .success();
        let json: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
        assert_eq!(json["stats"]["returned_nodes"], 3);
        assert_eq!(json["stats"]["returned_edges"], 2);
        graph(&env, "calls")
            .args([".", "--entry", "middle", "--both", "--depth", "0"])
            .assert()
            .success()
            .stdout("flowchart TD\n    n0[\"middle\"]\n");
    }

    #[rstest]
    #[case("-o")]
    #[case("-O")]
    fn writes_only_to_file(#[case] flag: &str) {
        let env = project();
        graph(&env, "imports")
            .args([
                ".",
                "--entry",
                "util.py",
                "--reverse",
                flag,
                "out/graph.mmd",
                "-q",
            ])
            .assert()
            .success()
            .stdout("")
            .stderr("");
        let data = fs::read_to_string(env.dir.path().join("out/graph.mmd")).unwrap();
        assert!(data.contains("n1 --> n0"), "{data}");
    }

    #[test]
    fn config_supplies_selection_but_does_not_route_graphs_to_clipboard() {
        let env = project();
        create_temp_file(env.dir.path(), "sub/one.py", "def inside(): pass");
        create_temp_file(
            env.dir.path(),
            ".c2pconfig",
            r#"
path = "sub"
default_output = "clipboard"
include_patterns = ["one.py"]
exclude_patterns = ["util.py"]
"#,
        );
        graph(&env, "imports")
            .arg("-q")
            .assert()
            .success()
            .stdout("flowchart TD\n    n0[\"one.py\"]\n");
        graph(&env, "imports")
            .args([".", "--include", "util.py"])
            .assert()
            .success()
            .stdout("flowchart TD\n    n0[\"util.py\"]\n");
        graph(&env, "imports")
            .args([".", "--exclude", "sub/**"])
            .assert()
            .success()
            .stdout(contains("app.py"))
            .stdout(contains("util.py"));
    }

    #[test]
    fn hidden_and_ignored_files_are_opt_in() {
        let env = project();
        create_temp_file(env.dir.path(), ".gitignore", "skip.py");
        create_temp_file(env.dir.path(), "skip.py", "def skipped(): pass");
        create_temp_file(env.dir.path(), ".secret.py", "def hidden(): pass");
        graph(&env, "calls")
            .args([".", "-q"])
            .assert()
            .success()
            .stdout(contains("skipped").not())
            .stdout(contains("hidden").not());
        graph(&env, "calls")
            .args([".", "--hidden", "--no-ignore"])
            .assert()
            .success()
            .stdout(contains("skipped"))
            .stdout(contains("hidden"));
    }

    #[test]
    fn failed_queries_leave_existing_files_intact() {
        let env = project();
        create_temp_file(env.dir.path(), "other.py", "def leaf(): pass");
        let file = create_temp_file(env.dir.path(), "out.mmd", "existing");
        for (name, message) in [
            ("leaf", "Ambiguous graph entry"),
            ("unknown", "Unknown graph entry"),
        ] {
            graph(&env, "calls")
                .args([".", "--entry", name, "-o", "out.mmd", "-q"])
                .assert()
                .failure()
                .stdout("")
                .stderr(contains(message));
            assert_eq!(fs::read_to_string(&file).unwrap(), "existing\n");
        }
    }
}

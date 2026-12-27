use super::*;
use code2prompt_core::{Code2PromptConfig, Code2PromptSession, graph::GraphError};
use rstest::rstest;

#[rstest]
#[case(
    "src/main.rs",
    "mod util;\nuse crate::util::run;\nfn main(){run();run();}",
    "src/util.rs",
    "pub fn run(){}"
)]
#[case(
    "app.py",
    "from util import run\ndef main():\n    run()\n    run()",
    "util.py",
    "def run(): pass"
)]
#[case(
    "app.ts",
    "import {run} from './util';\nfunction main(){run();run();}",
    "util.ts",
    "export function run(){}"
)]
fn internal_dependencies(
    #[case] source: &str,
    #[case] body: &str,
    #[case] target: &str,
    #[case] helper: &str,
) {
    let analysis = analyze(&[(source, body), (target, helper)]);
    assert_eq!(edges(&analysis.calls().graph()), [("main", "run")]);
    assert_eq!(edges(&analysis.imports().graph()), [(source, target)]);
    let reverse = analysis
        .imports()
        .from(target)
        .unwrap()
        .reverse()
        .subgraph()
        .unwrap();
    assert_eq!(names(&reverse), [target, source]);
    assert_eq!(edges(&reverse), [(source, target)]);
}

#[test]
fn imports_dont_require_a_call() {
    let analysis = analyze(&[
        ("src/lib.rs", "mod api;\nmod util;"),
        (
            "src/api.rs",
            "use crate::util::{first, second};\nuse std::io;",
        ),
        ("src/util.rs", "pub fn first(){}\npub fn second(){}"),
        (
            "main.ts",
            "// import {foo} from './ignored';\nimport './setup';",
        ),
        ("ignored.ts", "export function foo(){}"),
        ("setup.ts", "export const setup = 1;"),
        ("app.py", "import util\nimport os"),
        ("util.py", "def unused(): pass"),
    ]);
    assert_eq!(
        edges(&analysis.imports().graph()),
        [
            ("app.py", "util.py"),
            ("main.ts", "setup.ts"),
            ("src/api.rs", "src/util.rs"),
            ("src/lib.rs", "src/api.rs"),
            ("src/lib.rs", "src/util.rs"),
        ]
    );
    assert_eq!(analysis.calls().graph().edge_count(), 0);
}

#[test]
fn references_and_isolated_functions_are_not_calls() {
    let analysis = analyze(&[(
        "lib.rs",
        "fn root(){let _f = leaf;}\nfn leaf(){}\nfn isolated(){}",
    )]);
    let graph = analysis.calls().graph();
    assert_eq!(graph.node_count(), 3);
    assert_eq!(graph.edge_count(), 0);
    assert!(matches!(
        analysis.calls().from("missing"),
        Err(GraphError::EntryNotFound { .. })
    ));
}

#[test]
fn ambiguous_entries_return_reusable_ids() {
    let analysis = analyze(&[
        (
            "db.rs",
            "struct A;\nimpl A {fn open(){}}\nstruct B;\nimpl B {fn open(){}}",
        ),
        ("net.rs", "fn open(){}"),
    ]);
    let calls = analysis.calls();
    let Err(GraphError::AmbiguousEntry { candidates, .. }) = calls.from("open") else {
        panic!("expected ambiguous name")
    };
    assert_eq!(candidates.len(), 3);
    assert!(candidates.is_sorted());
    for id in candidates {
        assert_eq!(
            calls.from(&id).unwrap().subgraph().unwrap().nodes()[0].id,
            id
        );
    }
    for selector in ["A::open", "db.rs::A::open"] {
        let graph = calls.from(selector).unwrap().subgraph().unwrap();
        assert_eq!(graph.nodes()[0].parent, Some("A"));
    }
    assert_eq!(
        calls
            .from("net.rs::open")
            .unwrap()
            .subgraph()
            .unwrap()
            .nodes()[0]
            .path,
        "net.rs"
    );
}

#[test]
fn session_reuses_selection_without_loading_a_prompt() {
    let dir = fixture(&[
        ("src/main.rs", "mod ignored;\nfn main(){ignored::skip();}"),
        ("src/ignored.rs", "pub fn skip(){}"),
        ("src/other.rs", "fn other(){}"),
        (".hidden.rs", "fn hidden(){}"),
    ]);
    let config = Code2PromptConfig::builder()
        .path(dir.path())
        .exclude_patterns(vec!["**/ignored.rs".to_string()])
        .full_directory_tree(true)
        .build()
        .unwrap();
    let mut session = Code2PromptSession::new(config);
    session.deselect_file("src/other.rs".into());
    let analysis = session.analyze_graph().unwrap();
    assert_eq!(names(&analysis.imports().graph()), ["src/main.rs"]);
    assert_eq!(names(&analysis.calls().graph()), ["main"]);
    assert!(session.data.files.is_none());
}

#[test]
fn empty_unknown_and_malformed_sources() {
    for graph in [
        analyze(&[]),
        analyze(&[("data.unknown_ext", "fn nope() {}")]),
    ] {
        assert!(graph.calls().graph().is_empty());
        assert!(graph.imports().graph().is_empty());
    }
    let graph = analyze(&[
        ("broken.rs", "fn incomplete("),
        ("valid.rs", "fn valid() {}"),
    ]);
    assert!(graph.calls().from("valid").is_ok());
}

#[test]
fn invalid_inputs_are_reported() {
    let dir = fixture(&[]);
    for path in ["missing.rs", "../outside.rs"] {
        assert!(SemanticGraph::build(dir.path(), &[path.into()]).is_err());
    }
}

#[test]
fn external_package_names_do_not_select_unrelated_local_files() {
    let graph = analyze(&[
        (
            "app.ts",
            "import { createElement } from 'react';\nexport {run} from './util';",
        ),
        ("other/react.ts", "export function createElement() {}"),
        ("util.ts", "export function run() {}"),
    ]);
    assert_eq!(edges(&graph.imports().graph()), [("app.ts", "util.ts")]);
}

#[test]
fn conditional_targets_are_not_direct_calls() {
    let analysis = analyze(&[(
        "lib.rs",
        r#"
#[cfg(feature = "fast")]
fn run() {}
#[cfg(not(feature = "fast"))]
fn run() {}
fn start() { run(); direct(); }
fn direct() {}
"#,
    )]);
    let calls = analysis.calls();
    assert_eq!(calls.graph().node_count(), 4);
    assert_eq!(edges(&calls.graph()), [("start", "direct")]);
    assert!(matches!(
        calls.from("run"),
        Err(GraphError::AmbiguousEntry { .. })
    ));
}

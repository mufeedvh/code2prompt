use super::*;

#[test]
fn reproducible_exports_with_qualified_labels() {
    let files = [("mód ule/a.rs", "fn open(){}"), ("b.rs", "fn open(){}")];
    let first = analyze(&files);
    let second = analyze(&[files[1], files[0], files[1]]);
    let graph = first.calls().graph();
    let json = serde_json::to_value(&graph).unwrap();
    assert_eq!(json["kind"], "calls");
    assert_eq!(json["stats"]["visited_nodes"], 2);
    assert_eq!(json["nodes"][0]["start_line"], 1);
    assert_eq!(
        serde_json::to_string(&graph).unwrap(),
        serde_json::to_string(&second.calls().graph()).unwrap()
    );
    assert_eq!(
        graph.to_mermaid(),
        "flowchart TD\n    n0[\"b.rs:1 open\"]\n    n1[\"mód ule/a.rs:1 open\"]\n"
    );
    assert_eq!(analyze(&[]).calls().graph().to_mermaid(), "flowchart TD\n");
}

#[cfg(unix)]
#[test]
fn paths_are_escaped() {
    let analysis = analyze(&[("a\"<&#%.rs", "fn run() {}")]);
    assert_eq!(
        analysis.imports().graph().to_mermaid(),
        "flowchart TD\n    n0[\"a#34;#60;#38;#35;#37;.rs\"]\n"
    );
}

#[test]
fn reverse_export_keeps_the_caller_as_source() {
    let analysis = analyze(&[("lib.rs", "fn caller(){target();}\nfn target(){}")]);
    let result = analysis
        .calls()
        .from("target")
        .unwrap()
        .reverse()
        .subgraph()
        .unwrap();
    let json = serde_json::to_value(&result).unwrap();
    assert_eq!(json["entry"], json["nodes"][0]["id"]);
    assert_eq!(json["edges"][0]["from"], json["nodes"][1]["id"]);
    assert_eq!(json["edges"][0]["to"], json["entry"]);
    assert_eq!(json["stats"]["returned_edges"], 1);
    assert_eq!(
        result.to_mermaid(),
        "flowchart TD\n    n0[\"target\"]\n    n1[\"caller\"]\n    n1 --> n0\n"
    );
}

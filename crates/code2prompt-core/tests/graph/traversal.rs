use super::*;
use code2prompt_core::graph::GraphError;

fn branches() -> SemanticGraph {
    analyze(&[(
        "lib.rs",
        "fn a(){b();c();}\nfn b(){d();}\nfn c(){d();}\nfn d(){e();}\nfn e(){b();}\nfn isolated(){}",
    )])
}

#[test]
fn limits_follow_discovery_order() {
    let analysis = branches();
    let query = analysis.calls().from("a").unwrap();
    let bfs = query.bfs().limit(3).subgraph().unwrap();
    let dfs = query.dfs().limit(3).subgraph().unwrap();
    assert_eq!(names(&bfs), ["a", "b", "c"]);
    assert_eq!(names(&dfs), ["a", "b", "d"]);
    assert_eq!(bfs.stats.max_depth_reached, Some(1));
    assert_eq!(dfs.stats.max_depth_reached, Some(2));
    assert!(bfs.stats.truncated && dfs.stats.truncated);
    assert!(!query.limit(5).subgraph().unwrap().stats.truncated);
    assert_eq!(
        query.limit(0).subgraph().unwrap_err(),
        GraphError::ZeroLimit
    );
    assert_eq!(analysis.calls().graph().node_count(), 6);
}

#[test]
fn induced_subgraph_preserves_cycles_and_orientation() {
    let analysis = branches();
    let query = analysis.calls().from("d").unwrap();
    let forward = query.forward().subgraph().unwrap();
    assert_eq!(edges(&forward), [("b", "d"), ("d", "e"), ("e", "b")]);
    assert_eq!(
        edges(&query.reverse().depth(1).subgraph().unwrap()),
        [("b", "d"), ("c", "d")]
    );
    assert_eq!(
        edges(&query.both().depth(1).subgraph().unwrap()),
        [("b", "d"), ("c", "d"), ("d", "e"), ("e", "b")]
    );
    let upstream = query.reverse().dfs().subgraph().unwrap();
    assert_eq!(upstream.node_count(), 5);
    assert_eq!(upstream.edge_count(), 6);
    assert!(!upstream.stats.truncated);
}

#[test]
fn zero_depth_preserves_self_calls() {
    let analysis = analyze(&[(
        "rec.py",
        "def rec():\n    rec()\n    done()\ndef done(): pass",
    )]);
    let graph = analysis
        .calls()
        .from("rec")
        .unwrap()
        .depth(0)
        .subgraph()
        .unwrap();
    assert_eq!(names(&graph), ["rec"]);
    assert_eq!(edges(&graph), [("rec", "rec")]);
    assert!(graph.stats.truncated);
}

#[test]
fn dfs_reopens_shortcuts_at_depth_boundary() {
    let analysis = analyze(&[(
        "lib.rs",
        "fn a(){b();d();}\nfn b(){c();}\nfn c(){d();}\nfn d(){e();}\nfn e(){}",
    )]);
    let query = analysis.calls().from("a").unwrap().depth(3);
    for q in [query.bfs(), query.dfs()] {
        let result = q.subgraph().unwrap();
        assert_eq!(result.node_count(), 5);
        assert!(!result.stats.truncated);
    }
}

#[test]
fn deep_cycle_uses_an_iterative_stack() {
    let n = 20_000;
    let source: String = (0..n)
        .map(|i| format!("fn f{i}() {{ f{}(); }}\n", (i + 1) % n))
        .collect();
    let analysis = analyze(&[("cycle.rs", &source)]);
    let result = analysis
        .calls()
        .from("f0")
        .unwrap()
        .reverse()
        .dfs()
        .subgraph()
        .unwrap();
    assert_eq!(result.node_count(), n);
    assert_eq!(result.edge_count(), n);
    assert_eq!(result.stats.max_depth_reached, Some(n - 1));
    assert!(!result.stats.truncated);
}

#[test]
fn bounded_dfs_and_bfs_agree_on_reachable_nodes() {
    let source: String = (0..100)
        .map(|i| {
            format!(
                "fn f{i}() {{ f{}(); f{}(); f{}(); }}\n",
                (i + 1) % 100,
                (i * 3 + 7) % 100,
                (i + 17) % 100
            )
        })
        .collect();
    let analysis = analyze(&[("network.rs", &source)]);
    let query = analysis.calls().from("f0").unwrap();
    for direction in [query.forward(), query.reverse(), query.both()] {
        for depth in 0..12 {
            let reachable = |graph: Subgraph<'_>| {
                let mut ids: Vec<_> = graph
                    .nodes()
                    .iter()
                    .map(|node| node.id.to_owned())
                    .collect();
                ids.sort_unstable();
                (ids, graph.stats.truncated)
            };
            let bounded = direction.depth(depth);
            assert_eq!(
                reachable(bounded.bfs().subgraph().unwrap()),
                reachable(bounded.dfs().subgraph().unwrap())
            );
        }
    }
}

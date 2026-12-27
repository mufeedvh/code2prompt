use super::{GraphView, Index, Subgraph};
use std::{
    collections::{HashMap, VecDeque},
    fmt,
};

/// Failure to resolve a query against a snapshot.
#[derive(Debug, PartialEq, Eq)]
pub enum GraphError {
    EntryNotFound {
        entry: String,
    },
    AmbiguousEntry {
        entry: String,
        candidates: Vec<String>,
    },
    ZeroLimit,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntryNotFound { entry } => write!(f, "Unknown graph entry '{entry}'"),
            Self::AmbiguousEntry { entry, candidates } => write!(
                f,
                "Ambiguous graph entry '{entry}', choose from {}",
                candidates.join(", ")
            ),
            Self::ZeroLimit => f.write_str("The node limit must include at least the entry"),
        }
    }
}

impl std::error::Error for GraphError {}

impl<'a> GraphView<'a> {
    /// Start at a node ID, relative file path or function name. Qualify a
    /// function with its parent, file, or both, e.g. `src/db.rs::Db::open`.
    /// Ambiguity returns candidate IDs that can be passed back unchanged.
    pub fn from(self, entry: &str) -> Result<GraphQuery<'a>, GraphError> {
        let start = if let Some(i) = self.index.lookup(entry) {
            i
        } else {
            let (prefix, name) = entry
                .rsplit_once("::")
                .map_or((None, entry), |(p, n)| (Some(p), n));
            let matches: Vec<_> = self
                .index
                .names
                .get(name)
                .into_iter()
                .flatten()
                .copied()
                .filter(|&i| {
                    let node = self.node(i);
                    prefix.is_none_or(|p| {
                        p == node.path
                            || node.parent.is_some_and(|parent| {
                                p == parent
                                    || p.strip_prefix(node.path).and_then(|s| s.strip_prefix("::"))
                                        == Some(parent)
                            })
                    })
                })
                .collect();
            match matches.as_slice() {
                [i] => *i,
                [] => {
                    return Err(GraphError::EntryNotFound {
                        entry: entry.into(),
                    });
                }
                _ => {
                    return Err(GraphError::AmbiguousEntry {
                        entry: entry.into(),
                        candidates: matches.iter().map(|&i| self.index.ids[i].clone()).collect(),
                    });
                }
            }
        };
        Ok(GraphQuery {
            view: self,
            start,
            direction: Direction::Forward,
            traversal: Traversal::Bfs,
            depth: None,
            limit: None,
        })
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Forward,
    Reverse,
    Both,
}

#[derive(Clone, Copy)]
enum Traversal {
    Bfs,
    Dfs,
}

/// Lazy traversal. Defaults to forward breadth-first search without limits.
#[derive(Clone, Copy)]
pub struct GraphQuery<'a> {
    view: GraphView<'a>,
    start: usize,
    direction: Direction,
    traversal: Traversal,
    depth: Option<usize>,
    limit: Option<usize>,
}

impl<'a> GraphQuery<'a> {
    /// Follow outgoing relations.
    pub fn forward(mut self) -> Self {
        self.direction = Direction::Forward;
        self
    }

    /// Follow incoming relations, preserving original edge orientation in the result.
    pub fn reverse(mut self) -> Self {
        self.direction = Direction::Reverse;
        self
    }

    /// Follow both directions at every step.
    pub fn both(mut self) -> Self {
        self.direction = Direction::Both;
        self
    }

    /// Visit nearby nodes first.
    pub fn bfs(mut self) -> Self {
        self.traversal = Traversal::Bfs;
        self
    }

    /// Explore each branch before its siblings.
    pub fn dfs(mut self) -> Self {
        self.traversal = Traversal::Dfs;
        self
    }

    /// Restrict reachability to at most this many hops. Zero keeps just the entry.
    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = Some(depth);
        self
    }

    /// Bound the number of distinct nodes, including the entry.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Collect the induced subgraph in discovery order. A zero node budget is invalid.
    pub fn subgraph(self) -> Result<Subgraph<'a>, GraphError> {
        if self.limit == Some(0) {
            return Err(GraphError::ZeroLimit);
        }
        let (order, max_depth, truncated) = self.view.index.walk(
            self.start,
            self.direction,
            self.traversal,
            self.depth,
            self.limit,
        );
        Ok(self
            .view
            .result(order, Some(self.start), Some(max_depth), truncated))
    }
}

impl Index {
    fn neighbors(&self, i: usize, direction: Direction) -> impl Iterator<Item = usize> + '_ {
        let outgoing = self.outgoing[i].as_slice();
        let incoming = self.incoming[i].as_slice();
        let (first, second) = match direction {
            Direction::Forward => (outgoing, &[][..]),
            Direction::Reverse => (incoming, &[][..]),
            Direction::Both => (outgoing, incoming),
        };
        first.iter().chain(second).copied()
    }

    fn walk(
        &self,
        start: usize,
        direction: Direction,
        traversal: Traversal,
        depth: Option<usize>,
        limit: Option<usize>,
    ) -> (Vec<usize>, usize, bool) {
        let mut order = vec![start];
        let mut distances = HashMap::from([(start, 0)]);
        let mut max_depth = 0;
        // Queue neighbor iterators so a small budget never enqueues an entire
        // high-degree neighborhood. DFS suspends the current iterator at the front.
        let mut pending = VecDeque::new();
        if depth != Some(0) {
            pending.push_back((self.neighbors(start, direction), 1));
        }
        while let Some((neighbors, d)) = pending.front_mut() {
            let d = *d;
            let Some(i) = neighbors.next() else {
                pending.pop_front();
                continue;
            };
            if let Some(&previous) = distances.get(&i) {
                // A shorter route found later by DFS can reopen a depth-limited branch.
                if depth.is_none() || previous <= d {
                    continue;
                }
            } else {
                if limit == Some(order.len()) {
                    return (order, max_depth, true);
                }
                order.push(i);
                max_depth = max_depth.max(d);
            }
            distances.insert(i, d);
            if depth == Some(d) {
                continue;
            }
            let next = (self.neighbors(i, direction), d + 1);
            match traversal {
                Traversal::Bfs => pending.push_back(next),
                Traversal::Dfs => pending.push_front(next),
            }
        }
        let truncated = depth.is_some_and(|max| {
            distances.iter().any(|(&i, &d)| {
                d == max
                    && self
                        .neighbors(i, direction)
                        .any(|j| !distances.contains_key(&j))
            })
        });
        (order, max_depth, truncated)
    }
}

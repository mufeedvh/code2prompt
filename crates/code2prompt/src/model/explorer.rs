//! Shared graph snapshot, navigation and export settings.

use super::{Cmd, Component, Model, Tab};
use anyhow::{Context, Result, ensure};
use code2prompt_core::{
    Code2PromptSession,
    graph::{GraphView, SemanticGraph},
};
use std::{collections::HashMap, fmt, sync::Arc};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Project,
    Selected,
    Focus,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum Direction {
    #[default]
    Both,
    Forward,
    Reverse,
}

#[derive(Clone, Debug)]
pub struct GraphOptions {
    pub enabled: bool,
    pub scope: Scope,
    pub direction: Direction,
    pub depth: usize,
    pub limit: usize,
    pub dfs: bool,
    pub json: bool,
}

impl Default for GraphOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            scope: Scope::Project,
            direction: Direction::Both,
            depth: 1,
            limit: 50,
            dfs: false,
            json: false,
        }
    }
}

impl GraphOptions {
    pub fn format(&self) -> &'static str {
        if self.json { "json" } else { "mermaid" }
    }

    pub fn render(&self, view: GraphView<'_>, focus: Option<&str>) -> Result<String> {
        let graph = match self.scope {
            Scope::Focus => {
                let query = view
                    .from(focus.context("Choose a graph entry in Selection first")?)?
                    .depth(self.depth)
                    .limit(self.limit);
                let query = match self.direction {
                    Direction::Forward => query.forward(),
                    Direction::Reverse => query.reverse(),
                    Direction::Both => query.both(),
                };
                if self.dfs { query.dfs() } else { query.bfs() }.subgraph()?
            }
            _ => view.graph(),
        };
        if self.json {
            Ok(serde_json::to_string_pretty(&graph)?)
        } else {
            Ok(graph.to_mermaid())
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub path: String,
    pub label: String,
    pub line: Option<usize>,
    search: String,
    incoming: Vec<usize>,
    outgoing: Vec<usize>,
}

fn catalog(view: GraphView<'_>) -> Vec<Node> {
    let graph = view.graph();
    let mut nodes: Vec<_> = graph
        .nodes()
        .iter()
        .map(|node| {
            let label = match node.parent {
                Some(parent) => format!("{parent}::{}", node.name),
                None => node.name.to_string(),
            };
            Node {
                id: node.id.into(),
                incoming: Vec::new(),
                outgoing: Vec::new(),
                path: node.path.into(),
                line: node.start_line,
                search: format!("{} {}", label, node.path).to_lowercase(),
                label,
            }
        })
        .collect();
    nodes.sort_by(|a, b| a.label.cmp(&b.label));
    let indices: HashMap<_, _> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.clone(), i))
        .collect();
    for edge in graph.edges() {
        let from = indices[edge.from];
        let to = indices[edge.to];
        nodes[from].outgoing.push(to);
        nodes[to].incoming.push(from);
    }
    for node in &mut nodes {
        for ids in [&mut node.incoming, &mut node.outgoing] {
            ids.sort_unstable();
            ids.dedup();
        }
    }
    nodes
}

pub struct Snapshot {
    graph: SemanticGraph,
    pub nodes: [Vec<Node>; 2],
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("files", &self.nodes[0].len())
            .field("functions", &self.nodes[1].len())
            .finish()
    }
}

impl Snapshot {
    pub fn build(mut session: Code2PromptSession) -> Result<Arc<Self>> {
        session.clear_user_actions().set_deselected(false);
        let graph = session.analyze_graph()?;
        let nodes = [catalog(graph.imports()), catalog(graph.calls())];
        Ok(Arc::new(Self { graph, nodes }))
    }
}

fn view(graph: &SemanticGraph, kind: usize) -> GraphView<'_> {
    if kind == 0 {
        graph.imports()
    } else {
        graph.calls()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Browser {
    pub focus: Option<usize>,
    pub history: Vec<usize>,
    pub columns: [Arc<Vec<usize>>; 3],
    pub column: usize,
    pub cursor: usize,
    pub typing: bool,
    pub search: Option<String>,
    pub matches: Arc<Vec<usize>>,
}

impl Browser {
    pub fn current(&self) -> Option<usize> {
        let list = if self.search.is_some() {
            &self.matches
        } else {
            &self.columns[self.column]
        };
        list.get(self.cursor).copied()
    }

    pub(super) fn search(&mut self, nodes: &[Node], query: String) {
        let needle = query.to_lowercase();
        self.matches = Arc::new(
            nodes
                .iter()
                .enumerate()
                .filter_map(|(i, n)| n.search.contains(&needle).then_some(i))
                .collect(),
        );
        self.search = Some(query);
        self.cursor = 0;
    }

    fn open(&mut self, nodes: &[Node], i: usize) {
        let node = &nodes[i];
        self.columns = [
            Arc::new(node.incoming.clone()),
            Arc::new(vec![i]),
            Arc::new(node.outgoing.clone()),
        ];
        self.typing = false;
        self.search = None;
        self.focus = Some(i);
        self.column = 1;
        self.cursor = 0;
    }
}

#[derive(Default, Clone, Debug)]
pub struct Explorer {
    pub snapshot: Option<Arc<Snapshot>>,
    pub browsers: [Browser; 2],
    pub loading: bool,
    pub revision: usize,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub enum GraphAction {
    Search,
    Type(char),
    Delete,
    Cancel,
    Move(isize),
    Column(isize),
    Open,
    Back,
    Toggle,
    Reload,
    SwitchKind,
    Configure(char),
    Export(bool),
}

impl Model {
    pub fn graph_kind(&self) -> Option<usize> {
        match self.current_tab {
            Tab::Imports => Some(0),
            Tab::Calls => Some(1),
            Tab::Components => match self.composition.current() {
                Component::Imports => Some(0),
                Component::Calls => Some(1),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn ensure_graph(&mut self) -> Cmd {
        if self.explorer.loading || self.explorer.snapshot.is_some() {
            return Cmd::None;
        }
        self.explorer.loading = true;
        self.explorer.error = None;
        self.status_message = "Indexing eligible files…".into();
        Cmd::BuildGraph(self.explorer.revision)
    }

    pub fn invalidate_graph(&mut self) {
        self.explorer = Explorer {
            revision: self.explorer.revision + 1,
            ..Default::default()
        };
    }

    pub fn graph_action(&mut self, action: GraphAction) -> Cmd {
        match self.try_graph_action(action) {
            Ok(cmd) => cmd,
            Err(err) => {
                self.status_message = err.to_string();
                Cmd::None
            }
        }
    }

    fn try_graph_action(&mut self, action: GraphAction) -> Result<Cmd> {
        use GraphAction::*;
        let kind = self.graph_kind().context("Select a graph first")?;
        let options = &mut self.composition.graphs[kind];
        match action {
            Configure(c) => {
                match c {
                    'o' => {
                        options.scope = match options.scope {
                            Scope::Project => Scope::Selected,
                            Scope::Selected => Scope::Focus,
                            Scope::Focus => Scope::Project,
                        }
                    }
                    'd' => {
                        options.direction = match options.direction {
                            Direction::Both => Direction::Forward,
                            Direction::Forward => Direction::Reverse,
                            Direction::Reverse => Direction::Both,
                        }
                    }
                    '+' => options.depth = options.depth.saturating_add(1),
                    '-' => options.depth = options.depth.saturating_sub(1),
                    'b' => {
                        options.limit = match options.limit {
                            50 => 100,
                            100 => 250,
                            250 => 10,
                            _ => 50,
                        }
                    }
                    'w' => options.dfs = !options.dfs,
                    'f' => options.json = !options.json,
                    _ => return Ok(Cmd::None),
                }
                if !matches!(c, 'o' | 'f') {
                    options.scope = Scope::Focus;
                }
                if c == 'f' {
                    self.sync_managed();
                }
                return Ok(Cmd::None);
            }
            Export(copy) => {
                self.status_message = "Preparing graph…".into();
                return Ok(Cmd::ExportGraph { kind, copy });
            }
            Reload => {
                self.invalidate_graph();
                return Ok(self.ensure_graph());
            }
            _ => {}
        }
        let snapshot = self
            .explorer
            .snapshot
            .as_ref()
            .context("Graph unavailable · r to reload")?;
        let browser = &mut self.explorer.browsers[kind];
        let nodes = &snapshot.nodes[kind];
        let current = browser.current();
        match action {
            Search => {
                browser.typing = true;
                browser.search(nodes, String::new());
            }
            Type(c) => {
                let mut query = browser.search.take().unwrap_or_default();
                query.push(c);
                browser.search(nodes, query);
            }
            Delete => {
                let mut query = browser.search.take().unwrap_or_default();
                query.pop();
                browser.search(nodes, query);
            }
            Cancel => {
                browser.typing = false;
                if browser.focus.is_some() {
                    browser.search = None;
                    browser.cursor = 0;
                    browser.column = 1;
                } else {
                    browser.search(nodes, String::new());
                }
            }
            Move(delta) => {
                let len = if browser.search.is_some() {
                    browser.matches.len()
                } else {
                    browser.columns[browser.column].len()
                };
                browser.cursor = browser
                    .cursor
                    .saturating_add_signed(delta)
                    .min(len.saturating_sub(1));
            }
            Column(delta) => {
                if browser.search.is_some() {
                    return Ok(Cmd::None);
                }
                browser.column = browser.column.saturating_add_signed(delta).min(2);
                browser.cursor = 0;
            }
            Open => {
                let i = current.context("No matching node")?;
                if let Some(previous) = browser.focus
                    && previous != i
                {
                    browser.history.push(previous);
                }
                browser.open(nodes, i);
                options.scope = Scope::Focus;
            }
            Back => {
                if let Some(i) = browser.history.pop() {
                    browser.open(nodes, i);
                } else {
                    browser.search(nodes, String::new());
                }
            }
            Toggle => {
                let node = &nodes[current.context("Choose a node")?];
                let path = self.session.config.path.join(&node.path);
                let mut children = &mut self.file_tree_nodes;
                while let Some(dir) = children
                    .iter_mut()
                    .find(|n| n.is_directory && path.starts_with(&n.path))
                {
                    dir.load_children(&mut self.session)
                        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
                    children = &mut dir.children;
                }
                self.session.toggle_file_selection(node.path.clone().into());
                self.status_message = format!(
                    "{} {}",
                    if self.session.is_file_selected(node.path.as_ref()) {
                        "Selected"
                    } else {
                        "Deselected"
                    },
                    node.path
                );
            }
            SwitchKind => {
                let path = &nodes[current.context("Choose a node")?].path;
                let other = 1 - kind;
                let next = &mut self.explorer.browsers[other];
                if other == 0 {
                    let i = snapshot.nodes[0]
                        .iter()
                        .position(|n| &n.path == path)
                        .context("File unavailable")?;
                    if let Some(prev) = next.focus
                        && prev != i
                    {
                        next.history.push(prev);
                    }
                    next.open(&snapshot.nodes[0], i);
                    self.composition.graphs[0].scope = Scope::Focus;
                    self.current_tab = Tab::Imports;
                } else {
                    next.typing = false;
                    next.search = Some(path.clone());
                    next.matches = Arc::new(
                        snapshot.nodes[1]
                            .iter()
                            .enumerate()
                            .filter_map(|(i, n)| (&n.path == path).then_some(i))
                            .collect(),
                    );
                    next.cursor = 0;
                    self.current_tab = Tab::Calls;
                }
            }
            _ => unreachable!(),
        }
        self.pages[0] = self.current_tab;
        Ok(Cmd::None)
    }
}

impl Explorer {
    pub fn output(
        &mut self,
        session: &mut Code2PromptSession,
        kind: usize,
        options: &GraphOptions,
    ) -> Result<String> {
        if options.scope == Scope::Selected {
            return options.render(view(&session.analyze_graph()?, kind), None);
        }
        if self.snapshot.is_none() && options.scope == Scope::Project {
            self.snapshot = Some(Snapshot::build(session.clone())?);
        }
        let snapshot = self
            .snapshot
            .as_ref()
            .context("Open the graph in Selection first")?;
        let focus = self.browsers[kind]
            .focus
            .map(|i| snapshot.nodes[kind][i].id.as_str());
        ensure!(
            options.scope != Scope::Focus || focus.is_some(),
            "Choose an entry in Selection first"
        );
        options.render(view(&snapshot.graph, kind), focus)
    }
}

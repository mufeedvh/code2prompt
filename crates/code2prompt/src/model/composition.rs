//! Managed prompt sections and the independent custom Handlebars draft.

use super::{EditorState, Model};
use code2prompt_core::{session::Code2PromptSession, template::OutputFormat};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Mode,
    Tree,
    Files,
    Git,
    #[cfg(feature = "entity-map")]
    Entities,
    #[cfg(feature = "entity-map")]
    Imports,
    #[cfg(feature = "entity-map")]
    Calls,
}

impl Component {
    pub const ALL: &'static [Self] = &[
        Self::Mode,
        Self::Tree,
        Self::Files,
        #[cfg(feature = "entity-map")]
        Self::Entities,
        #[cfg(feature = "entity-map")]
        Self::Imports,
        #[cfg(feature = "entity-map")]
        Self::Calls,
        Self::Git,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mode => "Template mode",
            Self::Tree => "Directory tree",
            Self::Files => "File contents",
            Self::Git => "Git diff",
            #[cfg(feature = "entity-map")]
            Self::Entities => "Entity map",
            #[cfg(feature = "entity-map")]
            Self::Imports => "Import graph",
            #[cfg(feature = "entity-map")]
            Self::Calls => "Call graph",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Composition {
    pub cursor: usize,
    pub tree: bool,
    pub files: bool,
    pub custom: Option<EditorState>,
    #[cfg(feature = "entity-map")]
    pub graphs: [super::GraphOptions; 2],
}

impl Default for Composition {
    fn default() -> Self {
        Self {
            cursor: 0,
            tree: true,
            files: true,
            custom: None,
            #[cfg(feature = "entity-map")]
            graphs: Default::default(),
        }
    }
}

impl Composition {
    pub fn current(&self) -> Component {
        Component::ALL[self.cursor]
    }

    /// Each section is rendered independently for the token breakdown.
    pub fn sections(&self, session: &Code2PromptSession) -> Vec<(&'static str, &'static str)> {
        let xml = session.config.output_format != OutputFormat::Markdown;
        let mut sections = vec![(
            "Project",
            if xml {
                "<directory>{{absolute_code_path}}</directory>"
            } else {
                "Project Path: {{absolute_code_path}}"
            },
        )];
        if self.tree {
            sections.push((
                "Directory tree",
                if xml {
                    "<source-tree>\n{{source_tree}}\n</source-tree>"
                } else {
                    "Source Tree:\n\n```txt\n{{source_tree}}\n```"
                },
            ));
        }
        #[cfg(feature = "entity-map")]
        {
            for (options, label, markdown, tag) in [
                (
                    &self.graphs[0],
                    "Import graph",
                    if self.graphs[0].json {
                        "Import Graph:\n\n```json\n{{{import_graph}}}\n```"
                    } else {
                        "Import Graph:\n\n```mermaid\n{{{import_graph}}}\n```"
                    },
                    "<import-graph>{{{import_graph}}}</import-graph>",
                ),
                (
                    &self.graphs[1],
                    "Call graph",
                    if self.graphs[1].json {
                        "Call Graph:\n\n```json\n{{{call_graph}}}\n```"
                    } else {
                        "Call Graph:\n\n```mermaid\n{{{call_graph}}}\n```"
                    },
                    "<call-graph>{{{call_graph}}}</call-graph>",
                ),
            ] {
                if options.enabled {
                    sections.push((label, if xml { tag } else { markdown }));
                }
            }
            if session.config.entity_map {
                sections.push(("Entity map", if xml {
                    "<code-map>{{#each code_map}}\n{{path}}:{{#each entities}}\n{{kind}} {{name}} {{signature}} ({{start_line}}-{{end_line}}){{/each}}{{/each}}\n</code-map>"
                } else {
                    "Code Map:\n{{#each code_map}}\n`{{path}}`:\n{{#each entities}}\n- {{kind}} {{name}} {{signature}} ({{start_line}}-{{end_line}}){{/each}}\n{{/each}}"
                }));
            }
        }
        if self.files {
            sections.push(("File contents", if xml {
                "<files>\n{{#each files}}\n{{#if code}}\n  <file path=\"{{path}}\">\n{{code}}\n  </file>\n{{/if}}\n{{/each}}\n</files>"
            } else {
                "{{#each files}}\n{{#if code}}\n`{{path}}`:\n\n{{#unless ../no_codeblock}}{{code_fence code}}{{extension}}\n{{code}}\n{{code_fence code}}{{else}}\n{{code}}\n{{/unless}}\n\n{{/if}}\n{{/each}}"
            }));
        }
        for (enabled, label, md, tag) in [
            (
                session.config.diff_enabled,
                "Git diff",
                "{{#if git_diff}}Git Diff:\n{{git_diff}}{{/if}}",
                "{{#if git_diff}}<git-diff>{{git_diff}}</git-diff>{{/if}}",
            ),
            (
                session.config.diff_branches.is_some(),
                "Branch diff",
                "Git Diff between Branches:\n{{git_diff_branch}}",
                "<git-diff-branch>{{git_diff_branch}}</git-diff-branch>",
            ),
            (
                session.config.log_branches.is_some(),
                "Git log",
                "Git Log between Branches:\n{{git_log_branch}}",
                "<git-log-branch>{{git_log_branch}}</git-log-branch>",
            ),
        ] {
            if enabled {
                sections.push((label, if xml { tag } else { md }));
            }
        }
        sections
    }

    pub fn managed(&self, session: &Code2PromptSession) -> String {
        #[cfg(feature = "entity-map")]
        let extra = self.graphs.iter().any(|g| g.enabled) || session.config.entity_map;
        #[cfg(not(feature = "entity-map"))]
        let extra = false;
        if self.tree && self.files && !extra {
            return String::new();
        }
        self.sections(session)
            .into_iter()
            .map(|(_, s)| s)
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

impl Model {
    pub fn sync_managed(&mut self) {
        if !self.template.uses_automatic_template {
            return;
        }
        let generated = self.composition.managed(&self.session);
        self.template.editor = if generated.is_empty() {
            EditorState::for_output_format(self.session.config.output_format)
        } else {
            EditorState::from_content(generated, "Generated")
        };
        self.template.sync_variables_with_template();
    }

    pub fn toggle_mode(&mut self) {
        if self.template.uses_automatic_template {
            if let Some(draft) = self.composition.custom.take() {
                self.template.editor = draft;
                self.template.sync_variables_with_template();
            }
            self.template.uses_automatic_template = false;
        } else {
            self.composition.custom = Some(self.template.editor.clone());
            self.template.uses_automatic_template = true;
            self.sync_managed();
        }
    }

    pub fn toggle_component(&mut self) {
        use Component::*;
        let config = &mut self.session.config;
        match self.composition.current() {
            Mode => self.toggle_mode(),
            Tree | Files if !self.template.uses_automatic_template => {
                self.status_message =
                    "Custom mode · edit the template or switch to Generated".into();
                return;
            }
            Tree => self.composition.tree = !self.composition.tree,
            Files => self.composition.files = !self.composition.files,
            Git => config.diff_enabled = !config.diff_enabled,
            #[cfg(feature = "entity-map")]
            Entities => config.entity_map = !config.entity_map,
            #[cfg(feature = "entity-map")]
            kind @ (Imports | Calls) => {
                let options = &mut self.composition.graphs[usize::from(kind == Calls)];
                options.enabled = !options.enabled;
            }
        }
        self.sync_managed();
    }
}

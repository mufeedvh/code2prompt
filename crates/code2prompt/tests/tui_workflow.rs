use code2prompt::model::{AnalysisResults, Cmd, Component, Message, Model, PromptJob, Tab};
use code2prompt_core::{
    Code2PromptConfig, Code2PromptSession, template::OutputFormat, tokenizer::count_tokens,
};
use std::fs;

fn fixture(format: OutputFormat) -> (tempfile::TempDir, Model) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("notes.md"), "A private note").unwrap();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_owned())
        .output_format(format)
        .build()
        .unwrap();
    (dir, Model::new(Code2PromptSession::new(config)))
}

fn toggle(model: &mut Model, component: Component) {
    model.composition.cursor = Component::ALL.iter().position(|&c| c == component).unwrap();
    *model = model.update(Message::ToggleComponent).0;
}

fn render(model: &Model) -> AnalysisResults {
    let (next, cmd) = model.update(Message::RunAnalysis);
    assert_eq!(next.current_tab, Tab::PromptOutput);
    let Cmd::RunAnalysis {
        template_content,
        user_variables,
    } = cmd
    else {
        panic!("missing prompt job")
    };
    let result = PromptJob::new(&next, template_content, user_variables)
        .generate()
        .unwrap();
    assert_eq!(
        result.rendered.token_count,
        count_tokens(&result.rendered.prompt, &model.session.config.encoding)
    );
    result
}

#[test]
fn composition_remembers_the_library_and_cycles_back_to_components() {
    let (_dir, m) = fixture(OutputFormat::Markdown);
    let m = m.update(Message::SwitchTab(Tab::Components)).0;
    let m = m.update(m.cycle_page(-1).unwrap()).0;
    assert_eq!(m.current_tab, Tab::Template);
    let m = m.update(Message::LoadTemplate).0;
    assert!(!m.template.uses_automatic_template, "{}", m.status_message);
    let draft = m.template.get_template_content().to_string();
    let m = m.update(Message::SwitchTab(Tab::Statistics)).0;
    assert_eq!(m.pages[1], Tab::Template);
    let m = m.update(Message::SwitchTab(m.pages[1])).0;
    let mut m = m.update(m.cycle_page(1).unwrap()).0;
    assert_eq!(m.current_tab, Tab::Components);
    m.toggle_mode();
    toggle(&mut m, Component::Tree);
    m.toggle_mode();
    assert_eq!(m.template.get_template_content(), draft);
}

#[test]
fn notes_can_be_rendered_as_tree_or_contents_in_each_format() {
    for format in [
        OutputFormat::Markdown,
        OutputFormat::Xml,
        OutputFormat::Json,
    ] {
        let (_dir, mut m) = fixture(format);
        toggle(&mut m, Component::Files);
        let tree = render(&m);
        assert!(tree.rendered.prompt.contains("notes.md"));
        assert!(!tree.rendered.prompt.contains("A private note"));
        assert!(tree.token_map_entries.is_empty());
        assert_eq!(tree.components[1].0, "Directory tree");
        toggle(&mut m, Component::Files);
        toggle(&mut m, Component::Tree);
        let content = render(&m);
        assert!(content.rendered.prompt.contains("A private note"));
        assert!(!content.rendered.prompt.contains("Source Tree"));
        assert!(!content.rendered.prompt.contains("<source-tree>"));
        assert_eq!(content.components[1].0, "File contents");
        let m = m.update(Message::AnalysisComplete(content)).0;
        assert_eq!(m.statistics.components.len(), 2);
        assert!(m.prompt_output.result.is_some());
    }
}

#[test]
fn custom_variables_survive_generated_mode() {
    let (_dir, mut m) = fixture(OutputFormat::Markdown);
    m.session.config.template_str = "Task {{question}}".into();
    m.session
        .config
        .user_variables
        .insert("question".into(), "why?".into());
    let mut m = Model::new(m.session);
    m.toggle_mode();
    toggle(&mut m, Component::Files);
    m.toggle_mode();
    assert_eq!(render(&m).rendered.prompt.trim(), "Task why?");
}

#[cfg(feature = "entity-map")]
mod graphs {
    use super::*;
    use code2prompt::model::{GraphAction, GraphAction::*, Snapshot, explorer::Scope};
    fn project() -> (tempfile::TempDir, Model) {
        let (dir, mut m) = fixture(OutputFormat::Markdown);
        fs::write(
            dir.path().join("main.rs"),
            "mod util;\nuse crate::util::leaf;\nfn start(){ leaf(); }\n",
        )
        .unwrap();
        fs::write(dir.path().join("util.rs"), "pub fn leaf() {}\n").unwrap();
        m.session.set_deselected(true);
        let (m, cmd) = m.update(Message::SwitchTab(Tab::Calls));
        let Cmd::BuildGraph(revision) = cmd else {
            panic!("missing index request")
        };
        let snapshot = Snapshot::build(m.session.clone()).unwrap();
        (dir, m.update(Message::GraphReady(revision, Ok(snapshot))).0)
    }
    fn act(m: &mut Model, action: GraphAction) {
        *m = m.update(Message::Graph(action)).0;
    }
    #[test]
    fn follow_callers_toggle_file_and_switch_to_imports() {
        let (_dir, mut m) = project();
        act(&mut m, Search);
        for c in "leaf".chars() {
            act(&mut m, Type(c));
        }
        act(&mut m, Open);
        let leaf = m.explorer.browsers[1].focus.unwrap();
        act(&mut m, Column(-1));
        let caller = m.explorer.browsers[1].current().unwrap();
        assert_eq!(
            m.explorer.snapshot.as_ref().unwrap().nodes[1][caller].label,
            "start"
        );
        act(&mut m, Open);
        act(&mut m, Toggle);
        assert!(m.session.is_file_selected("main.rs".as_ref()));
        assert!(!m.session.is_file_selected("util.rs".as_ref()));
        act(&mut m, Back);
        assert_eq!(m.explorer.browsers[1].focus, Some(leaf));
        act(&mut m, SwitchKind);
        assert_eq!(m.current_tab, Tab::Imports);
        assert_eq!(m.explorer.browsers[0].columns[0].len(), 1);
        toggle(&mut m, Component::Calls);
        toggle(&mut m, Component::Imports);
        assert!(m.template.variables.missing_variables.is_empty());
        let out = render(&m).rendered.prompt;
        assert_eq!(out.matches("```mermaid").count(), 2, "{out}");
        assert!(out.contains("start") && out.contains("leaf"));
        assert!(!out.contains("pub fn leaf"));
    }
    #[test]
    fn stale_index_is_ignored_and_project_generation_works_without_browsing() {
        let (_dir, mut m) = project();
        let old = m.explorer.snapshot.clone().unwrap();
        let revision = m.explorer.revision;
        act(&mut m, Reload);
        let mut m = m.update(Message::GraphReady(revision, Ok(old))).0;
        assert!(m.explorer.snapshot.is_none());
        toggle(&mut m, Component::Calls);
        act(&mut m, Configure('f'));
        let out = render(&m).rendered.prompt;
        assert!(out.contains("```json") && out.contains("leaf"), "{out}");
        act(&mut m, Configure('o'));
        assert_eq!(m.composition.graphs[1].scope, Scope::Selected);
        m.session.toggle_file_selection("main.rs".into());
        let out = render(&m).rendered.prompt;
        assert!(!out.contains("pub fn leaf"));
        assert!(!out.contains("\"name\": \"leaf\""));
    }
}

#[cfg(feature = "entity-map")]
#[test]
fn project_filters_apply_to_nested_graph_selection_and_custom_export() {
    use code2prompt::model::{GraphAction::*, Snapshot};
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("src/lib.rs"),
        "fn entry() { leaf(); }\nfn leaf() {}",
    )
    .unwrap();
    fs::write(dir.path().join("skip.rs"), "fn ignored() {}").unwrap();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_owned())
        .exclude_patterns(vec!["skip.rs".into()])
        .deselected(true)
        .build()
        .unwrap();
    let mut m = Model::new(Code2PromptSession::new(config));
    m.file_tree_nodes = code2prompt::utils::build_file_tree_from_session(&mut m.session).unwrap();
    m = m.update(Message::SwitchTab(Tab::Calls)).0;
    let snapshot = Snapshot::build(m.session.clone()).unwrap();
    assert_eq!(snapshot.nodes[1].len(), 2);
    m = m
        .update(Message::GraphReady(m.explorer.revision, Ok(snapshot)))
        .0;
    for a in [
        Move(1),
        Open,
        Toggle,
        Configure('d'),
        Configure('w'),
        Configure('f'),
    ] {
        m = m.update(Message::Graph(a)).0;
    }
    m.statistics
        .refresh_counts(&mut m.session, &m.file_tree_nodes);
    assert_eq!(m.statistics.selected_count, 1);
    toggle(&mut m, Component::Calls);
    m.toggle_mode();
    m.template.editor =
        code2prompt::model::EditorState::from_content("{{{call_graph}}}", "graph only");
    let graph = |model: &Model| {
        serde_json::from_str::<serde_json::Value>(&render(model).rendered.prompt).unwrap()
    };
    assert_eq!(graph(&m)["nodes"].as_array().unwrap().len(), 1);
    m = m.update(Message::Graph(Configure('d'))).0;
    assert_eq!(graph(&m)["nodes"].as_array().unwrap().len(), 2);
    m = m.update(Message::Graph(Configure('-'))).0;
    assert_eq!(graph(&m)["nodes"].as_array().unwrap().len(), 1);
}

#[test]
fn entity_fields_do_not_hide_custom_variables_outside_the_loop() {
    let editor = code2prompt::model::EditorState::from_content(
        "{{#each entities}}{{name}} {{kind}}{{else}}empty{{/each}} by {{name}}",
        "custom",
    );
    assert_eq!(editor.get_template_variables(), ["name"]);
}

#[test]
fn template_edits_preserve_values_and_refresh_only_after_valid_input() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let (_dir, mut m) = fixture(OutputFormat::Markdown);
    m.template.editor = code2prompt::model::EditorState::from_content(
        "{{a}}{{source_tree}}{{#with metadata}}{{field}}{{/with}}{{a}}{{z}}",
        "custom",
    );
    m.template.sync_variables_with_template();
    assert_eq!(m.template.variables.missing_variables, ["a", "z"]);
    assert_eq!(m.template.get_organized_variables()[0].name, "source_tree");

    m = m.update(Message::VariableStartEditing("z".into())).0;
    m = m.update(Message::VariableInputChar('Z')).0;
    m = m.update(Message::VariableInputEnter).0;
    let input = |key| Message::TemplateEditorInput(KeyEvent::new(key, KeyModifiers::NONE));
    m = m.update(input(KeyCode::End)).0;
    m = m.update(input(KeyCode::Backspace)).0;
    assert!(!m.template.editor.is_valid);
    assert_eq!(
        m.template.editor.get_template_variables(),
        ["a", "source_tree", "z"]
    );

    m = m.update(input(KeyCode::Char('}'))).0;
    assert!(m.template.editor.is_valid);
    assert_eq!(m.template.variables.missing_variables, ["a"]);

    for key in [KeyCode::Left, KeyCode::Left, KeyCode::Char('z')] {
        m = m.update(input(key)).0;
    }
    assert_eq!(m.template.variables.missing_variables, ["a", "zz"]);
    m = m.update(input(KeyCode::Backspace)).0;
    assert_eq!(m.template.variables.user_variables["z"], "Z");
    assert_eq!(
        m.template.get_organized_variables()[1].value.as_deref(),
        Some("Z")
    );
}

#[test]
fn red_initials_select_the_labeled_view_and_leave_text_input_alone() {
    use code2prompt::model::{FileTreeInputMode, FocusMode, StatisticsView};
    let (_dir, mut m) = fixture(OutputFormat::Markdown);
    for step in [Tab::FileTree, Tab::Components, Tab::Statistics] {
        m = m.update(Message::SwitchTab(step)).0;
        let (labels, _) = m.page_labels();
        for (i, label) in labels.iter().enumerate() {
            let initial = label.chars().next().unwrap();
            for key in [initial, initial.to_ascii_lowercase()] {
                m = m.update(m.page_shortcut(key).unwrap()).0;
                assert_eq!(m.page_labels().1, i, "{label}");
            }
        }
    }
    assert_eq!(m.statistics.view, StatisticsView::Extensions);
    m = m.update(m.cycle_page(1).unwrap()).0;
    assert_eq!(m.statistics.view, StatisticsView::Overview);
    m = m.update(Message::SwitchTab(Tab::Template)).0;
    m.template.set_focus_mode(FocusMode::EditingTemplate);
    assert!(m.page_shortcut('s').is_none());
    m = m.update(Message::SwitchTab(Tab::FileTree)).0;
    m.file_tree_input_mode = FileTreeInputMode::Search;
    assert!(m.page_shortcut('f').is_none());
    #[cfg(feature = "entity-map")]
    {
        m = m.update(Message::SwitchTab(Tab::Calls)).0;
        m.explorer.browsers[1].typing = true;
        assert!(m.page_shortcut('i').is_none());
    }
}

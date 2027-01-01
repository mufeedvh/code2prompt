use code2prompt::model::{Cmd, Message, Model};
use code2prompt_core::{
    configuration::Code2PromptConfig, session::Code2PromptSession, template::OutputFormat,
};

fn model_with_format(output_format: OutputFormat) -> Model {
    let config = Code2PromptConfig::builder()
        .path(std::env::temp_dir())
        .output_format(output_format)
        .build()
        .unwrap();
    Model::new(Code2PromptSession::new(config))
}

#[test]
fn tui_uses_xml_default_for_an_xml_session() {
    let model = model_with_format(OutputFormat::Xml);

    assert!(model.template.uses_automatic_template);
    assert!(model.template.get_template_content().contains("<files>"));

    let (_, cmd) = model.update(Message::RunAnalysis);
    match cmd {
        Cmd::RunAnalysis {
            template_content, ..
        } => assert!(template_content.is_empty()),
        other => panic!("expected analysis command, got {other:?}"),
    }
}

#[test]
fn space_cycles_output_format_and_updates_the_automatic_template() {
    let model = model_with_format(OutputFormat::Markdown);

    // Output Format is the fourth item in the flattened settings list.
    let (model, _) = model.update(Message::ToggleSetting(3));
    let (model, _) = model.update(Message::ToggleSetting(3));

    assert_eq!(model.session.config.output_format, OutputFormat::Xml);
    assert!(model.template.uses_automatic_template);
    assert!(model.template.get_template_content().contains("<files>"));
    assert!(!model.template.get_template_content().contains("```"));
}

#[test]
fn tui_preserves_an_explicit_template_from_the_session() {
    let config = Code2PromptConfig::builder()
        .path(std::env::temp_dir())
        .output_format(OutputFormat::Xml)
        .template_str("Custom: {{absolute_code_path}}".to_string())
        .template_name("custom".to_string())
        .build()
        .unwrap();
    let model = Model::new(Code2PromptSession::new(config));

    assert!(!model.template.uses_automatic_template);
    assert_eq!(
        model.template.get_template_content(),
        "Custom: {{absolute_code_path}}"
    );

    let (_, cmd) = model.update(Message::RunAnalysis);
    match cmd {
        Cmd::RunAnalysis {
            template_content, ..
        } => assert_eq!(template_content, "Custom: {{absolute_code_path}}"),
        other => panic!("expected analysis command, got {other:?}"),
    }
}

#[test]
fn tui_file_tree_skips_git_unless_explicitly_targeted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git2::Repository::init(root).unwrap();
    std::fs::create_dir_all(root.join(".github")).unwrap();
    std::fs::write(root.join(".github/ci.yml"), "name: CI\n").unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    std::fs::create_dir_all(root.join("subrepo")).unwrap();
    git2::Repository::init(root.join("subrepo")).unwrap();
    std::fs::write(root.join("subrepo/lib.rs"), "pub fn sub() {}\n").unwrap();

    let config = Code2PromptConfig::builder()
        .path(root.to_path_buf())
        .hidden(true)
        .build()
        .unwrap();
    let mut session = Code2PromptSession::new(config);
    let mut nodes = code2prompt::utils::build_file_tree_from_session(&mut session).unwrap();

    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert!(!names.contains(&".git"), "root nodes: {names:?}");
    assert!(names.contains(&".github"), "root nodes: {names:?}");
    assert!(names.contains(&".gitignore"), "root nodes: {names:?}");

    let subrepo = nodes.iter_mut().find(|n| n.name == "subrepo").unwrap();
    subrepo.load_children(&mut session).unwrap();
    let sub_names: Vec<&str> = subrepo.children.iter().map(|n| n.name.as_str()).collect();
    assert!(!sub_names.contains(&".git"), "subrepo nodes: {sub_names:?}");
    assert!(
        sub_names.contains(&"lib.rs"),
        "subrepo nodes: {sub_names:?}"
    );

    let search_hits = code2prompt::utils::get_visible_nodes(&nodes, "HEAD", &mut session);
    assert!(
        search_hits.is_empty(),
        "unexpected search hits: {search_hits:?}"
    );

    let explicit_config = Code2PromptConfig::builder()
        .path(root.to_path_buf())
        .hidden(true)
        .include_patterns(vec![".git/**".to_string()])
        .build()
        .unwrap();
    let mut explicit_session = Code2PromptSession::new(explicit_config);
    let explicit_nodes =
        code2prompt::utils::build_file_tree_from_session(&mut explicit_session).unwrap();
    assert!(
        explicit_nodes.iter().any(|n| n.name == ".git"),
        "expected .git when explicitly included"
    );

    let git_root_config = Code2PromptConfig::builder()
        .path(root.join(".git"))
        .build()
        .unwrap();
    let mut git_root_session = Code2PromptSession::new(git_root_config);
    let git_root_nodes =
        code2prompt::utils::build_file_tree_from_session(&mut git_root_session).unwrap();
    assert!(
        git_root_nodes.iter().any(|n| n.name == "HEAD"),
        "expected HEAD when .git is the root path"
    );
}

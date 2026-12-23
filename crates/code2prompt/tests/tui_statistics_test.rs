use code2prompt::model::{AnalysisResults, Message, Model, StatisticsState};
use code2prompt::utils::build_file_tree_from_session;
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::session::Code2PromptSession;
use std::fs;

#[test]
fn overview_counts_loaded_files_with_filters_and_manual_selection() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.rs"), "fn main() {}").unwrap();
    fs::write(dir.path().join("notes.md"), "notes").unwrap();
    fs::write(dir.path().join(".hidden"), "hidden").unwrap();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .exclude_patterns(vec!["*.md".into()])
        .build()
        .unwrap();
    let mut session = Code2PromptSession::new(config);
    let nodes = build_file_tree_from_session(&mut session).unwrap();
    let mut stats = StatisticsState::default();
    stats.refresh_counts(&mut session, &nodes);
    assert_eq!((stats.selected_count, stats.eligible_count), (1, 2));

    session.set_deselected(true);
    stats.refresh_counts(&mut session, &nodes);
    assert_eq!(stats.selected_count, 0);

    session.toggle_file_selection("notes.md".into());
    stats.refresh_counts(&mut session, &nodes);
    assert_eq!(stats.selected_count, 1);
}

#[test]
fn extensions_follow_the_latest_background_analysis() {
    let dir = tempfile::tempdir().unwrap();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .build()
        .unwrap();
    let mut model = Model::new(Code2PromptSession::new(config));
    for extension in ["rs", "md"] {
        let path = dir.path().join(format!("example.{extension}"));
        fs::write(&path, "sample content").unwrap();
        let mut worker = model.session.clone();
        let rendered = worker.generate_prompt().unwrap();
        let results = AnalysisResults::new(&worker, rendered);
        (model, _) = model.update(Message::AnalysisComplete(results));
        let stats = &model.statistics.extension_stats;
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].0, extension);
        assert_eq!(stats[0].2, 1);
        fs::remove_file(path).unwrap();
    }
}

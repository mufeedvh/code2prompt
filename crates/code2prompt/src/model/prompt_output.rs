//! Prompt output state management for the TUI application.
//!
//! This module contains the prompt output state and related functionality
//! for managing generated prompts and analysis results in the TUI.
use super::{Composition, Model};
use anyhow::{Context, Result, ensure};
use code2prompt_core::{
    template::{OutputFormat, handlebars_setup, render_template},
    tokenizer::count_tokens,
};

use code2prompt_core::analysis::{TokenMapEntry, TokenMapOptions};
use code2prompt_core::session::{Code2PromptSession, RenderedPrompt};

/// Prompt output state containing all prompt output related data
///
/// This struct stores the complete RenderedPrompt from the Core, preserving
/// all context (files, directory_name, model_info, etc.) as a Single Source of Truth.
#[derive(Default, Debug, Clone)]
pub struct PromptOutputState {
    /// The complete rendered prompt result from the Core
    pub result: Option<std::sync::Arc<RenderedPrompt>>,
    pub format: Option<OutputFormat>,
    pub analysis_in_progress: bool,
    pub analysis_error: Option<String>,
    pub output_scroll: u16,
}

/// Results from code2prompt analysis
///
/// Contains the complete RenderedPrompt from generation plus additional
/// statistics derived from the same loaded session.
#[derive(Debug, Clone)]
pub struct AnalysisResults {
    /// The complete rendered prompt result
    pub rendered: RenderedPrompt,
    pub format: OutputFormat,
    pub components: Vec<(&'static str, usize)>,
    /// Token map entries for statistics
    pub token_map_entries: Vec<TokenMapEntry>,
    pub extension_stats: Vec<(String, usize, usize)>,
}

impl AnalysisResults {
    pub fn new(session: &Code2PromptSession, rendered: RenderedPrompt) -> Self {
        // Only the background session has the files loaded by generate_prompt().
        let (token_map_entries, extension_stats) = session
            .raw_analysis()
            .map(|analysis| {
                let entries = analysis.token_map(TokenMapOptions {
                    max_lines: 50,
                    min_percent: 0.5,
                });
                (
                    entries,
                    super::StatisticsState::aggregate_by_extension(&analysis),
                )
            })
            .unwrap_or_default();
        Self {
            rendered,
            format: session.config.output_format,
            components: Vec::new(),
            token_map_entries,
            extension_stats,
        }
    }
}

/// Snapshot taken on submission. Editing the live session cannot change a running job.
pub struct PromptJob {
    session: Code2PromptSession,
    managed: bool,
    composition: Composition,
    #[cfg(feature = "entity-map")]
    explorer: super::Explorer,
}

impl PromptJob {
    pub fn new(
        model: &Model,
        template: String,
        variables: std::collections::HashMap<String, String>,
    ) -> Self {
        let mut session = model.session.clone();
        session.config.template_str = template;
        session.config.template_name = "TUI".into();
        session.config.user_variables = variables;
        Self {
            session,
            managed: model.template.uses_automatic_template,
            composition: model.composition.clone(),
            #[cfg(feature = "entity-map")]
            explorer: model.explorer.clone(),
        }
    }

    pub fn generate(mut self) -> Result<AnalysisResults> {
        let session = &mut self.session;
        ensure!(
            self.managed || !session.config.template_str.trim().is_empty(),
            "Custom template is empty"
        );
        #[cfg(feature = "entity-map")]
        for (kind, options) in self
            .composition
            .graphs
            .iter()
            .enumerate()
            .filter(|(_, o)| o.enabled)
        {
            let raw = self.explorer.output(session, kind, options)?;
            let value = raw.trim_end().to_owned();
            session
                .config
                .user_variables
                .insert(["import_graph", "call_graph"][kind].into(), value);
        }
        let mut rendered = session.generate_prompt()?;
        let encoding = &session.config.encoding;
        if session.config.output_format == OutputFormat::Json {
            let mut envelope: serde_json::Value = serde_json::from_str(&rendered.prompt)?;
            let body = envelope["prompt"]
                .as_str()
                .context("Missing JSON prompt body")?;
            envelope["token_count"] = count_tokens(body, encoding).into();
            rendered.prompt = serde_json::to_string_pretty(&envelope)?;
        }
        rendered.token_count = count_tokens(&rendered.prompt, encoding);
        let mut result = AnalysisResults::new(session, rendered);
        if self.managed {
            let data = session.build_template_data();
            for (name, source) in self.composition.sections(session) {
                let hb = handlebars_setup(source, name)?;
                let part = render_template(&hb, name, &data)?;
                result
                    .components
                    .push((name, count_tokens(&part, encoding)));
            }
            if !self.composition.files {
                result.token_map_entries.clear();
                result.extension_stats.clear();
            }
        } else {
            result
                .components
                .push(("Custom output", result.rendered.token_count));
        }
        Ok(result)
    }
}

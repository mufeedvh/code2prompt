//! This module contains the functions for traversing the directory and processing the files.
use crate::configuration::{Code2PromptConfig, DEFAULT_MAX_FILE_SIZE};
use crate::entity_map::{EntitySummary, extract_entities};
use crate::file_processor;
use crate::filter::{build_globset, patterns_target_git, should_include_file};
use crate::sort::{FileSortMethod, sort_files, sort_tree};
use crate::tokenizer::count_tokens;
use crate::util::strip_utf8_bom;
use anyhow::Result;
use content_inspector::{ContentType, inspect};
use ignore::WalkBuilder;
use log::debug;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use termtree::Tree;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EntryMetadata {
    pub is_dir: bool,
    pub is_symlink: bool,
}

impl From<&std::fs::Metadata> for EntryMetadata {
    fn from(meta: &std::fs::Metadata) -> Self {
        Self {
            is_dir: meta.is_dir(),
            is_symlink: meta.is_symlink(),
        }
    }
}

/// Represents a file entry with all its metadata and content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub extension: String,
    pub code: String,
    /// Tokens in `code`, including optional line numbers, before template rendering.
    pub token_count: usize,
    pub metadata: EntryMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod_time: Option<u64>,
    /// Structural entities (functions, classes, ...) extracted from this file.
    /// Empty unless the `entity-map` feature is enabled and `config.entity_map`
    /// is set. Skipped from serialized output when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<EntitySummary>,
}

/// Represents a file that needs to be processed
#[derive(Debug, Clone)]
struct FileToProcess {
    /// Absolute path to the file
    absolute_path: PathBuf,
    /// Relative path from the root
    relative_path: PathBuf,
    /// File metadata
    metadata: std::fs::Metadata,
}

/// Summary statistics collected during directory traversal.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TraversalStats {
    /// Number of candidate files skipped because they exceeded `max_file_size`.
    pub skipped_oversized_files: usize,
}

/// Traverses the directory and returns the string representation of the tree and the vector of file entries.
///
/// This function uses the provided configuration to determine which files to include, how to format them,
/// and how to structure the directory tree.
///
/// # Arguments
///
/// * `config` - Configuration object containing path, include/exclude patterns, and other settings
/// * `selection_engine` - Optional SelectionEngine for advanced file selection with user actions
///
/// # Returns
///
/// * `Result<(String, Vec<FileEntry>)>` - A tuple containing the string representation of the directory
///   tree and a vector of file entries
pub fn traverse_directory(
    config: &Code2PromptConfig,
    selection_engine: Option<&mut crate::selection::SelectionEngine>,
) -> Result<(String, Vec<FileEntry>)> {
    let (tree, files, _) = traverse_directory_with_stats(config, selection_engine)?;
    Ok((tree, files))
}

/// Traverses the directory like [`traverse_directory`] and also returns [`TraversalStats`].
pub fn traverse_directory_with_stats(
    config: &Code2PromptConfig,
    selection_engine: Option<&mut crate::selection::SelectionEngine>,
) -> Result<(String, Vec<FileEntry>, TraversalStats)> {
    config.validate_features()?;

    // Phase 1: Discovery - Build tree and collect files to process
    let (tree, files_to_process) = discover_files(config, selection_engine, true)?;

    // Phase 2: Processing - Process files in parallel
    let (mut files, stats) = process_files_parallel(files_to_process, config)?;

    // Phase 3: Assembly - Sort and return results
    let (tree_str, files) = assemble_results(tree, &mut files, config)?;
    Ok((tree_str, files, stats))
}

#[cfg(feature = "entity-map")]
pub(crate) fn graph_paths(
    config: &Code2PromptConfig,
    selection: &mut crate::selection::SelectionEngine,
) -> Result<Vec<PathBuf>> {
    let (_, files) = discover_files(config, Some(selection), false)?;
    Ok(files.into_iter().map(|file| file.relative_path).collect())
}

/// Phase 1: Discovery - Walk directories, build tree, and collect files that need processing
///
/// This phase is sequential because:
/// - Directory walking is already optimized
/// - Tree building needs sequential structure
/// - Selection engine has caching that would need synchronization
fn discover_files(
    config: &Code2PromptConfig,
    mut selection_engine: Option<&mut crate::selection::SelectionEngine>,
    build_tree: bool,
) -> Result<(Tree<String>, Vec<FileToProcess>)> {
    let canonical_root_path = config.path.canonicalize()?;
    let parent_directory = display_name(&canonical_root_path);

    let include_globset = build_globset(&config.include_patterns);
    let exclude_globset = build_globset(&config.exclude_patterns);
    let allow_git =
        has_git_component(&canonical_root_path) || patterns_target_git(&config.include_patterns);

    // Build the Walker
    let mut walker_builder = WalkBuilder::new(&canonical_root_path);
    walker_builder
        .hidden(!config.hidden)
        .git_ignore(!config.no_ignore)
        .git_global(!config.no_ignore)
        .git_exclude(!config.no_ignore)
        .follow_links(config.follow_symlinks);
    if !allow_git {
        walker_builder
            .filter_entry(|entry| entry.depth() == 0 || entry.file_name() != OsStr::new(".git"));
    }
    let walker = walker_builder.build().filter_map(|entry| entry.ok());

    // Build the Tree
    let mut tree = Tree::new(parent_directory.to_owned());
    let mut files_to_process = Vec::new();

    for entry in walker {
        let path = entry.path();
        if let Ok(relative_path) = path.strip_prefix(&canonical_root_path) {
            // Use SelectionEngine if available, otherwise fall back to pattern matching
            let mut entry_match = if let Some(engine) = selection_engine.as_mut() {
                engine.is_selected(relative_path)
            } else {
                should_include_file(relative_path, &include_globset, &exclude_globset)
            };

            // When `--git-diff-branch` is active, further restrict matches to
            // only the files that changed between the two branches. This
            // mirrors how include/exclude patterns prune both the tree and
            // the file content list.
            if let Some(diff_files) = &config.diff_files {
                entry_match = entry_match && diff_files.contains(relative_path);
            }

            // Directory Tree
            let include_in_tree = config.full_directory_tree || entry_match;

            if build_tree && include_in_tree {
                let mut current_tree = &mut tree;
                for component in relative_path.components() {
                    let component_str = component.as_os_str().to_string_lossy().to_string();
                    current_tree = if let Some(pos) = current_tree
                        .leaves
                        .iter_mut()
                        .position(|child| child.root == component_str)
                    {
                        &mut current_tree.leaves[pos]
                    } else {
                        let new_tree = Tree::new(component_str.clone());
                        current_tree.leaves.push(new_tree);
                        current_tree.leaves.last_mut().unwrap()
                    };
                }
            }

            // Collect files for processing. Use the walker's file type rather than
            // `path.is_file()`: the latter follows symlinks, so a link to a file
            // outside the root would be read even without `follow_symlinks`.
            if entry
                .file_type()
                .is_some_and(|file_type| file_type.is_file())
                && entry_match
                && let Ok(metadata) = entry.metadata()
            {
                // A file passed as the root is empty relative to itself.
                let relative_path = if relative_path.as_os_str().is_empty() {
                    path.file_name().map(PathBuf::from).unwrap_or_default()
                } else {
                    relative_path.to_path_buf()
                };
                files_to_process.push(FileToProcess {
                    absolute_path: path.to_path_buf(),
                    relative_path,
                    metadata,
                });
            }
        }
    }

    Ok((tree, files_to_process))
}

/// Phase 2: Processing - Process files in parallel using rayon
///
/// This phase processes files in parallel:
/// - Read file contents (I/O bound)
/// - Process file content (CPU/I/O bound)
/// - Tokenize if enabled (CPU bound)
/// - Build FileEntry structures
fn process_files_parallel(
    files_to_process: Vec<FileToProcess>,
    config: &Code2PromptConfig,
) -> Result<(Vec<FileEntry>, TraversalStats)> {
    let skipped_oversized = AtomicUsize::new(0);

    // Process files in parallel with rayon
    let files: Vec<Option<FileEntry>> = files_to_process
        .par_iter()
        .map(|file_info| process_single_file(file_info, config, &skipped_oversized))
        .collect();

    let stats = TraversalStats {
        skipped_oversized_files: skipped_oversized.load(Ordering::Relaxed),
    };

    // Filter out None values (files that failed to process or were empty)
    Ok((files.into_iter().flatten().collect(), stats))
}

enum ReadFileOutcome {
    Text(Vec<u8>),
    Binary,
    TooLarge(u64),
}

/// Read file with single-pass binary detection and an enforced size limit.
///
/// Reads up to 8KB for binary detection before allocating for the remainder.
/// The byte limit is checked against metadata and re-enforced while reading so
/// files that grow after `metadata()` or report a stale size cannot bypass it.
fn read_file_with_binary_check(
    path: &Path,
    file_size: u64,
    max_file_size: Option<u64>,
) -> std::io::Result<ReadFileOutcome> {
    const SAMPLE_SIZE: usize = 8192;

    if let Some(limit) = max_file_size
        && file_size > limit
    {
        return Ok(ReadFileOutcome::TooLarge(limit));
    }

    let mut file = fs::File::open(path)?;

    let sample_limit = max_file_size.map_or(SAMPLE_SIZE as u64, |limit| limit.min(SAMPLE_SIZE as u64));
    let mut sample_buffer = Vec::with_capacity(file_size.min(sample_limit) as usize);
    file.by_ref()
        .take(sample_limit)
        .read_to_end(&mut sample_buffer)?;

    if inspect(&sample_buffer) == ContentType::BINARY {
        return Ok(ReadFileOutcome::Binary);
    }

    let mut buffer = sample_buffer;
    if buffer.len() as u64 == sample_limit {
        if file_size > buffer.len() as u64 {
            let remaining_hint = file_size - buffer.len() as u64;
            let reserve_cap = max_file_size.map_or(DEFAULT_MAX_FILE_SIZE, |limit| {
                limit
                    .saturating_sub(buffer.len() as u64)
                    .min(DEFAULT_MAX_FILE_SIZE)
            });
            buffer.reserve(remaining_hint.min(reserve_cap) as usize);
        }

        if let Some(limit) = max_file_size {
            let remaining_limit = limit.saturating_sub(buffer.len() as u64);
            if let Some(read_cap) = remaining_limit.checked_add(1) {
                file.by_ref().take(read_cap).read_to_end(&mut buffer)?;
                if buffer.len() as u64 > limit {
                    return Ok(ReadFileOutcome::TooLarge(limit));
                }
            } else {
                file.read_to_end(&mut buffer)?;
            }
        } else {
            file.read_to_end(&mut buffer)?;
        }
    }

    Ok(ReadFileOutcome::Text(buffer))
}

/// Process a single file and return its FileEntry representation
fn process_single_file(
    file_info: &FileToProcess,
    config: &Code2PromptConfig,
    skipped_oversized: &AtomicUsize,
) -> Option<FileEntry> {
    let path = &file_info.absolute_path;
    let relative_path = &file_info.relative_path;
    let metadata = &file_info.metadata;

    let code_bytes = match read_file_with_binary_check(path, metadata.len(), config.max_file_size) {
        Ok(ReadFileOutcome::Text(bytes)) => bytes,
        Ok(ReadFileOutcome::Binary) => {
            debug!("Skipped binary file: {}", path.display());
            return None;
        }
        Ok(ReadFileOutcome::TooLarge(limit)) => {
            skipped_oversized.fetch_add(1, Ordering::Relaxed);
            log::warn!(
                "Skipped file exceeding max_file_size ({} bytes): {}",
                limit,
                path.display()
            );
            return None;
        }
        Err(e) => {
            debug!("Failed to read file {}: {}", path.display(), e);
            return None;
        }
    };

    let clean_bytes = strip_utf8_bom(&code_bytes);

    // Get appropriate processor for file extension
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    let processor =
        file_processor::get_processor_for_extension(extension, &config.processors);

    // Process file content
    let code = match processor.process(clean_bytes, path) {
        Ok(processed) => processed,
        Err(e) => {
            log::warn!(
                "File processing failed for {}: {}. Using raw text fallback.",
                path.display(),
                e
            );
            String::from_utf8_lossy(clean_bytes).into_owned()
        }
    };

    // Filter empty files and files that were not valid text. A U+FFFD only signals bad
    // decoding when the source bytes were not valid UTF-8; a valid file may contain it literally.
    let had_decoding_errors =
        code.contains(char::REPLACEMENT_CHARACTER) && std::str::from_utf8(clean_bytes).is_err();
    if code.trim().is_empty() || had_decoding_errors {
        debug!("Excluded file (empty or invalid UTF-8): {}", path.display());
        return None;
    }

    // Build filepath
    let file_path = if config.absolute_path {
        path.to_string_lossy().to_string()
    } else {
        // `/` on every platform, like in git diffs, file graphs and filter patterns
        relative_path.to_string_lossy().replace(MAIN_SEPARATOR, "/")
    };

    let (compressed, entities) = prepare_source(&file_path, &code, config);
    let code_block = compressed.unwrap_or_else(|| wrap_code_block(&code, config.line_numbers));

    // Cache the formatted content's tokens during parallel file processing so
    // prompt estimates include line numbers without tokenizing the full output.
    let token_count = count_tokens(&code_block, &config.encoding);

    // Get modification time if date sorting is requested
    let mod_time = if let Some(method) = config.sort_method {
        if method == FileSortMethod::DateAsc || method == FileSortMethod::DateDesc {
            metadata
                .modified()
                .ok()
                .and_then(|mtime| mtime.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
        } else {
            None
        }
    } else {
        None
    };

    debug!(target: "included_files", "Included file: {}", file_path);

    Some(FileEntry {
        path: file_path,
        extension: extension.to_string(),
        code: code_block,
        token_count,
        metadata: EntryMetadata::from(metadata),
        mod_time,
        entities,
    })
}

fn prepare_source(
    path: &str,
    source: &str,
    config: &Code2PromptConfig,
) -> (Option<String>, Vec<EntitySummary>) {
    #[cfg(feature = "entity-map")]
    if config.compress && crate::compression::is_compressible(path) {
        let (entities, tree) = crate::entity_map::parse(path, source);
        return crate::compression::render(
            source,
            &entities,
            tree.as_ref(),
            config.line_numbers,
            config.entity_map,
        );
    }

    let entities = if config.entity_map {
        extract_entities(path, source)
    } else {
        Vec::new()
    };
    (None, entities)
}

/// Phase 3: Assembly - Sort results and return
fn assemble_results(
    mut tree: Tree<String>,
    files: &mut [FileEntry],
    config: &Code2PromptConfig,
) -> Result<(String, Vec<FileEntry>)> {
    // Sort tree and files
    sort_tree(&mut tree, config.sort_method);
    sort_files(files, config.sort_method);

    Ok((tree.to_string(), files.to_owned()))
}

fn has_git_component(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == ".git")
}

/// Returns whether directory traversal should visit `.git` entries.
pub fn allows_git_dir(root_path: &Path, include_patterns: &[String]) -> bool {
    has_git_component(root_path)
        || root_path
            .canonicalize()
            .is_ok_and(|canonical| has_git_component(&canonical))
        || patterns_target_git(include_patterns)
}

/// Returns the file name or the string representation of the path.
///
/// # Arguments
///
/// * `p` - The path to label.
///
/// # Returns
///
/// * `String` - The file name or string representation of the path.
pub fn display_name<P: AsRef<Path>>(p: P) -> String {
    let path = p.as_ref();
    // File name if available
    if let Some(name) = path.file_name() {
        return name.to_string_lossy().into_owned();
    }
    // Current directory name
    if let Ok(cwd) = std::env::current_dir()
        && let Some(name) = cwd.file_name()
    {
        return name.to_string_lossy().into_owned();
    }
    // Fallback
    ".".to_string()
}

/// Adds line numbers to a code block if required.
///
/// # Arguments
///
/// * `code` - The code to process.
/// * `line_numbers` - Whether to add line numbers.
///
/// # Returns
///
/// * `String` - The processed code.
pub fn wrap_code_block(code: &str, line_numbers: bool) -> String {
    if line_numbers {
        code.lines()
            .enumerate()
            .map(|(i, line)| format!("{:4} | {}\n", i + 1, line))
            .collect()
    } else {
        code.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_temp_file(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn enforces_limit_when_metadata_size_is_stale_or_grows() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_temp_file(dir.path(), "grew.txt", b"0123456789abcdef");

        let outcome = read_file_with_binary_check(&path, 0, Some(10)).unwrap();
        assert!(matches!(outcome, ReadFileOutcome::TooLarge(10)));

        let outcome = read_file_with_binary_check(&path, 0, Some(0)).unwrap();
        assert!(matches!(outcome, ReadFileOutcome::TooLarge(0)));
    }

    #[test]
    fn enforces_limit_across_sample_boundary_when_metadata_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        let data = vec![b'a'; 8192 + 100];
        let path = write_temp_file(dir.path(), "large.txt", &data);

        let too_large = read_file_with_binary_check(&path, 8192, Some(8192 + 99)).unwrap();
        assert!(matches!(too_large, ReadFileOutcome::TooLarge(8291)));

        let exact = read_file_with_binary_check(&path, 8192, Some(8192 + 100)).unwrap();
        match exact {
            ReadFileOutcome::Text(bytes) => assert_eq!(bytes.len(), data.len()),
            _ => panic!("expected file at exact limit to be read"),
        }
    }

    #[test]
    fn reads_file_that_shrank_below_metadata_size() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_temp_file(dir.path(), "shrank.txt", b"hello");

        let outcome = read_file_with_binary_check(&path, 100, Some(200)).unwrap();
        match outcome {
            ReadFileOutcome::Text(bytes) => assert_eq!(bytes, b"hello"),
            _ => panic!("expected shortened text file to be read"),
        }
    }

    #[test]
    fn allows_large_file_when_limit_disabled() {
        let dir = tempfile::tempdir().unwrap();
        let data = vec![b'x'; 8192 + 50];
        let path = write_temp_file(dir.path(), "unlimited.txt", &data);

        let outcome = read_file_with_binary_check(&path, data.len() as u64, None).unwrap();
        match outcome {
            ReadFileOutcome::Text(bytes) => assert_eq!(bytes.len(), data.len()),
            _ => panic!("expected text file to be read without limit"),
        }
    }
}

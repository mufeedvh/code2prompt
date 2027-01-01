use code2prompt_core::git::{
    get_git_diff, get_git_diff_between_branches, get_git_log, write_diff_line,
};

use git2::{Repository, RepositoryInitOptions, Signature};
use std::fs;
use tempfile::TempDir;

mod diff {
    use super::*;

    #[test]
    fn working_directory() {
        // Create a temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let repo_path = temp_dir.path();

        // Initialize a new Git repository
        let repo = Repository::init(repo_path).expect("Failed to initialize repository");

        // Create a new file in the repository
        let file_path = repo_path.join("test_file.txt");
        fs::write(&file_path, "Initial content").expect("Failed to write to test file");

        // Stage and commit the new file
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");
        let signature =
            Signature::now("Test", "test@example.com").expect("Failed to create signature");

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Initial commit",
            &tree,
            &[],
        )
        .expect("Failed to commit");

        // Modify the file
        fs::write(&file_path, "Modified content").expect("Failed to modify test file");

        // Add the modified file to the index again
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        // Get the git diff using the function from the module
        let diff = get_git_diff(repo_path).expect("Failed to get git diff");

        // Print the diff for debugging
        println!("Generated diff:\n{}", diff);

        // Assert that the diff contains the expected content
        assert!(diff.contains("Modified content"));
    }

    #[test]
    fn repository_without_commits() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let repo_path = temp_dir.path();
        let repo = Repository::init(repo_path).expect("Failed to initialize repository");

        let diff = get_git_diff(repo_path).expect("Failed to get git diff");
        assert_eq!(diff, "no diff between HEAD and index");

        fs::write(repo_path.join("test_file.txt"), "Staged content\n")
            .expect("Failed to write to test file");
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path("test_file.txt".as_ref())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let diff = get_git_diff(repo_path).expect("Failed to get git diff");
        assert!(diff.contains("+Staged content"));
    }

    #[test]
    fn bare_repository_without_commits() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        Repository::init_bare(temp_dir.path()).expect("Failed to initialize repository");

        let diff = get_git_diff(temp_dir.path()).expect("Failed to get git diff");
        assert_eq!(diff, "no diff between HEAD and index");
    }

    #[test]
    fn between_branches() {
        // Create a temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let repo_path = temp_dir.path();

        // Initialize a new Git repository
        let mut binding = RepositoryInitOptions::new();
        let init_options = binding.initial_head("master");
        let repo = Repository::init_opts(repo_path, init_options)
            .expect("Failed to initialize repository");

        // Create a new file in the repository
        let file_path = repo_path.join("test_file.txt");
        fs::write(&file_path, "Initial content").expect("Failed to write to test file");

        // Stage and commit the new file
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");
        let signature =
            Signature::now("Test", "test@example.com").expect("Failed to create signature");

        let master_commit = repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "Initial commit in master branch",
                &tree,
                &[],
            )
            .expect("Failed to commit");

        // Create a new branch and make a commit on the master branch
        repo.branch(
            "development",
            &repo
                .find_commit(master_commit)
                .expect("Failed to find commit"),
            false,
        )
        .expect("Failed to create new branch");

        // Modify the file in the new branch
        repo.set_head("refs/heads/development")
            .expect("Failed to set HEAD");
        repo.checkout_head(None).expect("Failed to checkout HEAD");
        fs::write(&file_path, "Content in new branch")
            .expect("Failed to modify test file in new branch");

        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "New commit in branch development",
            &tree,
            &[&repo
                .find_commit(master_commit)
                .expect("Failed to find commit")],
        )
        .expect("Failed to commit in new branch");

        // Get the git diff between branches
        let diff = get_git_diff_between_branches(repo_path, "master", "development")
            .expect("Failed to get git diff between branches");

        // Print the diff for debugging
        println!("Generated diff between branches:\n{}", diff);

        // Assert that the diff contains the expected content
        assert!(diff.contains("Initial content"));
        assert!(diff.contains("Content in new branch"));
    }

    #[test]
    fn commit_hashes_and_tags() {
        // Create a temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let repo_path = temp_dir.path();

        // Initialize a new Git repository
        let mut binding = RepositoryInitOptions::new();
        let init_options = binding.initial_head("master");
        let repo = Repository::init_opts(repo_path, init_options)
            .expect("Failed to initialize repository");

        // Create a new file in the repository
        let file_path = repo_path.join("test_file.txt");
        fs::write(&file_path, "Initial content").expect("Failed to write to test file");

        // Stage and commit the new file
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");
        let signature =
            Signature::now("Test", "test@example.com").expect("Failed to create signature");

        let first_commit_id = repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "First commit",
                &tree,
                &[],
            )
            .expect("Failed to commit");

        // Create a tag for the first commit
        let first_commit = repo
            .find_commit(first_commit_id)
            .expect("Failed to find first commit");
        repo.tag(
            "v1.0.0",
            first_commit.as_object(),
            &signature,
            "Version 1.0.0",
            false,
        )
        .expect("Failed to create tag");

        // Make a second commit
        fs::write(&file_path, "Modified content").expect("Failed to modify test file");
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");

        let second_commit_id = repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "Second commit",
                &tree,
                &[&first_commit],
            )
            .expect("Failed to commit second change");

        // Test 1: Diff between commit hashes (full hash)
        let first_commit_hash = first_commit_id.to_string();
        let second_commit_hash = second_commit_id.to_string();

        let diff_full_hash =
            get_git_diff_between_branches(repo_path, &first_commit_hash, &second_commit_hash)
                .expect("Failed to get git diff between full commit hashes");

        assert!(diff_full_hash.contains("Initial content"));
        assert!(diff_full_hash.contains("Modified content"));

        // Test 2: Diff between abbreviated commit hashes
        let first_commit_short = &first_commit_hash[..7];
        let second_commit_short = &second_commit_hash[..7];

        let diff_short_hash =
            get_git_diff_between_branches(repo_path, first_commit_short, second_commit_short)
                .expect("Failed to get git diff between abbreviated commit hashes");

        assert!(diff_short_hash.contains("Initial content"));
        assert!(diff_short_hash.contains("Modified content"));

        // Test 3: Diff between tag and commit hash
        let diff_tag_to_hash =
            get_git_diff_between_branches(repo_path, "v1.0.0", &second_commit_hash)
                .expect("Failed to get git diff between tag and commit hash");

        assert!(diff_tag_to_hash.contains("Initial content"));
        assert!(diff_tag_to_hash.contains("Modified content"));

        // Test 4: Diff between tag and HEAD
        let diff_tag_to_head = get_git_diff_between_branches(repo_path, "v1.0.0", "HEAD")
            .expect("Failed to get git diff between tag and HEAD");

        assert!(diff_tag_to_head.contains("Initial content"));
        assert!(diff_tag_to_head.contains("Modified content"));

        // Test 5: Error case - invalid reference should still fail
        let result = get_git_diff_between_branches(repo_path, "nonexistent_reference", "HEAD");

        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Branch nonexistent_reference doesn't exist!")
        );
    }
}

mod log {
    use super::*;

    #[test]
    fn commit_history() {
        // Create a temporary directory
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let repo_path = temp_dir.path();

        // Initialize a new Git repository
        let mut binding = RepositoryInitOptions::new();
        let init_options = binding.initial_head("master");
        let repo = Repository::init_opts(repo_path, init_options)
            .expect("Failed to initialize repository");

        // Create a new file in the repository
        let file_path = repo_path.join("test_file.txt");
        fs::write(&file_path, "Initial content").expect("Failed to write to test file");

        // Stage and commit the new file
        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");
        let signature =
            Signature::now("Test", "test@example.com").expect("Failed to create signature");

        let master_commit = repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                "Initial commit in branch master",
                &tree,
                &[],
            )
            .expect("Failed to commit");

        // Create a new branch and make a commit on the master branch
        repo.branch(
            "development",
            &repo
                .find_commit(master_commit)
                .expect("Failed to find commit"),
            false,
        )
        .expect("Failed to create new branch");

        // Modify the file in the new branch
        repo.set_head("refs/heads/development")
            .expect("Failed to set HEAD");
        repo.checkout_head(None).expect("Failed to checkout HEAD");
        fs::write(&file_path, "Content in development")
            .expect("Failed to modify test file in new branch");

        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "First commit in development",
            &tree,
            &[&repo
                .find_commit(master_commit)
                .expect("Failed to find commit")],
        )
        .expect("Failed to commit in new branch");

        // Make a second commit in the development branch
        fs::write(&file_path, "Second content in development")
            .expect("Failed to modify test file in new branch");

        let mut index = repo.index().expect("Failed to get repository index");
        index
            .add_path(file_path.strip_prefix(repo_path).unwrap())
            .expect("Failed to add file to index");
        index.write().expect("Failed to write index");

        let tree_id = index.write_tree().expect("Failed to write tree");
        let tree = repo.find_tree(tree_id).expect("Failed to find tree");

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Second commit in development",
            &tree,
            &[&repo
                .find_commit(repo.head().unwrap().target().unwrap())
                .expect("Failed to find commit")],
        )
        .expect("Failed to commit second change in new branch");

        // Get the git log between branches
        let log = get_git_log(repo_path, "master", "development")
            .expect("Failed to get git log between branches");

        // Print the log for debugging
        println!("Generated git log:\n{}", log);

        // Assert that the log contains the expected content
        assert!(log.contains("First commit in development"));
        assert!(log.contains("Second commit in development"));
    }
}

mod formatting {
    use super::*;

    #[test]
    fn synthesizes_sigils_for_content_lines() {
        let mut buf = Vec::new();
        write_diff_line(&mut buf, '+', b"hello\n");
        assert_eq!(buf, b"+hello\n");

        buf.clear();
        write_diff_line(&mut buf, '-', b"world\n");
        assert_eq!(buf, b"-world\n");

        buf.clear();
        write_diff_line(&mut buf, ' ', b"ctx\n");
        assert_eq!(buf, b" ctx\n");
    }

    #[test]
    fn omits_sigils_for_headers_and_eof_markers() {
        let mut buf = Vec::new();
        write_diff_line(&mut buf, 'F', b"diff --git a/x b/x\n");
        assert_eq!(buf, b"diff --git a/x b/x\n");

        buf.clear();
        write_diff_line(&mut buf, '=', b"\\ No newline at end of file\n");
        assert_eq!(buf, b"\\ No newline at end of file\n");

        buf.clear();
        write_diff_line(&mut buf, 'H', b"@@ -1,3 +1,4 @@\n");
        assert_eq!(buf, b"@@ -1,3 +1,4 @@\n");

        buf.clear();
        write_diff_line(&mut buf, '>', b"old filename\n");
        assert_eq!(buf, b"old filename\n");

        buf.clear();
        write_diff_line(&mut buf, '<', b"new filename\n");
        assert_eq!(buf, b"new filename\n");

        buf.clear();
        write_diff_line(&mut buf, 'B', b"Binary files a/x and b/x differ\n");
        assert_eq!(buf, b"Binary files a/x and b/x differ\n");
    }
}

mod subdirectory {
    use super::*;
    use code2prompt_core::git::get_git_diff_file_paths;
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};

    const FILES: [&str; 3] = ["root.txt", "app/[id]/page.txt", "app/[id]2/page.txt"];

    /// Write every file with the given content and commit it on the current branch.
    fn commit_files(repo: &Repository, content: &str) {
        let mut index = repo.index().unwrap();
        for file in FILES {
            let path = repo.workdir().unwrap().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
            index.add_path(Path::new(file)).unwrap();
        }
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let signature = Signature::now("Test", "test@example.com").unwrap();
        let parent = repo.head().ok().map(|head| head.peel_to_commit().unwrap());
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            content,
            &tree,
            &parent.iter().collect::<Vec<_>>(),
        )
        .unwrap();
    }

    fn repo_with_feature_branch() -> (TempDir, Repository) {
        let temp_dir = TempDir::new().unwrap();
        let repo = Repository::init_opts(
            temp_dir.path(),
            RepositoryInitOptions::new().initial_head("master"),
        )
        .unwrap();
        commit_files(&repo, "first");
        {
            let first = repo.head().unwrap().peel_to_commit().unwrap();
            repo.branch("feature", &first, false).unwrap();
        }
        repo.set_head("refs/heads/feature").unwrap();
        commit_files(&repo, "second");
        (temp_dir, repo)
    }

    fn changed_files(diff: &str) -> Vec<&str> {
        diff.lines()
            .filter_map(|line| line.strip_prefix("+++ b/"))
            .collect()
    }

    #[test]
    fn rejects_paths_outside_the_configured_worktree() {
        let (temp_dir, repo) = repo_with_feature_branch();
        repo.config()
            .unwrap()
            .set_str("core.worktree", "../app")
            .unwrap();

        let err = get_git_diff_between_branches(temp_dir.path(), "master", "feature").unwrap_err();
        assert!(err.to_string().contains("outside the repository worktree"));
    }

    #[cfg(unix)]
    #[test]
    fn staged_diff_preserves_non_utf8_directory_names() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let (temp_dir, repo) = repo_with_feature_branch();
        let directory = Path::new(OsStr::from_bytes(b"app/\xff"));
        let file = directory.join("page.txt");
        fs::create_dir(temp_dir.path().join(directory)).unwrap();
        fs::write(temp_dir.path().join(&file), "new page").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(&file).unwrap();
        index.write().unwrap();

        let diff = get_git_diff(&temp_dir.path().join(directory)).unwrap();
        assert!(diff.contains("+new page"));
    }

    #[test]
    fn staged_diff_is_limited_to_the_subdirectory() {
        let (temp_dir, repo) = repo_with_feature_branch();
        let mut index = repo.index().unwrap();
        for file in FILES {
            fs::write(temp_dir.path().join(file), "third").unwrap();
            index.add_path(Path::new(file)).unwrap();
        }
        index.write().unwrap();

        let diff = get_git_diff(&temp_dir.path().join("app/[id]")).unwrap();
        assert_eq!(changed_files(&diff), ["app/[id]/page.txt"]);
        assert!(!diff.contains("Some changes are not staged"));

        let diff = get_git_diff(temp_dir.path()).unwrap();
        assert_eq!(changed_files(&diff).len(), FILES.len());
    }

    #[test]
    fn empty_staged_diff_notes_unstaged_changes() {
        let (temp_dir, _repo) = repo_with_feature_branch();
        let diff = get_git_diff(temp_dir.path()).unwrap();
        assert_eq!(diff, "no diff between HEAD and index");

        fs::write(temp_dir.path().join("app/[id]/page.txt"), "unstaged").unwrap();
        let diff = get_git_diff(temp_dir.path()).unwrap();
        assert_eq!(
            diff,
            "no diff between HEAD and index\nNote: Some changes are not staged."
        );
    }

    #[test]
    fn staged_and_branch_diffs_preserve_indentation_changes() {
        let (temp_dir, repo) = repo_with_feature_branch();
        commit_files(&repo, "if ready:\n    prepare()\nsend()\n");
        let updated = "if ready:\n    prepare()\n    send()\n";
        let subdirectory = temp_dir.path().join("app/[id]");
        fs::write(subdirectory.join("page.txt"), updated).unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("app/[id]/page.txt")).unwrap();
        index.write().unwrap();
        let staged = get_git_diff(&subdirectory).unwrap();

        commit_files(&repo, updated);
        let branch = get_git_diff_between_branches(&subdirectory, "HEAD^", "HEAD").unwrap();
        for diff in [staged, branch] {
            assert!(diff.contains("-send()\n+    send()\n"), "{diff}");
        }
    }

    #[test]
    fn branch_diff_is_limited_to_the_subdirectory() {
        let (temp_dir, _repo) = repo_with_feature_branch();
        let subdirectory = temp_dir.path().join("app/[id]");

        let diff = get_git_diff_between_branches(&subdirectory, "master", "feature").unwrap();
        assert_eq!(changed_files(&diff), ["app/[id]/page.txt"]);

        // The traversal of the subdirectory looks its files up in this set
        let paths = get_git_diff_file_paths(&subdirectory, "master", "feature").unwrap();
        assert_eq!(paths, HashSet::from([PathBuf::from("page.txt")]));
    }

    #[test]
    fn log_is_available_in_the_subdirectory() {
        let (temp_dir, _repo) = repo_with_feature_branch();
        let log = get_git_log(&temp_dir.path().join("app"), "master", "feature").unwrap();
        assert!(log.trim_end().ends_with(" - second"));
    }
}

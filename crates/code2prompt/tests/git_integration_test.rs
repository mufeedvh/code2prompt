//! Git repository discovery and ignore rules in generated prompts.

mod common;

use common::fixtures::git_test_env;
use common::{GitTestEnv, create_temp_file};
use rstest::rstest;

mod repository {
    use super::*;

    #[rstest]
    fn initialized(git_test_env: GitTestEnv) {
        assert!(git_test_env.dir.path().join(".git").is_dir());
    }

    #[rstest]
    fn respects_gitignore_by_default(git_test_env: GitTestEnv) {
        let output = git_test_env.prompt(&[]);
        assert!(output.contains("included.txt"));
        assert!(output.contains("Included file"));
        assert!(!output.contains("ignored.txt"));
        assert!(!output.contains("Ignored file"));
    }
}

mod no_ignore {
    use super::*;

    fn assert_git_rule_bypassed(env: &GitTestEnv, path: &str, content: &str) {
        create_temp_file(env.dir.path(), path, content);
        let filename = path.rsplit('/').next().unwrap();

        let default = env.prompt(&[]);
        assert!(default.contains("Included file"));
        assert!(!default.contains(filename), "{path} listed by default");
        assert!(!default.contains(content), "{path} read by default");

        let prompt = env.prompt(&["--no-ignore"]);
        assert!(prompt.contains("Included file"));
        assert!(prompt.contains(filename), "{path} missing from prompt");
        assert!(prompt.contains(content), "{path} content missing");
    }

    #[rstest]
    fn includes_gitignored_files(git_test_env: GitTestEnv) {
        let output = git_test_env.prompt(&["--no-ignore"]);
        assert!(output.contains("included.txt"));
        assert!(output.contains("Included file"));
        assert!(output.contains("ignored.txt"));
        assert!(output.contains("Ignored file"));
    }

    #[rstest]
    #[case::logs("*.log", "test.log", "Log file content")]
    #[case::directory("build/", "build/output.txt", "Build output")]
    #[case::temporary_files("*.tmp", "temp.tmp", "Temporary content")]
    fn repository_patterns(
        git_test_env: GitTestEnv,
        #[case] pattern: &str,
        #[case] path: &str,
        #[case] content: &str,
    ) {
        create_temp_file(git_test_env.dir.path(), ".gitignore", pattern);
        assert_git_rule_bypassed(&git_test_env, path, content);
    }

    #[rstest]
    fn global_ignore(git_test_env: GitTestEnv) {
        create_temp_file(git_test_env.home.path(), ".config/git/ignore", "*.dat");
        assert_git_rule_bypassed(&git_test_env, "kept.dat", "Global ignored content");
    }

    #[rstest]
    fn local_exclude(git_test_env: GitTestEnv) {
        create_temp_file(
            git_test_env.dir.path(),
            ".git/info/exclude",
            "local_only.txt",
        );
        assert_git_rule_bypassed(&git_test_env, "local_only.txt", "Local excluded content");
    }

    #[rstest]
    fn log_ignored_by_both_repository_and_user(git_test_env: GitTestEnv) {
        create_temp_file(git_test_env.dir.path(), ".gitignore", "*.log");
        create_temp_file(git_test_env.home.path(), ".config/git/ignore", "*.log");
        assert_git_rule_bypassed(&git_test_env, "test.log", "Log file content");
    }

    #[rstest]
    fn custom_global_excludes_file(git_test_env: GitTestEnv) {
        let home = git_test_env.home.path();
        create_temp_file(
            home,
            ".gitconfig",
            "[core]\n    excludesFile = ~/custom-ignore",
        );
        create_temp_file(home, "custom-ignore", "*.log");
        assert_git_rule_bypassed(&git_test_env, "debug.log", "Custom ignored content");
    }

    #[rstest]
    fn preserves_non_git_filters(git_test_env: GitTestEnv) {
        let root = git_test_env.dir.path();
        create_temp_file(root, ".ignore", "private.txt");
        create_temp_file(root, "private.txt", "Private content");
        create_temp_file(root, ".hidden", "Hidden content");
        create_temp_file(root, "excluded.txt", "Explicitly excluded content");

        let prompt = git_test_env.prompt(&["--no-ignore", "--exclude", "excluded.txt"]);
        assert!(prompt.contains("Ignored file"));
        for content in [
            "Private content",
            "Hidden content",
            "Explicitly excluded content",
        ] {
            assert!(!prompt.contains(content), "Unexpected content: {content}");
        }
    }
}

use code2prompt_core::sort::FileSortMethod;
use rstest::rstest;

mod files {
    use super::*;
    use code2prompt_core::path::{EntryMetadata, FileEntry};
    use code2prompt_core::sort::sort_files;

    #[rstest]
    #[case::name_asc(Some(FileSortMethod::NameAsc), ["alpha.txt", "beta.txt", "zeta.txt"])]
    #[case::name_desc(Some(FileSortMethod::NameDesc), ["zeta.txt", "beta.txt", "alpha.txt"])]
    #[case::date_asc(Some(FileSortMethod::DateAsc), ["beta.txt", "zeta.txt", "alpha.txt"])]
    #[case::date_desc(Some(FileSortMethod::DateDesc), ["alpha.txt", "zeta.txt", "beta.txt"])]
    #[case::none(None, ["zeta.txt", "alpha.txt", "beta.txt"])]
    fn order(#[case] method: Option<FileSortMethod>, #[case] expected: [&str; 3]) {
        let mut files =
            [("zeta.txt", 200), ("alpha.txt", 300), ("beta.txt", 100)].map(|(path, time)| {
                FileEntry {
                    path: path.to_string(),
                    extension: "txt".to_string(),
                    code: String::new(),
                    token_count: 0,
                    metadata: EntryMetadata {
                        is_dir: false,
                        is_symlink: false,
                    },
                    mod_time: Some(time),
                    entities: vec![],
                }
            });

        sort_files(&mut files, method);

        assert_eq!(files.map(|file| file.path), expected);
    }
}

mod tree {
    use super::*;
    use code2prompt_core::sort::sort_tree;
    use termtree::Tree;

    #[rstest]
    #[case::name_asc(Some(FileSortMethod::NameAsc), ["alpha", "beta", "zeta"])]
    #[case::name_desc(Some(FileSortMethod::NameDesc), ["zeta", "beta", "alpha"])]
    #[case::date_asc_falls_back_to_name(Some(FileSortMethod::DateAsc), ["alpha", "beta", "zeta"])]
    #[case::none(None, ["zeta", "alpha", "beta"])]
    fn order(#[case] method: Option<FileSortMethod>, #[case] expected: [&str; 3]) {
        let mut tree = Tree::new("root");
        tree.leaves.extend(["zeta", "alpha", "beta"].map(Tree::new));

        sort_tree(&mut tree, method);

        let names: Vec<_> = tree.leaves.iter().map(|node| node.root).collect();
        assert_eq!(names, expected);
    }
}

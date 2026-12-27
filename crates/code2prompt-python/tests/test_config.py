"""Tests for direct bindings of core configuration types."""

import code2prompt_rs
import pytest
from code2prompt_rs import (
    Code2PromptConfig,
    Code2PromptSession,
    FileProcessorsConfig,
    FileSortMethod,
    IpynbProcessorConfig,
    OutputFormat,
    TokenFormat,
    TokenizerType,
)


def test_core_defaults_are_exposed(project):
    config = Code2PromptConfig(project)

    assert config.path == project
    assert config.include_patterns == []
    assert config.exclude_patterns == []
    assert config.output_format == OutputFormat.Markdown
    assert config.encoding == TokenizerType.Cl100kBase
    assert config.token_format == TokenFormat.Raw
    assert config.sort_method is None
    assert config.processors.ipynb.max_code_cells == 3
    assert config.processors.ipynb.include_outputs is False
    assert config.processors.ipynb.include_markdown is False
    assert config.max_file_size == 10 * 1024 * 1024


def test_all_user_facing_core_options_round_trip_through_session(project):
    processors = FileProcessorsConfig(
        ipynb=IpynbProcessorConfig(
            max_code_cells=7,
            include_outputs=True,
            include_markdown=True,
        )
    )
    config = Code2PromptConfig(
        str(project),
        include_patterns=["**/*.py"],
        exclude_patterns=["**/tests/**"],
        line_numbers=True,
        absolute_path=True,
        full_directory_tree=True,
        no_codeblock=True,
        follow_symlinks=True,
        hidden=True,
        no_ignore=True,
        sort_method=FileSortMethod.NameDesc,
        output_format=OutputFormat.Xml,
        custom_template="custom-template-path",
        encoding=TokenizerType.O200kBase,
        token_format=TokenFormat.Format,
        diff_enabled=True,
        diff_branches=("main", "feature"),
        log_branches=("main", "feature"),
        template_name="custom",
        template_str="{{absolute_code_path}}",
        user_variables={"audience": "maintainers"},
        token_map_enabled=True,
        deselected=True,
        processors=processors,
        max_file_size=4096,
    )

    snapshot = Code2PromptSession(config).config
    assert snapshot.include_patterns == ["**/*.py"]
    assert snapshot.exclude_patterns == ["**/tests/**"]
    assert snapshot.line_numbers is True
    assert snapshot.absolute_path is True
    assert snapshot.full_directory_tree is True
    assert snapshot.no_codeblock is True
    assert snapshot.follow_symlinks is True
    assert snapshot.hidden is True
    assert snapshot.no_ignore is True
    assert snapshot.sort_method == FileSortMethod.NameDesc
    assert snapshot.output_format == OutputFormat.Xml
    assert snapshot.custom_template == "custom-template-path"
    assert snapshot.encoding == TokenizerType.O200kBase
    assert snapshot.token_format == TokenFormat.Format
    assert snapshot.diff_enabled is True
    assert snapshot.diff_branches == ("main", "feature")
    assert snapshot.log_branches == ("main", "feature")
    assert snapshot.template_name == "custom"
    assert snapshot.template_str == "{{absolute_code_path}}"
    assert snapshot.user_variables == {"audience": "maintainers"}
    assert snapshot.token_map_enabled is True
    assert snapshot.deselected is True
    assert snapshot.processors.ipynb.max_code_cells == 7
    assert snapshot.max_file_size == 4096


def test_configuration_requires_native_enums(project):
    with pytest.raises(TypeError):
        Code2PromptConfig(str(project), output_format="xml")


def test_max_file_size_none_and_zero_semantics(tmp_path):
    (tmp_path / "small.txt").write_text("12345", encoding="utf-8")
    (tmp_path / "large.txt").write_text("123456", encoding="utf-8")

    capped = Code2PromptConfig(str(tmp_path), max_file_size=5)
    capped_session = Code2PromptSession(capped)
    assert capped_session.config.max_file_size == 5
    capped_session.load_codebase()
    assert [f.path for f in capped_session.data.files] == ["small.txt"]

    zero_cap = Code2PromptConfig(str(tmp_path), max_file_size=0)
    zero_session = Code2PromptSession(zero_cap)
    assert zero_session.config.max_file_size == 0
    zero_session.load_codebase()
    assert zero_session.data.files == []

    unlimited = Code2PromptConfig(str(tmp_path), max_file_size=None)
    unlimited_session = Code2PromptSession(unlimited)
    assert unlimited_session.config.max_file_size is None
    unlimited_session.load_codebase()
    assert sorted(f.path for f in unlimited_session.data.files) == [
        "large.txt",
        "small.txt",
    ]


def test_removed_v3_facade_is_not_exported():
    assert not hasattr(code2prompt_rs, "Code2Prompt")
    assert hasattr(code2prompt_rs, "Code2PromptConfig")
    assert hasattr(code2prompt_rs, "Code2PromptSession")

//! Command metadata and classification system.
//!
//! # IMPORTANT SYNCHRONIZATION REQUIREMENT
//!
//! This module MUST be kept in sync with `main.rs`'s `Commands` enum.
//! When adding a new command to `main.rs`:
//! 1. Add a corresponding builtin constant in the `builtins` module below
//! 2. Add an entry to `ALL_COMMANDS`
//! 3. Add an entry to the appropriate category list (e.g., `PROMPT_RENDERING_COMMANDS`)
//! 4. Update `main.rs`'s `Commands::metadata()` and `Commands::name()` methods
//!
//! # CATEGORY BOUNDARIES (ENFORCED BY TESTS)
//!
//! - `ConfigurationWriting`: ONLY `config` and `toggle` can write to starship config
//! - `ReadOnlyDiagnostic`: `bug-report`, `timings`, `explain`, `print-config` - read-only
//! - `PromptRendering`: `prompt`, `module`, `statusline` - render prompt output
//! - `ShellIntegration`: `init`, `completions` - shell integration scripts
//! - `Utility`: `preset`, `session`, `time` - miscellaneous utilities
//!
//! # SECURITY BOUNDARY
//!
//! The tests in this module enforce that:
//! - Only `config` and `toggle` are marked as `ConfigurationWriting`
//! - `ConfigurationWriting` is the ONLY category that implies config modification capability
//! - All diagnostic commands are read-only
//! - Prompt and shell commands are NOT in diagnostic category

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    ReadOnlyDiagnostic,
    PromptRendering,
    ConfigurationWriting,
    ShellIntegration,
    Utility,
}

/// Expected command names from `main.rs`'s `Commands` enum.
///
/// This list is used by tests to verify that `ALL_COMMANDS` contains
/// exactly the commands defined in `main.rs`. When adding a new command,
/// update both this list and `ALL_COMMANDS`.
///
/// Generated from: `src/main.rs:66-163` (Commands enum)
pub const EXPECTED_COMMAND_NAMES: &[&str] = &[
    "bug-report",
    "timings",
    "explain",
    "print-config",
    "config",
    "toggle",
    "prompt",
    "module",
    "statusline",
    "init",
    "completions",
    "preset",
    "session",
    "time",
    #[cfg(feature = "config-schema")]
    "config-schema",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandMetadata {
    pub kind: CommandKind,
    pub creates_context: bool,
    pub parses_config: bool,
    pub renders_modules: bool,
    pub can_write_files: bool,
}

impl CommandMetadata {
    pub const fn read_only_diagnostic(
        creates_context: bool,
        parses_config: bool,
        renders_modules: bool,
    ) -> Self {
        Self {
            kind: CommandKind::ReadOnlyDiagnostic,
            creates_context,
            parses_config,
            renders_modules,
            can_write_files: false,
        }
    }

    pub const fn configuration_writing() -> Self {
        Self {
            kind: CommandKind::ConfigurationWriting,
            creates_context: true,
            parses_config: true,
            renders_modules: false,
            can_write_files: true,
        }
    }

    pub const fn prompt_rendering(
        creates_context: bool,
        parses_config: bool,
        renders_modules: bool,
    ) -> Self {
        Self {
            kind: CommandKind::PromptRendering,
            creates_context,
            parses_config,
            renders_modules,
            can_write_files: false,
        }
    }

    pub const fn shell_integration() -> Self {
        Self {
            kind: CommandKind::ShellIntegration,
            creates_context: false,
            parses_config: false,
            renders_modules: false,
            can_write_files: false,
        }
    }

    pub const fn utility(
        creates_context: bool,
        parses_config: bool,
        renders_modules: bool,
        can_write_files: bool,
    ) -> Self {
        Self {
            kind: CommandKind::Utility,
            creates_context,
            parses_config,
            renders_modules,
            can_write_files,
        }
    }

    pub fn is_read_only_diagnostic(&self) -> bool {
        matches!(self.kind, CommandKind::ReadOnlyDiagnostic)
    }

    pub fn is_configuration_writing(&self) -> bool {
        matches!(self.kind, CommandKind::ConfigurationWriting)
    }

    pub fn is_prompt_rendering(&self) -> bool {
        matches!(self.kind, CommandKind::PromptRendering)
    }
}

pub mod builtins {
    use super::*;

    pub const BUG_REPORT: CommandMetadata = CommandMetadata::read_only_diagnostic(
        false,
        false,
        false,
    );

    pub const TIMINGS: CommandMetadata = CommandMetadata::read_only_diagnostic(
        true,
        true,
        true,
    );

    pub const EXPLAIN: CommandMetadata = CommandMetadata::read_only_diagnostic(
        true,
        true,
        true,
    );

    pub const PRINT_CONFIG: CommandMetadata = CommandMetadata::read_only_diagnostic(
        true,
        true,
        false,
    );

    pub const CONFIG: CommandMetadata = CommandMetadata::configuration_writing();

    pub const TOGGLE: CommandMetadata = CommandMetadata::configuration_writing();

    pub const PROMPT: CommandMetadata = CommandMetadata::prompt_rendering(
        true,
        true,
        true,
    );

    pub const MODULE: CommandMetadata = CommandMetadata::prompt_rendering(
        true,
        true,
        true,
    );

    pub const STATUSLINE: CommandMetadata = CommandMetadata::prompt_rendering(
        true,
        true,
        true,
    );

    pub const INIT: CommandMetadata = CommandMetadata::shell_integration();

    pub const COMPLETIONS: CommandMetadata = CommandMetadata::shell_integration();

    pub const PRESET: CommandMetadata = CommandMetadata::utility(
        false,
        false,
        false,
        true,
    );

    pub const SESSION: CommandMetadata = CommandMetadata::utility(
        false,
        false,
        false,
        false,
    );

    pub const TIME: CommandMetadata = CommandMetadata::utility(
        false,
        false,
        false,
        false,
    );

    #[cfg(feature = "config-schema")]
    pub const CONFIG_SCHEMA: CommandMetadata = CommandMetadata::read_only_diagnostic(
        false,
        false,
        false,
    );
}

pub const READ_ONLY_DIAGNOSTIC_COMMANDS: &[(&str, CommandMetadata)] = &[
    ("bug-report", builtins::BUG_REPORT),
    ("timings", builtins::TIMINGS),
    ("explain", builtins::EXPLAIN),
    ("print-config", builtins::PRINT_CONFIG),
    #[cfg(feature = "config-schema")]
    ("config-schema", builtins::CONFIG_SCHEMA),
];

pub const CONFIGURATION_WRITING_COMMANDS: &[(&str, CommandMetadata)] = &[
    ("config", builtins::CONFIG),
    ("toggle", builtins::TOGGLE),
];

pub const PROMPT_RENDERING_COMMANDS: &[(&str, CommandMetadata)] = &[
    ("prompt", builtins::PROMPT),
    ("module", builtins::MODULE),
    ("statusline", builtins::STATUSLINE),
];

pub const SHELL_INTEGRATION_COMMANDS: &[(&str, CommandMetadata)] = &[
    ("init", builtins::INIT),
    ("completions", builtins::COMPLETIONS),
];

pub const ALL_COMMANDS: &[(&str, CommandMetadata)] = &[
    ("bug-report", builtins::BUG_REPORT),
    ("timings", builtins::TIMINGS),
    ("explain", builtins::EXPLAIN),
    ("print-config", builtins::PRINT_CONFIG),
    ("config", builtins::CONFIG),
    ("toggle", builtins::TOGGLE),
    ("prompt", builtins::PROMPT),
    ("module", builtins::MODULE),
    ("statusline", builtins::STATUSLINE),
    ("init", builtins::INIT),
    ("completions", builtins::COMPLETIONS),
    ("preset", builtins::PRESET),
    ("session", builtins::SESSION),
    ("time", builtins::TIME),
    #[cfg(feature = "config-schema")]
    ("config-schema", builtins::CONFIG_SCHEMA),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn all_commands_have_unique_names() {
        let mut names = HashSet::new();
        for (name, _) in ALL_COMMANDS {
            assert!(
                names.insert(name),
                "Duplicate command name '{}' in ALL_COMMANDS",
                name
            );
        }
    }

    #[test]
    fn read_only_diagnostic_commands_cannot_write_files() {
        for (name, meta) in READ_ONLY_DIAGNOSTIC_COMMANDS {
            assert!(
                !meta.can_write_files,
                "Read-only diagnostic command '{}' should not be able to write files",
                name
            );
            assert!(
                meta.is_read_only_diagnostic(),
                "Command '{}' should be marked as read-only diagnostic",
                name
            );
        }
    }

    #[test]
    fn configuration_writing_commands_can_write_files() {
        for (name, meta) in CONFIGURATION_WRITING_COMMANDS {
            assert!(
                meta.can_write_files,
                "Configuration writing command '{}' should be able to write files",
                name
            );
            assert!(
                meta.is_configuration_writing(),
                "Command '{}' should be marked as configuration writing",
                name
            );
        }
    }

    #[test]
    fn only_config_and_toggle_are_configuration_writing_commands() {
        let config_writing_names: HashSet<_> = CONFIGURATION_WRITING_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for (name, meta) in ALL_COMMANDS {
            if meta.is_configuration_writing() {
                assert!(
                    config_writing_names.contains(name),
                    "Command '{}' is marked as configuration writing but not in CONFIGURATION_WRITING_COMMANDS list",
                    name
                );
            }
            if config_writing_names.contains(name) {
                assert!(
                    meta.is_configuration_writing(),
                    "Command '{}' is in CONFIGURATION_WRITING_COMMANDS list but not marked as configuration writing",
                    name
                );
            }
        }
    }

    #[test]
    fn config_writing_commands_are_only_config_and_toggle() {
        let expected = &["config", "toggle"];
        let actual: Vec<_> = CONFIGURATION_WRITING_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        assert_eq!(
            expected.len(),
            actual.len(),
            "Expected {} config writing commands, got {}",
            expected.len(),
            actual.len()
        );

        for name in expected {
            assert!(
                actual.contains(name),
                "Expected config writing command '{}' not found",
                name
            );
        }
    }

    #[test]
    fn no_other_commands_can_write_config_files() {
        let config_writing_names: HashSet<_> = CONFIGURATION_WRITING_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for (name, meta) in ALL_COMMANDS {
            if !config_writing_names.contains(name) {
                assert!(
                    !meta.is_configuration_writing(),
                    "Command '{}' should not be marked as configuration writing",
                    name
                );
            }
        }
    }

    #[test]
    fn bug_report_does_not_create_context_or_parse_config() {
        let meta = builtins::BUG_REPORT;
        assert!(!meta.creates_context, "bug-report should not create Context");
        assert!(!meta.parses_config, "bug-report should not parse config");
        assert!(!meta.renders_modules, "bug-report should not render modules");
    }

    #[test]
    fn four_diagnostic_commands_are_read_only() {
        let expected_diagnostic_commands = &[
            "bug-report",
            "timings",
            "explain",
            "print-config",
            #[cfg(feature = "config-schema")]
            "config-schema",
        ];

        let actual: HashSet<_> = READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for name in expected_diagnostic_commands {
            assert!(
                actual.contains(name),
                "Expected diagnostic command '{}' not found in READ_ONLY_DIAGNOSTIC_COMMANDS",
                name
            );
        }
    }

    #[test]
    fn timings_and_explain_render_modules() {
        for (name, meta) in &[
            ("timings", builtins::TIMINGS),
            ("explain", builtins::EXPLAIN),
        ] {
            assert!(
                meta.creates_context,
                "{} should create Context",
                name
            );
            assert!(
                meta.parses_config,
                "{} should parse config",
                name
            );
            assert!(
                meta.renders_modules,
                "{} should render modules",
                name
            );
        }
    }

    #[test]
    fn print_config_does_not_render_modules() {
        let meta = builtins::PRINT_CONFIG;
        assert!(meta.creates_context, "print-config should create Context");
        assert!(meta.parses_config, "print-config should parse config");
        assert!(!meta.renders_modules, "print-config should not render modules");
    }

    #[test]
    fn no_overlap_between_read_only_and_config_writing_commands() {
        let read_only_names: HashSet<_> = READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();
        
        let config_writing_names: HashSet<_> = CONFIGURATION_WRITING_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let intersection: Vec<_> = read_only_names
            .intersection(&config_writing_names)
            .collect();

        assert!(
            intersection.is_empty(),
            "Commands should not be both read-only and config-writing: {:?}",
            intersection
        );
    }

    #[test]
    fn all_read_only_diagnostic_commands_are_in_all_commands() {
        let all_names: HashSet<_> = ALL_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for (name, _) in READ_ONLY_DIAGNOSTIC_COMMANDS {
            assert!(
                all_names.contains(name),
                "Read-only diagnostic command '{}' not found in ALL_COMMANDS",
                name
            );
        }
    }

    #[test]
    fn all_config_writing_commands_are_in_all_commands() {
        let all_names: HashSet<_> = ALL_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for (name, _) in CONFIGURATION_WRITING_COMMANDS {
            assert!(
                all_names.contains(name),
                "Config writing command '{}' not found in ALL_COMMANDS",
                name
            );
        }
    }

    #[test]
    fn prompt_rendering_commands_have_correct_metadata() {
        for (name, meta) in PROMPT_RENDERING_COMMANDS {
            assert!(
                meta.is_prompt_rendering(),
                "Command '{}' should be marked as prompt rendering",
                name
            );
            assert!(
                meta.creates_context,
                "Prompt rendering command '{}' should create Context",
                name
            );
            assert!(
                meta.parses_config,
                "Prompt rendering command '{}' should parse config",
                name
            );
            assert!(
                meta.renders_modules,
                "Prompt rendering command '{}' should render modules",
                name
            );
            assert!(
                !meta.can_write_files,
                "Prompt rendering command '{}' should not write files",
                name
            );
        }
    }

    #[test]
    fn shell_integration_commands_are_lightweight() {
        for (name, meta) in SHELL_INTEGRATION_COMMANDS {
            assert!(
                !meta.creates_context,
                "Shell integration command '{}' should not create Context",
                name
            );
            assert!(
                !meta.parses_config,
                "Shell integration command '{}' should not parse config",
                name
            );
            assert!(
                !meta.renders_modules,
                "Shell integration command '{}' should not render modules",
                name
            );
            assert!(
                !meta.can_write_files,
                "Shell integration command '{}' should not write files",
                name
            );
        }
    }

    #[test]
    fn utility_commands_have_varying_capabilities() {
        let preset_meta = builtins::PRESET;
        assert!(preset_meta.can_write_files, "preset can write files when --output is used");
        assert!(!preset_meta.creates_context, "preset should not create Context");
        assert!(!preset_meta.parses_config, "preset should not parse config");
        assert!(!preset_meta.renders_modules, "preset should not render modules");

        let session_meta = builtins::SESSION;
        assert!(!session_meta.can_write_files, "session should not write files");
        assert!(!session_meta.creates_context, "session should not create Context");

        let time_meta = builtins::TIME;
        assert!(!time_meta.can_write_files, "time should not write files");
        assert!(!time_meta.creates_context, "time should not create Context");
    }

    #[test]
    fn diagnostic_commands_have_expected_characteristics() {
        let expected: &[(&str, bool, bool, bool)] = &[
            ("bug-report", false, false, false),
            ("timings", true, true, true),
            ("explain", true, true, true),
            ("print-config", true, true, false),
            #[cfg(feature = "config-schema")]
            ("config-schema", false, false, false),
        ];

        for (name, creates_ctx, parses_cfg, renders_mods) in expected {
            let meta = READ_ONLY_DIAGNOSTIC_COMMANDS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, m)| *m)
                .expect(&format!("Command '{}' not found in READ_ONLY_DIAGNOSTIC_COMMANDS", name));

            assert_eq!(
                meta.creates_context, *creates_ctx,
                "Command '{}' creates_context mismatch",
                name
            );
            assert_eq!(
                meta.parses_config, *parses_cfg,
                "Command '{}' parses_config mismatch",
                name
            );
            assert_eq!(
                meta.renders_modules, *renders_mods,
                "Command '{}' renders_modules mismatch",
                name
            );
            assert!(
                !meta.can_write_files,
                "Command '{}' should not write files",
                name
            );
        }
    }

    #[test]
    fn all_commands_are_classified() {
        for (name, meta) in ALL_COMMANDS {
            let is_classified = meta.is_read_only_diagnostic()
                || meta.is_configuration_writing()
                || meta.is_prompt_rendering()
                || matches!(meta.kind, CommandKind::ShellIntegration)
                || matches!(meta.kind, CommandKind::Utility);

            assert!(
                is_classified,
                "Command '{}' is not properly classified",
                name
            );
        }
    }

    #[test]
    fn command_metadata_consistency_check() {
        let mut metas_by_name: HashMap<&str, CommandMetadata> = HashMap::new();

        for (name, meta) in ALL_COMMANDS {
            metas_by_name.insert(*name, *meta);
        }

        for (name, meta) in READ_ONLY_DIAGNOSTIC_COMMANDS {
            let all_meta = metas_by_name.get(name).expect(
                &format!("Read-only command '{}' not in ALL_COMMANDS", name)
            );
            assert_eq!(
                meta, all_meta,
                "Metadata mismatch for read-only command '{}'",
                name
            );
        }

        for (name, meta) in CONFIGURATION_WRITING_COMMANDS {
            let all_meta = metas_by_name.get(name).expect(
                &format!("Config writing command '{}' not in ALL_COMMANDS", name)
            );
            assert_eq!(
                meta, all_meta,
                "Metadata mismatch for config writing command '{}'",
                name
            );
        }

        for (name, meta) in PROMPT_RENDERING_COMMANDS {
            let all_meta = metas_by_name.get(name).expect(
                &format!("Prompt rendering command '{}' not in ALL_COMMANDS", name)
            );
            assert_eq!(
                meta, all_meta,
                "Metadata mismatch for prompt rendering command '{}'",
                name
            );
        }

        for (name, meta) in SHELL_INTEGRATION_COMMANDS {
            let all_meta = metas_by_name.get(name).expect(
                &format!("Shell integration command '{}' not in ALL_COMMANDS", name)
            );
            assert_eq!(
                meta, all_meta,
                "Metadata mismatch for shell integration command '{}'",
                name
            );
        }
    }

    #[test]
    fn configuration_writing_implies_can_write_files() {
        for (name, meta) in ALL_COMMANDS {
            if meta.is_configuration_writing() {
                assert!(
                    meta.can_write_files,
                    "Configuration writing command '{}' should have can_write_files = true",
                    name
                );
            }
        }
    }

    #[test]
    fn read_only_diagnostic_implies_cannot_write_files() {
        for (name, meta) in ALL_COMMANDS {
            if meta.is_read_only_diagnostic() {
                assert!(
                    !meta.can_write_files,
                    "Read-only diagnostic command '{}' should have can_write_files = false",
                    name
                );
            }
        }
    }

    #[test]
    fn renders_modules_implies_creates_context_and_parses_config() {
        for (name, meta) in ALL_COMMANDS {
            if meta.renders_modules {
                assert!(
                    meta.creates_context,
                    "Command '{}' renders modules but does not create Context",
                    name
                );
                assert!(
                    meta.parses_config,
                    "Command '{}' renders modules but does not parse config",
                    name
                );
            }
        }
    }

    #[test]
    fn parses_config_implies_creates_context() {
        for (name, meta) in ALL_COMMANDS {
            if meta.parses_config {
                assert!(
                    meta.creates_context,
                    "Command '{}' parses config but does not create Context",
                    name
                );
            }
        }
    }

    #[test]
    fn all_commands_matches_expected_names() {
        let all_names: HashSet<_> = ALL_COMMANDS.iter().map(|(name, _)| *name).collect();
        let expected_names: HashSet<_> = EXPECTED_COMMAND_NAMES.iter().copied().collect();

        let missing: Vec<_> = expected_names.difference(&all_names).collect();
        let extra: Vec<_> = all_names.difference(&expected_names).collect();

        assert!(
            missing.is_empty(),
            "Commands in EXPECTED_COMMAND_NAMES but not in ALL_COMMANDS: {:?}\n\
             HINT: Add these commands to ALL_COMMANDS in command.rs",
            missing
        );
        assert!(
            extra.is_empty(),
            "Commands in ALL_COMMANDS but not in EXPECTED_COMMAND_NAMES: {:?}\n\
             HINT: Update EXPECTED_COMMAND_NAMES in command.rs or remove the extra entries",
            extra
        );
        assert_eq!(
            all_names.len(),
            expected_names.len(),
            "ALL_COMMANDS and EXPECTED_COMMAND_NAMES have different lengths"
        );
    }

    #[test]
    fn preset_can_write_files_but_is_not_configuration_writing() {
        let (preset_name, preset_meta) = ALL_COMMANDS
            .iter()
            .find(|(name, _)| *name == "preset")
            .expect("preset command not found");

        assert_eq!(preset_name, &"preset");
        assert!(
            preset_meta.can_write_files,
            "preset should have can_write_files = true (for --output flag)"
        );
        assert!(
            !preset_meta.is_configuration_writing(),
            "preset should NOT be marked as configuration writing"
        );
        assert!(
            matches!(preset_meta.kind, CommandKind::Utility),
            "preset should be in Utility category"
        );
    }

    #[test]
    fn configuration_writing_is_the_only_category_that_can_modify_config() {
        for (name, meta) in ALL_COMMANDS {
            if meta.is_configuration_writing() {
                assert!(
                    meta.can_write_files,
                    "Configuration writing command '{}' must have can_write_files = true",
                    name
                );
                assert!(
                    EXPECTED_CONFIG_WRITE_NAMES.contains(&name),
                    "Command '{}' is configuration writing but not in EXPECTED_CONFIG_WRITE_NAMES",
                    name
                );
            }
        }
    }

    #[test]
    fn prompt_commands_are_not_in_diagnostic_category() {
        let prompt_names: HashSet<_> = PROMPT_RENDERING_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let diagnostic_names: HashSet<_> = READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let intersection: Vec<_> = prompt_names
            .intersection(&diagnostic_names)
            .collect();

        assert!(
            intersection.is_empty(),
            "Commands should not be both prompt-rendering and diagnostic: {:?}",
            intersection
        );

        for (name, meta) in PROMPT_RENDERING_COMMANDS {
            assert!(
                meta.is_prompt_rendering(),
                "Prompt command '{}' should be marked as prompt_rendering",
                name
            );
            assert!(
                !meta.is_read_only_diagnostic(),
                "Prompt command '{}' should NOT be marked as read_only_diagnostic",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Prompt command '{}' should NOT be marked as configuration_writing",
                name
            );
        }
    }

    #[test]
    fn shell_commands_are_not_in_diagnostic_category() {
        let shell_names: HashSet<_> = SHELL_INTEGRATION_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let diagnostic_names: HashSet<_> = READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let intersection: Vec<_> = shell_names
            .intersection(&diagnostic_names)
            .collect();

        assert!(
            intersection.is_empty(),
            "Commands should not be both shell-integration and diagnostic: {:?}",
            intersection
        );

        for (name, meta) in SHELL_INTEGRATION_COMMANDS {
            assert!(
                matches!(meta.kind, CommandKind::ShellIntegration),
                "Shell command '{}' should be in ShellIntegration category",
                name
            );
            assert!(
                !meta.is_read_only_diagnostic(),
                "Shell command '{}' should NOT be marked as read_only_diagnostic",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Shell command '{}' should NOT be marked as configuration_writing",
                name
            );
        }
    }

    #[test]
    fn exactly_two_configuration_writing_commands() {
        let config_writing: Vec<_> = ALL_COMMANDS
            .iter()
            .filter(|(_, meta)| meta.is_configuration_writing())
            .map(|(name, _)| *name)
            .collect();

        assert_eq!(
            config_writing.len(),
            2,
            "Expected exactly 2 configuration writing commands, got {}: {:?}",
            config_writing.len(),
            config_writing
        );

        assert!(
            config_writing.contains(&"config"),
            "config should be a configuration writing command"
        );
        assert!(
            config_writing.contains(&"toggle"),
            "toggle should be a configuration writing command"
        );
    }

    #[test]
    fn diagnostic_commands_include_all_expected() {
        let expected_diagnostic = &[
            "bug-report",
            "timings",
            "explain",
            "print-config",
            #[cfg(feature = "config-schema")]
            "config-schema",
        ];

        let actual: HashSet<_> = READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for name in expected_diagnostic {
            assert!(
                actual.contains(name),
                "Expected diagnostic command '{}' not found",
                name
            );
        }
    }

    #[test]
    fn no_command_is_in_multiple_primary_categories() {
        for (name, meta) in ALL_COMMANDS {
            let category_count = [
                meta.is_read_only_diagnostic(),
                meta.is_configuration_writing(),
                meta.is_prompt_rendering(),
                matches!(meta.kind, CommandKind::ShellIntegration),
                matches!(meta.kind, CommandKind::Utility),
            ]
            .iter()
            .filter(|&&x| x)
            .count();

            assert_eq!(
                category_count, 1,
                "Command '{}' should be in exactly one primary category",
                name
            );
        }
    }

    #[test]
    fn utility_commands_are_correctly_classified() {
        let utility_commands: Vec<_> = ALL_COMMANDS
            .iter()
            .filter(|(_, meta)| matches!(meta.kind, CommandKind::Utility))
            .map(|(name, _)| *name)
            .collect();

        let expected = &["preset", "session", "time"];

        for name in expected {
            assert!(
                utility_commands.contains(name),
                "Expected utility command '{}' not found",
                name
            );
        }

        for name in &utility_commands {
            let meta = ALL_COMMANDS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, m)| *m)
                .unwrap();

            assert!(
                !meta.is_read_only_diagnostic(),
                "Utility command '{}' should not be diagnostic",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Utility command '{}' should not be configuration writing",
                name
            );
            assert!(
                !meta.is_prompt_rendering(),
                "Utility command '{}' should not be prompt rendering",
                name
            );
        }
    }

    #[test]
    fn non_config_write_commands_are_not_marked_as_configuration_writing() {
        for &name in NON_CONFIG_WRITE_COMMANDS {
            let meta = ALL_COMMANDS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, m)| *m)
                .unwrap_or_else(|| panic!("Command '{}' not found in ALL_COMMANDS", name));

            assert!(
                !meta.is_configuration_writing(),
                "Command '{}' should NOT be marked as configuration_writing",
                name
            );

            if name != "preset" {
                assert!(
                    !meta.can_write_files,
                    "Command '{}' should have can_write_files = false",
                    name
                );
            }
        }
    }

    #[test]
    fn explicit_non_config_write_commands_cover_all_except_config_and_toggle() {
        let config_write_names: HashSet<_> = EXPECTED_CONFIG_WRITE_NAMES
            .iter()
            .copied()
            .collect();

        let non_config_write_names: HashSet<_> = NON_CONFIG_WRITE_COMMANDS
            .iter()
            .copied()
            .collect();

        for (name, _) in ALL_COMMANDS {
            if config_write_names.contains(name) {
                assert!(
                    !non_config_write_names.contains(name),
                    "Command '{}' is in both EXPECTED_CONFIG_WRITE_NAMES and NON_CONFIG_WRITE_COMMANDS",
                    name
                );
            } else {
                assert!(
                    non_config_write_names.contains(name),
                    "Command '{}' is not in NON_CONFIG_WRITE_COMMANDS - add it to ensure it's not accidentally marked as configuration writing",
                    name
                );
            }
        }
    }

    #[test]
    fn four_key_diagnostic_commands_are_read_only() {
        let critical_diagnostic_commands = &[
            ("bug-report", CommandKind::ReadOnlyDiagnostic, false, false, false),
            ("timings", CommandKind::ReadOnlyDiagnostic, true, true, true),
            ("explain", CommandKind::ReadOnlyDiagnostic, true, true, true),
            ("print-config", CommandKind::ReadOnlyDiagnostic, true, true, false),
        ];

        for (name, expected_kind, creates_ctx, parses_cfg, renders_mods) in critical_diagnostic_commands {
            let meta = ALL_COMMANDS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, m)| *m)
                .unwrap_or_else(|| panic!("Command '{}' not found", name));

            assert_eq!(
                meta.kind, *expected_kind,
                "Command '{}' kind mismatch",
                name
            );
            assert!(
                meta.is_read_only_diagnostic(),
                "Command '{}' should be read_only_diagnostic",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Command '{}' should NOT be configuration_writing",
                name
            );
            assert!(
                !meta.can_write_files,
                "Command '{}' should have can_write_files = false",
                name
            );
            assert_eq!(
                meta.creates_context, *creates_ctx,
                "Command '{}' creates_context mismatch",
                name
            );
            assert_eq!(
                meta.parses_config, *parses_cfg,
                "Command '{}' parses_config mismatch",
                name
            );
            assert_eq!(
                meta.renders_modules, *renders_mods,
                "Command '{}' renders_modules mismatch",
                name
            );
        }
    }

    #[test]
    fn prompt_rendering_commands_are_not_configuration_writing() {
        let prompt_commands = &["prompt", "module", "statusline"];

        for &name in prompt_commands {
            let meta = ALL_COMMANDS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, m)| *m)
                .unwrap_or_else(|| panic!("Command '{}' not found", name));

            assert!(
                meta.is_prompt_rendering(),
                "Command '{}' should be prompt_rendering",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Command '{}' should NOT be configuration_writing",
                name
            );
            assert!(
                !meta.is_read_only_diagnostic(),
                "Command '{}' should NOT be read_only_diagnostic",
                name
            );
            assert!(
                !meta.can_write_files,
                "Command '{}' should have can_write_files = false",
                name
            );
        }
    }

    #[test]
    fn shell_integration_commands_are_not_configuration_writing() {
        let shell_commands = &["init", "completions"];

        for &name in shell_commands {
            let meta = ALL_COMMANDS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, m)| *m)
                .unwrap_or_else(|| panic!("Command '{}' not found", name));

            assert!(
                matches!(meta.kind, CommandKind::ShellIntegration),
                "Command '{}' should be ShellIntegration",
                name
            );
            assert!(
                !meta.is_configuration_writing(),
                "Command '{}' should NOT be configuration_writing",
                name
            );
            assert!(
                !meta.is_read_only_diagnostic(),
                "Command '{}' should NOT be read_only_diagnostic",
                name
            );
            assert!(
                !meta.is_prompt_rendering(),
                "Command '{}' should NOT be prompt_rendering",
                name
            );
            assert!(
                !meta.can_write_files,
                "Command '{}' should have can_write_files = false",
                name
            );
            assert!(
                !meta.creates_context,
                "Command '{}' should not create Context",
                name
            );
            assert!(
                !meta.parses_config,
                "Command '{}' should not parse config",
                name
            );
        }
    }

    #[test]
    fn preset_can_write_but_is_not_configuration_writing() {
        let meta = ALL_COMMANDS
            .iter()
            .find(|(n, _)| *n == "preset")
            .map(|(_, m)| *m)
            .unwrap();

        assert!(
            meta.can_write_files,
            "preset should have can_write_files = true (for --output flag)"
        );
        assert!(
            !meta.is_configuration_writing(),
            "preset should NOT be marked as configuration_writing"
        );
        assert!(
            matches!(meta.kind, CommandKind::Utility),
            "preset should be in Utility category"
        );
    }
}

/// Expected configuration-writing command names (for test validation).
/// ONLY these commands should be able to modify starship configuration files.
/// This list is used by tests to enforce the security boundary that prevents
/// other commands from accidentally being granted write access to config.
pub const EXPECTED_CONFIG_WRITE_NAMES: &[&str] = &["config", "toggle"];

/// Commands that are explicitly NOT configuration-writing commands.
/// These commands MUST NOT be able to modify starship configuration files.
/// This list is used by tests to ensure these commands are not accidentally
/// marked as configuration-writing.
///
/// Each command in this list is verified to:
/// - NOT have `is_configuration_writing() = true`
/// - NOT have `can_write_files = true` (except for special cases like 'preset')
/// - Be properly classified in their respective categories
pub const NON_CONFIG_WRITE_COMMANDS: &[&str] = &[
    "bug-report",
    "timings",
    "explain",
    "print-config",
    "prompt",
    "module",
    "statusline",
    "init",
    "completions",
    "preset",
    "session",
    "time",
    #[cfg(feature = "config-schema")]
    "config-schema",
];

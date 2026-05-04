#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    ReadOnlyDiagnostic,
    PromptRendering,
    ConfigurationWriting,
    ShellIntegration,
    Utility,
}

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
}

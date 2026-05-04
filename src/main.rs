#![warn(clippy::disallowed_methods)]

use clap::crate_authors;
use std::io;
use std::path::PathBuf;
use std::time::SystemTime;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::generate;
use rand::RngExt;
use starship::context::{Context, Properties, Target};
use starship::module::ALL_MODULES;
use starship::{bug_report, command, configure, init, logger, num_rayon_threads, print, shadow};

#[derive(Parser, Debug)]
#[clap(
    author=crate_authors!(),
    version=shadow::PKG_VERSION,
    long_version=shadow::CLAP_LONG_VERSION,
    about="The cross-shell prompt for astronauts. ☄🌌️",
    subcommand_required=true,
    arg_required_else_help=true,
)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CompletionShell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    #[clap(name = "powershell", alias = "pwsh", alias = "power-shell")]
    PowerShell,
    Zsh,
}

fn generate_shell(shell: impl clap_complete::Generator) {
    generate(
        shell,
        &mut Cli::command(),
        "starship",
        &mut io::stdout().lock(),
    );
}

fn generate_completions(shell: CompletionShell) {
    match shell {
        CompletionShell::Bash => generate_shell(clap_complete::Shell::Bash),
        CompletionShell::Elvish => generate_shell(clap_complete::Shell::Elvish),
        CompletionShell::Fish => generate_shell(clap_complete::Shell::Fish),
        CompletionShell::PowerShell => generate_shell(clap_complete::Shell::PowerShell),
        CompletionShell::Zsh => generate_shell(clap_complete::Shell::Zsh),
        CompletionShell::Nushell => generate_shell(clap_complete_nushell::Nushell),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Statuslines {
    #[clap(alias = "claude")]
    ClaudeCode,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a pre-populated GitHub issue with information about your configuration
    BugReport,
    /// Generate starship shell completions for your shell to stdout
    Completions {
        #[clap(value_enum)]
        shell: CompletionShell,
    },
    /// Edit the starship configuration
    Config {
        /// Configuration key to edit
        #[clap(requires = "value")]
        name: Option<String>,
        /// Value to place into that key
        value: Option<String>,
    },
    /// Explains the currently showing modules
    Explain(Properties),
    ///  Prints the shell function used to execute starship
    Init {
        shell: String,
        #[clap(long)]
        print_full_init: bool,
    },
    ///  Prints a specific prompt module
    Module {
        /// The name of the module to be printed
        #[clap(required_unless_present("list"))]
        name: Option<String>,
        /// List out all supported modules
        #[clap(short, long)]
        list: bool,
        #[clap(flatten)]
        properties: Properties,
    },
    /// Prints a preset config
    Preset {
        /// The name of preset to be printed
        #[clap(required_unless_present("list"), value_enum)]
        name: Option<print::Preset>,
        /// Output the preset to a file instead of stdout
        #[clap(short, long, conflicts_with = "list")]
        output: Option<PathBuf>,
        /// List out all preset names
        #[clap(short, long)]
        list: bool,
    },
    /// Prints the computed starship configuration
    PrintConfig {
        /// Print the default instead of the computed config
        #[clap(short, long)]
        default: bool,
        /// Configuration keys to print
        name: Vec<String>,
    },
    /// Prints the full starship prompt
    Prompt {
        /// Print the right prompt (instead of the standard left prompt)
        #[clap(long)]
        right: bool,
        /// Print the prompt with the specified profile name (instead of the standard left prompt)
        #[clap(long, conflicts_with = "right")]
        profile: Option<String>,
        /// Print the continuation prompt (instead of the standard left prompt)
        #[clap(long, conflicts_with = "right", conflicts_with = "profile")]
        continuation: bool,
        #[clap(flatten)]
        properties: Properties,
    },
    /// Generate random session key
    Session,
    /// Prints the statusline with a specific profile
    Statusline {
        /// The statusline provider to use
        provider: Statuslines,
        #[clap(long)]
        profile: Option<String>,
        #[clap(flatten)]
        properties: Properties,
    },
    /// Prints time in milliseconds
    #[clap(hide = true)]
    Time,
    /// Prints timings of all active modules
    Timings(Properties),
    /// Toggle a given starship module
    Toggle {
        /// The name of the module to be toggled
        name: String,
        /// The key of the config to be toggled
        #[clap(default_value = "disabled")]
        value: String,
    },
    #[cfg(feature = "config-schema")]
    /// Generate a schema for the starship configuration as JSON-schema
    ConfigSchema,
}

impl Commands {
    pub const fn metadata(&self) -> command::CommandMetadata {
        match self {
            Commands::BugReport => command::builtins::BUG_REPORT,
            Commands::Timings(_) => command::builtins::TIMINGS,
            Commands::Explain(_) => command::builtins::EXPLAIN,
            Commands::PrintConfig { .. } => command::builtins::PRINT_CONFIG,
            Commands::Config { .. } => command::builtins::CONFIG,
            Commands::Toggle { .. } => command::builtins::TOGGLE,
            Commands::Prompt { .. } => command::builtins::PROMPT,
            Commands::Module { .. } => command::builtins::MODULE,
            Commands::Statusline { .. } => command::builtins::STATUSLINE,
            Commands::Init { .. } => command::builtins::INIT,
            Commands::Completions { .. } => command::builtins::COMPLETIONS,
            Commands::Preset { .. } => command::builtins::PRESET,
            Commands::Session => command::builtins::SESSION,
            Commands::Time => command::builtins::TIME,
            #[cfg(feature = "config-schema")]
            Commands::ConfigSchema => command::builtins::CONFIG_SCHEMA,
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Commands::BugReport => "bug-report",
            Commands::Timings(_) => "timings",
            Commands::Explain(_) => "explain",
            Commands::PrintConfig { .. } => "print-config",
            Commands::Config { .. } => "config",
            Commands::Toggle { .. } => "toggle",
            Commands::Prompt { .. } => "prompt",
            Commands::Module { .. } => "module",
            Commands::Statusline { .. } => "statusline",
            Commands::Init { .. } => "init",
            Commands::Completions { .. } => "completions",
            Commands::Preset { .. } => "preset",
            Commands::Session => "session",
            Commands::Time => "time",
            #[cfg(feature = "config-schema")]
            Commands::ConfigSchema => "config-schema",
        }
    }
}

fn main() {
    // Configure the current terminal on windows to support ANSI escape sequences.
    #[cfg(windows)]
    let _ = nu_ansi_term::enable_ansi_support();
    logger::init();
    init_global_threadpool();

    // Delete old log files
    rayon::spawn(|| {
        let log_dir = logger::get_log_dir();
        logger::cleanup_log_files(log_dir);
    });

    let args = match Cli::try_parse() {
        Ok(args) => args,
        Err(e) => {
            // if the error is not printed to stderr, this means it was not really
            // an error but rather some information is going to be listed, therefore
            // we won't print the arguments passed
            let is_info_only = !e.use_stderr();
            // print the error and void panicking in case of stdout/stderr closing unexpectedly
            let _ = e.print();
            // if there was no mistake by the user and we're only going to display information,
            // we won't put arguments or exit with non-zero code
            let exit_code = if is_info_only {
                0
            } else {
                use io::Write;

                // print the arguments
                // avoid panicking in case of stderr closing
                let mut stderr = io::stderr();
                let _ = writeln!(
                    stderr,
                    "\nNOTE:\n    passed arguments: {:?}",
                    // collect into a vec to format args as a slice
                    std::env::args().skip(1).collect::<Vec<_>>()
                );
                // clap exits with status 2 on error:
                //  https://docs.rs/clap/latest/clap/struct.Error.html#method.exit
                2
            };

            std::process::exit(exit_code);
        }
    };
    log::trace!("Parsed arguments: {args:#?}");

    match args.command {
        Commands::Init {
            shell,
            print_full_init,
        } => {
            if print_full_init {
                init::init_main(&shell).expect("can't init_main");
            } else {
                init::init_stub(&shell).expect("can't init_stub");
            }
        }
        Commands::Prompt {
            properties,
            right,
            profile,
            continuation,
        } => {
            let target = match (right, profile, continuation) {
                (true, _, _) => Target::Right,
                (_, Some(profile_name), _) => Target::Profile(profile_name),
                (_, _, true) => Target::Continuation,
                (_, _, _) => Target::Main,
            };
            print::prompt(properties, target);
        }
        Commands::Module {
            name,
            list,
            properties,
        } => {
            if list {
                println!("Supported modules list");
                println!("----------------------");
                for modules in ALL_MODULES {
                    println!("{modules}");
                }
            }
            if let Some(module_name) = name {
                print::module(&module_name, properties);
            }
        }
        Commands::Preset { name, list, output } => print::preset_command(name, output, list),
        Commands::Config { name, value } => {
            let context = Context::default();
            if let Some(name) = name {
                if let Some(value) = value {
                    configure::update_configuration(&context, &name, &value);
                }
            } else if let Err(reason) = configure::edit_configuration(&context, None) {
                eprintln!("Could not edit configuration: {reason}");
                std::process::exit(1);
            }
        }
        Commands::PrintConfig { default, name } => {
            configure::print_configuration(&Context::default(), default, &name);
        }
        Commands::Toggle { name, value } => {
            configure::toggle_configuration(&Context::default(), &name, &value);
        }
        Commands::BugReport => bug_report::create(),
        Commands::Time => {
            match SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .ok()
            {
                Some(time) => println!("{}", time.as_millis()),
                None => println!("{}", -1),
            }
        }
        Commands::Explain(props) => print::explain(props),
        Commands::Timings(props) => print::timings(props),
        Commands::Completions { shell } => generate_completions(shell),
        Commands::Session => println!(
            "{}",
            rand::rng()
                .sample_iter(rand::distr::Alphanumeric)
                .take(16)
                .map(char::from)
                .collect::<String>()
        ),
        Commands::Statusline {
            provider,
            profile,
            properties,
        } => {
            let profile = profile.unwrap_or_else(|| match provider {
                Statuslines::ClaudeCode => "claude-code".to_string(),
            });

            let target = Target::Profile(profile);
            print::prompt_with_claude_code(properties, target);
        }
        #[cfg(feature = "config-schema")]
        Commands::ConfigSchema => print::print_schema(),
    }
}

/// Initialize global `rayon` thread pool
fn init_global_threadpool() {
    rayon::ThreadPoolBuilder::new()
        .num_threads(num_rayon_threads())
        .build_global()
        .expect("Failed to initialize worker thread pool");
}

#[cfg(test)]
mod command_boundary_tests {
    use super::*;
    use clap::CommandFactory;
    use starship::command;
    use std::collections::HashSet;

    #[test]
    fn clap_subcommands_match_expected_names() {
        let cmd = Cli::command();
        let clap_names: HashSet<_> = cmd
            .get_subcommands()
            .map(|subcmd| subcmd.get_name())
            .collect();

        let expected_names: HashSet<_> = command::EXPECTED_COMMAND_NAMES
            .iter()
            .copied()
            .collect();

        let missing: Vec<_> = expected_names.difference(&clap_names).collect();
        let extra: Vec<_> = clap_names.difference(&expected_names).collect();

        assert!(
            missing.is_empty(),
            "Commands in EXPECTED_COMMAND_NAMES but not in clap Commands enum: {:?}\n\
             HINT: Add these variants to the Commands enum in main.rs",
            missing
        );
        assert!(
            extra.is_empty(),
            "Commands in clap Commands enum but not in EXPECTED_COMMAND_NAMES: {:?}\n\
             HINT: Add these to command.rs's EXPECTED_COMMAND_NAMES and ALL_COMMANDS",
            extra
        );
    }

    #[test]
    fn commands_name_method_matches_expected() {
        let all_command_names: HashSet<&str> = command::ALL_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        let expected_names: HashSet<_> = command::EXPECTED_COMMAND_NAMES
            .iter()
            .copied()
            .collect();

        assert_eq!(
            all_command_names, expected_names,
            "ALL_COMMANDS names must match EXPECTED_COMMAND_NAMES"
        );
    }

    #[test]
    fn only_config_and_toggle_are_configuration_writing() {
        let config_writing_from_metadata: HashSet<_> = command::ALL_COMMANDS
            .iter()
            .filter(|(_, meta)| meta.is_configuration_writing())
            .map(|(name, _)| *name)
            .collect();

        let expected = &["config", "toggle"];
        let expected_set: HashSet<_> = expected.iter().copied().collect();

        assert_eq!(
            config_writing_from_metadata, expected_set,
            "Only 'config' and 'toggle' should be marked as configuration_writing"
        );
    }

    #[test]
    fn verify_configuration_writing_commands_have_write_metadata() {
        for (name, meta) in command::ALL_COMMANDS {
            if meta.is_configuration_writing() {
                assert!(
                    meta.can_write_files,
                    "Configuration writing command '{}' must have can_write_files = true",
                    name
                );
            }
        }
    }

    #[test]
    fn diagnostic_commands_are_read_only() {
        let diagnostic_names: HashSet<_> = command::READ_ONLY_DIAGNOSTIC_COMMANDS
            .iter()
            .map(|(name, _)| *name)
            .collect();

        for (name, meta) in command::ALL_COMMANDS {
            if meta.is_read_only_diagnostic() {
                assert!(
                    diagnostic_names.contains(name),
                    "Command '{}' is marked read_only_diagnostic but not in READ_ONLY_DIAGNOSTIC_COMMANDS",
                    name
                );
                assert!(
                    !meta.can_write_files,
                    "Diagnostic command '{}' must not write files",
                    name
                );
            }
        }
    }

    fn all_commands_variants() -> Vec<Commands> {
        vec![
            Commands::BugReport,
            Commands::Completions {
                shell: CompletionShell::Bash,
            },
            Commands::Config {
                name: None,
                value: None,
            },
            Commands::Explain(Properties::default()),
            Commands::Init {
                shell: "bash".to_string(),
                print_full_init: false,
            },
            Commands::Module {
                name: None,
                list: false,
                properties: Properties::default(),
            },
            Commands::Preset {
                name: None,
                output: None,
                list: false,
            },
            Commands::PrintConfig {
                default: false,
                name: vec![],
            },
            Commands::Prompt {
                right: false,
                profile: None,
                continuation: false,
                properties: Properties::default(),
            },
            Commands::Session,
            Commands::Statusline {
                provider: Statuslines::ClaudeCode,
                profile: None,
                properties: Properties::default(),
            },
            Commands::Time,
            Commands::Timings(Properties::default()),
            Commands::Toggle {
                name: "status".to_string(),
                value: "disabled".to_string(),
            },
            #[cfg(feature = "config-schema")]
            Commands::ConfigSchema,
        ]
    }

    #[test]
    fn only_config_and_toggle_variants_have_write_metadata() {
        let commands = all_commands_variants();

        for cmd in &commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            if meta.is_configuration_writing() {
                assert!(
                    name == "config" || name == "toggle",
                    "Command '{}' has is_configuration_writing = true but should not",
                    name
                );
                assert!(
                    meta.can_write_files,
                    "Configuration writing command '{}' must have can_write_files = true",
                    name
                );
            } else {
                assert!(
                    name != "config" && name != "toggle",
                    "Command '{}' should have is_configuration_writing = true",
                    name
                );
            }
        }
    }

    #[test]
    fn commands_name_method_matches_metadata_name() {
        let commands = all_commands_variants();

        for cmd in &commands {
            let name_from_method = cmd.name();
            let meta = cmd.metadata();

            let expected_name = command::ALL_COMMANDS
                .iter()
                .find(|(_, m)| *m == meta)
                .map(|(n, _)| *n)
                .expect(&format!("Metadata for command '{}' not found in ALL_COMMANDS", name_from_method));

            assert_eq!(
                name_from_method, expected_name,
                "Command name mismatch: name() returns '{}' but ALL_COMMANDS has '{}'",
                name_from_method, expected_name
            );
        }
    }

    #[test]
    fn print_config_is_read_only_diagnostic() {
        let print_config = Commands::PrintConfig {
            default: false,
            name: vec![],
        };

        let meta = print_config.metadata();
        assert!(
            meta.is_read_only_diagnostic(),
            "print-config should be read_only_diagnostic"
        );
        assert!(
            !meta.is_configuration_writing(),
            "print-config should NOT be configuration_writing"
        );
        assert!(
            !meta.can_write_files,
            "print-config should have can_write_files = false"
        );
    }

    #[test]
    fn all_non_config_write_commands_have_correct_metadata() {
        let commands = all_commands_variants();
        let config_write_names: HashSet<_> = command::EXPECTED_CONFIG_WRITE_NAMES
            .iter()
            .copied()
            .collect();

        for cmd in &commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            if config_write_names.contains(&name) {
                assert!(
                    meta.is_configuration_writing(),
                    "Command '{}' should be configuration_writing",
                    name
                );
                assert!(
                    meta.can_write_files,
                    "Command '{}' should have can_write_files = true",
                    name
                );
            } else {
                assert!(
                    !meta.is_configuration_writing(),
                    "Command '{}' should NOT be configuration_writing",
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
    }

    #[test]
    fn diagnostic_commands_are_not_configuration_writing() {
        let diagnostic_commands = vec![
            (Commands::BugReport, "bug-report"),
            (Commands::Timings(Properties::default()), "timings"),
            (Commands::Explain(Properties::default()), "explain"),
            (
                Commands::PrintConfig {
                    default: false,
                    name: vec![],
                },
                "print-config",
            ),
        ];

        for (cmd, expected_name) in diagnostic_commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            assert_eq!(name, expected_name, "Command name mismatch");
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
        }
    }

    #[test]
    fn prompt_rendering_commands_are_not_configuration_writing() {
        let prompt_commands = vec![
            (
                Commands::Prompt {
                    right: false,
                    profile: None,
                    continuation: false,
                    properties: Properties::default(),
                },
                "prompt",
            ),
            (
                Commands::Module {
                    name: None,
                    list: false,
                    properties: Properties::default(),
                },
                "module",
            ),
            (
                Commands::Statusline {
                    provider: Statuslines::ClaudeCode,
                    profile: None,
                    properties: Properties::default(),
                },
                "statusline",
            ),
        ];

        for (cmd, expected_name) in prompt_commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            assert_eq!(name, expected_name, "Command name mismatch");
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
        let shell_commands = vec![
            (
                Commands::Init {
                    shell: "bash".to_string(),
                    print_full_init: false,
                },
                "init",
            ),
            (
                Commands::Completions {
                    shell: CompletionShell::Bash,
                },
                "completions",
            ),
        ];

        for (cmd, expected_name) in shell_commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            assert_eq!(name, expected_name, "Command name mismatch");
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
    fn only_config_and_toggle_are_configuration_writing_variants() {
        let commands = all_commands_variants();
        let mut config_writing_count = 0;

        for cmd in &commands {
            let meta = cmd.metadata();
            let name = cmd.name();

            if meta.is_configuration_writing() {
                config_writing_count += 1;
                assert!(
                    name == "config" || name == "toggle",
                    "Only 'config' and 'toggle' should be configuration_writing, but '{}' is also marked",
                    name
                );
                assert!(
                    meta.can_write_files,
                    "Command '{}' should have can_write_files = true",
                    name
                );
            }
        }

        assert_eq!(
            config_writing_count, 2,
            "Expected exactly 2 configuration writing commands, got {}",
            config_writing_count
        );
    }

    #[test]
    fn explicit_non_config_write_commands_from_command_rs_are_honored() {
        let commands = all_commands_variants();
        let config_write_names: HashSet<_> = command::EXPECTED_CONFIG_WRITE_NAMES
            .iter()
            .copied()
            .collect();
        let non_config_write_names: HashSet<_> = command::NON_CONFIG_WRITE_COMMANDS
            .iter()
            .copied()
            .collect();

        for cmd in &commands {
            let name = cmd.name();

            if config_write_names.contains(&name) {
                assert!(
                    !non_config_write_names.contains(&name),
                    "Command '{}' is in both EXPECTED_CONFIG_WRITE_NAMES and NON_CONFIG_WRITE_COMMANDS",
                    name
                );
            } else {
                assert!(
                    non_config_write_names.contains(&name),
                    "Command '{}' is not in NON_CONFIG_WRITE_COMMANDS - add it to command.rs to ensure it's not accidentally marked as configuration writing",
                    name
                );
            }
        }
    }

    #[test]
    fn command_metadata_matches_builtins() {
        let test_cases = vec![
            (Commands::BugReport, "bug-report", command::builtins::BUG_REPORT),
            (Commands::Timings(Properties::default()), "timings", command::builtins::TIMINGS),
            (Commands::Explain(Properties::default()), "explain", command::builtins::EXPLAIN),
            (
                Commands::PrintConfig {
                    default: false,
                    name: vec![],
                },
                "print-config",
                command::builtins::PRINT_CONFIG,
            ),
            (
                Commands::Config {
                    name: None,
                    value: None,
                },
                "config",
                command::builtins::CONFIG,
            ),
            (
                Commands::Toggle {
                    name: "status".to_string(),
                    value: "disabled".to_string(),
                },
                "toggle",
                command::builtins::TOGGLE,
            ),
            (
                Commands::Prompt {
                    right: false,
                    profile: None,
                    continuation: false,
                    properties: Properties::default(),
                },
                "prompt",
                command::builtins::PROMPT,
            ),
            (
                Commands::Module {
                    name: None,
                    list: false,
                    properties: Properties::default(),
                },
                "module",
                command::builtins::MODULE,
            ),
            (
                Commands::Statusline {
                    provider: Statuslines::ClaudeCode,
                    profile: None,
                    properties: Properties::default(),
                },
                "statusline",
                command::builtins::STATUSLINE,
            ),
            (
                Commands::Init {
                    shell: "bash".to_string(),
                    print_full_init: false,
                },
                "init",
                command::builtins::INIT,
            ),
            (
                Commands::Completions {
                    shell: CompletionShell::Bash,
                },
                "completions",
                command::builtins::COMPLETIONS,
            ),
        ];

        for (cmd, expected_name, expected_meta) in test_cases {
            let actual_name = cmd.name();
            let actual_meta = cmd.metadata();

            assert_eq!(actual_name, expected_name, "Command name mismatch");
            assert_eq!(
                actual_meta, expected_meta,
                "Metadata mismatch for command '{}'",
                expected_name
            );
        }
    }
}

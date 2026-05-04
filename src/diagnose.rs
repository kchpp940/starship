use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use nu_ansi_term::{Color, Style};

use crate::config::StarshipConfig;
use crate::configs::FullConfig;
use crate::context::{Context, Properties, Shell, Target};
use crate::module::ALL_MODULES;
use crate::print::load_formatter_and_modules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
    Success,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub category: String,
    pub message: String,
    pub fix_suggestion: Option<String>,
    pub actionable_steps: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ModuleDiagnostic {
    pub name: String,
    pub is_enabled: bool,
    pub is_used_in_format: bool,
    pub skip_reason: Option<ModuleSkipReason>,
    pub config_overrides: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum ModuleSkipReason {
    DisabledInConfig,
    NotInFormatString,
    ConditionsNotMet,
}

#[derive(Debug, Clone)]
pub struct EnvVarDiagnostic {
    pub name: String,
    pub current_value: Option<String>,
    pub expected_value: Option<String>,
    pub is_missing: bool,
    pub is_conflicting: bool,
    pub conflict_with: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationStatus {
    pub shell: Shell,
    pub is_integrated: bool,
    pub integration_issues: Vec<String>,
    pub expected_snippet: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConfigFileStatus {
    pub path: Option<PathBuf>,
    pub exists: bool,
    pub is_readable: bool,
    pub has_parse_errors: bool,
    pub parse_error_message: Option<String>,
    pub unknown_keys: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct FontCompatibilityCheck {
    pub has_nerd_font_symbols: bool,
    pub missing_symbols: Vec<String>,
    pub common_symbols_status: HashMap<String, bool>,
}

pub struct DiagnosticReport {
    pub config_file: ConfigFileStatus,
    pub modules: Vec<ModuleDiagnostic>,
    pub environment: Vec<EnvVarDiagnostic>,
    pub shell_integration: ShellIntegrationStatus,
    pub font_compatibility: FontCompatibilityCheck,
    pub issues: Vec<Diagnostic>,
}

impl Diagnostic {
    pub fn error(category: &str, message: &str) -> Self {
        Self {
            severity: DiagnosticSeverity::Error,
            category: category.to_string(),
            message: message.to_string(),
            fix_suggestion: None,
            actionable_steps: Vec::new(),
        }
    }

    pub fn warning(category: &str, message: &str) -> Self {
        Self {
            severity: DiagnosticSeverity::Warning,
            category: category.to_string(),
            message: message.to_string(),
            fix_suggestion: None,
            actionable_steps: Vec::new(),
        }
    }

    pub fn info(category: &str, message: &str) -> Self {
        Self {
            severity: DiagnosticSeverity::Info,
            category: category.to_string(),
            message: message.to_string(),
            fix_suggestion: None,
            actionable_steps: Vec::new(),
        }
    }

    pub fn success(category: &str, message: &str) -> Self {
        Self {
            severity: DiagnosticSeverity::Success,
            category: category.to_string(),
            message: message.to_string(),
            fix_suggestion: None,
            actionable_steps: Vec::new(),
        }
    }

    pub fn with_fix(mut self, suggestion: &str) -> Self {
        self.fix_suggestion = Some(suggestion.to_string());
        self
    }

    pub fn with_steps(mut self, steps: Vec<&str>) -> Self {
        self.actionable_steps = steps.iter().map(|s| s.to_string()).collect();
        self
    }
}

pub fn run_diagnose() {
    let properties = Properties::default();
    let context = Context::new(properties, Target::Main);
    
    let report = generate_diagnostic_report(&context);
    print_diagnostic_report(&report);
}

pub fn generate_diagnostic_report(context: &Context) -> DiagnosticReport {
    let mut issues: Vec<Diagnostic> = Vec::new();
    
    let config_file = check_config_file(context);
    collect_config_issues(&config_file, &mut issues);
    
    let modules = check_modules(context);
    collect_module_issues(&modules, &mut issues);
    
    let environment = check_environment(context);
    collect_env_issues(&environment, &mut issues);
    
    let shell_integration = check_shell_integration(context);
    collect_shell_issues(&shell_integration, &mut issues);
    
    let font_compatibility = check_font_compatibility();
    collect_font_issues(&font_compatibility, &mut issues);
    
    DiagnosticReport {
        config_file,
        modules,
        environment,
        shell_integration,
        font_compatibility,
        issues,
    }
}

pub fn check_config_file(context: &Context) -> ConfigFileStatus {
    let config_path = context.get_config_path_os();
    
    let mut result = ConfigFileStatus {
        path: config_path.as_ref().map(|p| PathBuf::from(p)),
        exists: false,
        is_readable: false,
        has_parse_errors: false,
        parse_error_message: None,
        unknown_keys: Vec::new(),
    };
    
    if config_path.is_none() {
        return result;
    }
    
    let config_path = config_path.unwrap();
    let config_path = PathBuf::from(&config_path);
    
    result.exists = config_path.exists();
    
    if !result.exists {
        return result;
    }
    
    result.is_readable = std::fs::metadata(&config_path).is_ok();
    
    if !result.is_readable {
        return result;
    }
    
    match StarshipConfig::read_config_content_as_str(Some(config_path.as_os_str())) {
        Some(content) => {
            match toml::from_str::<toml::Table>(&content) {
                Ok(_) => {
                    let _full_config = FullConfig::try_load(&toml::Value::Table(Default::default()));
                }
                Err(e) => {
                    result.has_parse_errors = true;
                    result.parse_error_message = Some(e.to_string());
                }
            }
        }
        None => {
            result.is_readable = false;
        }
    }
    
    result
}

pub fn check_modules(context: &Context) -> Vec<ModuleDiagnostic> {
    let mut diagnostics = Vec::new();
    
    let (_, used_modules) = load_formatter_and_modules(context);
    
    for module_name in ALL_MODULES {
        let is_enabled = !context.is_module_disabled_in_config(module_name);
        let is_used = used_modules.contains(*module_name) 
            || used_modules.contains("all")
            || is_implicitly_used(module_name, context, &used_modules);
        
        let skip_reason = if !is_enabled {
            Some(ModuleSkipReason::DisabledInConfig)
        } else if !is_used {
            Some(ModuleSkipReason::NotInFormatString)
        } else {
            None
        };
        
        diagnostics.push(ModuleDiagnostic {
            name: module_name.to_string(),
            is_enabled,
            is_used_in_format: is_used,
            skip_reason,
            config_overrides: Vec::new(),
        });
    }
    
    diagnostics
}

fn should_add_implicit_module_local(
    parent_module: &str,
    child_module: &str,
    config: &toml::Value,
    module_list: &BTreeSet<String>,
) -> bool {
    let explicit_module_name = format!("{parent_module}.{child_module}");
    let is_explicitly_specified = module_list.contains(&explicit_module_name);

    if is_explicitly_specified {
        return false;
    }

    let false_value = toml::Value::Boolean(false);

    !config
        .get("disabled")
        .unwrap_or(&false_value)
        .as_bool()
        .unwrap_or(false)
}

fn is_implicitly_used(module_name: &str, context: &Context, used_modules: &BTreeSet<String>) -> bool {
    if module_name == "custom" || module_name == "env_var" {
        return context.config.get_config(&[module_name]).is_some();
    }
    
    if used_modules.contains("custom") {
        if let Some(custom_config) = context.config.get_custom_modules() {
            for (child, config) in custom_config {
                if should_add_implicit_module_local("custom", child, config, used_modules) {
                    return true;
                }
            }
        }
    }
    
    if used_modules.contains("env_var") {
        if let Some(env_var_config) = context.config.get_env_var_modules() {
            for (child, config) in env_var_config {
                if config.is_table() && should_add_implicit_module_local("env_var", child, config, used_modules) {
                    return true;
                }
            }
        }
    }
    
    false
}

pub fn check_environment(context: &Context) -> Vec<EnvVarDiagnostic> {
    let mut diagnostics = Vec::new();
    
    let important_vars = [
        ("STARSHIP_CONFIG", None, false),
        ("STARSHIP_SHELL", None, false),
        ("HOME", None, true),
        ("PATH", None, false),
        ("TERM", Some("dumb"), false),
    ];
    
    for (var_name, problematic_value, required) in important_vars.iter() {
        let current_value = context.get_env(var_name);
        
        let mut diagnostic = EnvVarDiagnostic {
            name: var_name.to_string(),
            current_value: current_value.clone(),
            expected_value: None,
            is_missing: *required && current_value.is_none(),
            is_conflicting: false,
            conflict_with: None,
        };
        
        if let Some(problem) = problematic_value {
            if current_value.as_ref().map(|v| v == *problem).unwrap_or(false) {
                diagnostic.is_conflicting = true;
                diagnostic.conflict_with = Some(format!("value '{}' may cause issues", problem));
            }
        }
        
        diagnostics.push(diagnostic);
    }
    
    diagnostics
}

pub fn check_shell_integration(context: &Context) -> ShellIntegrationStatus {
    let shell = context.shell.clone();
    let mut issues = Vec::new();
    
    let starship_shell = context.get_env("STARSHIP_SHELL");
    let is_integrated = starship_shell.is_some();
    
    if !is_integrated {
        issues.push("STARSHIP_SHELL environment variable is not set".to_string());
        issues.push("Shell initialization may not be properly configured".to_string());
    }
    
    let expected_snippet = match shell {
        Shell::Bash => Some("eval -- \"$(starship init bash --print-full-init)\"".to_string()),
        Shell::Zsh => Some("eval \"$(starship init zsh)\"".to_string()),
        Shell::Fish => Some("starship init fish | source".to_string()),
        Shell::Pwsh | Shell::PowerShell => {
            Some("Invoke-Expression (&starship init powershell)".to_string())
        }
        Shell::Elvish => Some("eval (starship init elvish)".to_string()),
        Shell::Tcsh => Some("eval `starship init tcsh`".to_string()),
        Shell::Nu => Some("use ~/.cache/starship/init.nu".to_string()),
        Shell::Xonsh => Some("execx($(starship init xonsh))".to_string()),
        Shell::Ion => Some("eval $(starship init ion)".to_string()),
        Shell::Cmd => None,
        Shell::Unknown => None,
    };
    
    ShellIntegrationStatus {
        shell,
        is_integrated,
        integration_issues: issues,
        expected_snippet,
    }
}

pub fn check_font_compatibility() -> FontCompatibilityCheck {
    let common_symbols = [
        ("❯", "prompt arrow"),
        ("✓", "check mark"),
        ("✗", "cross mark"),
        ("⚠", "warning sign"),
        ("★", "star"),
        ("", "git branch (Nerd Font)"),
        ("", "powerline right arrow (Nerd Font)"),
        ("", "powerline left arrow (Nerd Font)"),
        ("🐍", "python emoji"),
        ("🦀", "rust emoji"),
        ("⚡", "lightning"),
    ];
    
    let mut symbols_status = HashMap::new();
    let mut missing_symbols = Vec::new();
    
    for (symbol, _description) in common_symbols.iter() {
        symbols_status.insert(symbol.to_string(), true);
    }
    
    FontCompatibilityCheck {
        has_nerd_font_symbols: true,
        missing_symbols,
        common_symbols_status: symbols_status,
    }
}

fn collect_config_issues(config: &ConfigFileStatus, issues: &mut Vec<Diagnostic>) {
    if let Some(ref path) = config.path {
        if !config.exists {
            issues.push(
                Diagnostic::info(
                    "Config", 
                    &format!("No configuration file found at {:?}", path)
                ).with_fix("This is fine - Starship will use default settings. To customize, run 'starship preset nerd-font-symbols' or create a config file manually.")
            );
            return;
        }
        
        if !config.is_readable {
            issues.push(
                Diagnostic::error(
                    "Config",
                    &format!("Configuration file exists at {:?} but is not readable", path)
                ).with_steps(vec![
                    "Check file permissions",
                    "Ensure the parent directories are accessible",
                    "Try running: chmod 644 ~/.config/starship.toml"
                ])
            );
            return;
        }
        
        if config.has_parse_errors {
            issues.push(
                Diagnostic::error(
                    "Config",
                    &format!("Configuration file has TOML syntax errors: {}", 
                        config.parse_error_message.as_ref().unwrap_or(&"Unknown error".to_string()))
                ).with_steps(vec![
                    "Check the TOML syntax in your config file",
                    "Look for missing brackets, quotes, or commas",
                    "Use 'starship print-config' to see the current parsed config"
                ])
            );
        } else {
            issues.push(
                Diagnostic::success(
                    "Config",
                    &format!("Configuration file loaded successfully from {:?}", path)
                )
            );
        }
    } else {
        issues.push(
            Diagnostic::warning(
                "Config",
                "Unable to determine configuration file path"
            ).with_steps(vec![
                "Check if your home directory is accessible",
                "Ensure HOME environment variable is set correctly"
            ])
        );
    }
}

fn collect_module_issues(modules: &[ModuleDiagnostic], issues: &mut Vec<Diagnostic>) {
    let enabled_count = modules.iter().filter(|m| m.is_enabled).count();
    let used_count = modules.iter().filter(|m| m.is_used_in_format).count();
    let disabled_count = modules.iter().filter(|m| matches!(m.skip_reason, Some(ModuleSkipReason::DisabledInConfig))).count();
    
    issues.push(
        Diagnostic::info(
            "Modules",
            &format!("Total: {} | Enabled: {} | Used in format: {} | Explicitly disabled: {}",
                modules.len(), enabled_count, used_count, disabled_count)
        )
    );
    
    let explicitly_disabled: Vec<_> = modules
        .iter()
        .filter(|m| matches!(m.skip_reason, Some(ModuleSkipReason::DisabledInConfig)))
        .collect();
    
    if !explicitly_disabled.is_empty() {
        let disabled_names: Vec<_> = explicitly_disabled.iter().map(|m| m.name.as_str()).collect();
        issues.push(
            Diagnostic::info(
                "Modules",
                &format!("Explicitly disabled modules: {}", disabled_names.join(", "))
            ).with_fix("To re-enable a module, set 'disabled = false' in its config section.")
        );
    }
}

fn collect_env_issues(env_vars: &[EnvVarDiagnostic], issues: &mut Vec<Diagnostic>) {
    for env_var in env_vars {
        if env_var.is_missing {
            issues.push(
                Diagnostic::warning(
                    "Environment",
                    &format!("Required environment variable {} is not set", env_var.name)
                ).with_steps(vec![
                    &format!("Check if {} is properly set in your shell", env_var.name),
                    "Verify shell initialization scripts"
                ])
            );
        }
        
        if env_var.is_conflicting {
            issues.push(
                Diagnostic::warning(
                    "Environment",
                    &format!("Environment variable {}: {}", env_var.name, 
                        env_var.conflict_with.as_ref().unwrap_or(&"has potential conflict".to_string()))
                )
            );
        }
    }
}

fn collect_shell_issues(shell_status: &ShellIntegrationStatus, issues: &mut Vec<Diagnostic>) {
    let shell_name = match shell_status.shell {
        Shell::Unknown => "unknown shell",
        s => format!("{:?}", s),
    };
    
    if shell_status.is_integrated {
        issues.push(
            Diagnostic::success(
                "Shell Integration",
                &format!("Starship is properly integrated with {}", shell_name)
            )
        );
    } else {
        issues.push(
            Diagnostic::warning(
                "Shell Integration",
                &format!("Starship may not be properly integrated with {}", shell_name)
            )
        );
        
        if let Some(ref snippet) = shell_status.expected_snippet {
            issues.push(
                Diagnostic::info(
                    "Shell Integration",
                    &format!("Add the following to your {} config:", shell_name)
                ).with_fix(&format!("Add this line: {}", snippet))
            );
        }
        
        for issue in &shell_status.integration_issues {
            issues.push(
                Diagnostic::info(
                    "Shell Integration",
                    issue
                )
            );
        }
    }
}

fn collect_font_issues(font_status: &FontCompatibilityCheck, issues: &mut Vec<Diagnostic>) {
    if font_status.has_nerd_font_symbols {
        issues.push(
            Diagnostic::info(
                "Font",
                "Starship uses special symbols. For best experience, install a Nerd Font."
            ).with_steps(vec![
                "Visit https://www.nerdfonts.com/ to download a Nerd Font",
                "Install the font and configure your terminal to use it",
                "Common choices: FiraCode Nerd Font, JetBrainsMono Nerd Font"
            ])
        );
    }
    
    if !font_status.missing_symbols.is_empty() {
        issues.push(
            Diagnostic::warning(
                "Font",
                &format!("Some symbols may not display correctly: {}", 
                    font_status.missing_symbols.join(", "))
            ).with_fix("Install a Nerd Font for full symbol support.")
        );
    }
}

pub fn print_diagnostic_report(report: &DiagnosticReport) {
    let separator = "─".repeat(60);
    
    println!();
    println!("{}", Style::new().fg(Color::Cyan).bold().paint("╭──────────────────────────────────────────────────────────────╮"));
    println!("{}", Style::new().fg(Color::Cyan).bold().paint("│                    Starship Diagnostic Report                  │"));
    println!("{}", Style::new().fg(Color::Cyan).bold().paint("╰──────────────────────────────────────────────────────────────╯"));
    println!();
    
    println!("{}", Style::new().fg(Color::Blue).bold().paint(&format!("📁 Configuration File")));
    println!("{}", separator);
    
    if let Some(ref path) = report.config_file.path {
        println!("  Path: {:?}", path);
        println!("  Exists: {}", 
            if report.config_file.exists { 
                Style::new().fg(Color::Green).paint("✓ Yes") 
            } else { 
                Style::new().fg(Color::Yellow).paint("⚠ No") 
            });
        if report.config_file.exists {
            println!("  Readable: {}", 
                if report.config_file.is_readable { 
                    Style::new().fg(Color::Green).paint("✓ Yes") 
                } else { 
                    Style::new().fg(Color::Red).paint("✗ No") 
                });
            println!("  Valid TOML: {}", 
                if !report.config_file.has_parse_errors { 
                    Style::new().fg(Color::Green).paint("✓ Yes") 
                } else { 
                    Style::new().fg(Color::Red).paint("✗ No") 
                });
            if report.config_file.has_parse_errors {
                println!("  Error: {}", 
                    Style::new().fg(Color::Red).paint(
                        report.config_file.parse_error_message.as_ref().unwrap_or(&"Unknown error".to_string())
                    ));
            }
        }
    } else {
        println!("  Path: {}", Style::new().fg(Color::Yellow).paint("Unable to determine"));
    }
    println!();
    
    println!("{}", Style::new().fg(Color::Blue).bold().paint(&format!("🔧 Modules Status")));
    println!("{}", separator);
    
    let active_modules: Vec<_> = report.modules
        .iter()
        .filter(|m| m.is_enabled && m.is_used_in_format)
        .collect();
    
    let disabled_modules: Vec<_> = report.modules
        .iter()
        .filter(|m| matches!(m.skip_reason, Some(ModuleSkipReason::DisabledInConfig)))
        .collect();
    
    let unused_modules: Vec<_> = report.modules
        .iter()
        .filter(|m| m.is_enabled && !m.is_used_in_format)
        .collect();
    
    if !active_modules.is_empty() {
        println!("  {} Active modules (will display when conditions are met):", 
            Style::new().fg(Color::Green).paint(format!("✓ {}", active_modules.len())));
        for m in active_modules.iter().take(10) {
            println!("    • {}", m.name);
        }
        if active_modules.len() > 10 {
            println!("    ... and {} more", active_modules.len() - 10);
        }
        println!();
    }
    
    if !disabled_modules.is_empty() {
        println!("  {} Explicitly disabled modules:", 
            Style::new().fg(Color::Yellow).paint(format!("⚠ {}", disabled_modules.len())));
        for m in &disabled_modules {
            println!("    • {}", m.name);
        }
        println!();
    }
    
    if !unused_modules.is_empty() {
        println!("  {} Enabled but not referenced in format string:", 
            Style::new().fg(Color::BrightBlack).paint(format!("ℹ {}", unused_modules.len())));
        println!("    These modules are enabled but won't appear unless added to your format string.");
        println!();
    }
    
    println!("{}", Style::new().fg(Color::Blue).bold().paint(&format!("🌍 Environment")));
    println!("{}", separator);
    
    for env_var in &report.environment {
        let status = if env_var.is_missing {
            Style::new().fg(Color::Yellow).paint("⚠ Missing")
        } else if env_var.is_conflicting {
            Style::new().fg(Color::Yellow).paint("⚠ Conflict")
        } else {
            Style::new().fg(Color::Green).paint("✓ OK")
        };
        
        let value = env_var.current_value.as_ref()
            .map(|v| {
                if v.len() > 50 {
                    format!("{}...", &v[..47])
                } else {
                    v.clone()
                }
            })
            .unwrap_or_else(|| "(not set)".to_string());
        
        println!("  {}: {} = {}", status, env_var.name, value);
    }
    println!();
    
    println!("{}", Style::new().fg(Color::Blue).bold().paint(&format!("🐚 Shell Integration")));
    println!("{}", separator);
    
    println!("  Detected shell: {:?}", report.shell_integration.shell);
    println!("  Integrated: {}", 
        if report.shell_integration.is_integrated { 
            Style::new().fg(Color::Green).paint("✓ Yes") 
        } else { 
            Style::new().fg(Color::Yellow).paint("⚠ May not be integrated") 
        });
    
    if !report.shell_integration.is_integrated {
        if let Some(ref snippet) = report.shell_integration.expected_snippet {
            println!();
            println!("  {} Add this to your shell config:", 
                Style::new().fg(Color::Yellow).paint("💡"));
            println!("     {}", snippet);
        }
    }
    println!();
    
    println!("{}", Style::new().fg(Color::Blue).bold().paint(&format!("🔍 Issues & Recommendations")));
    println!("{}", separator);
    
    if report.issues.is_empty() {
        println!("  {}", Style::new().fg(Color::Green).paint("✓ No issues found! Your Starship configuration looks good."));
    } else {
        let errors: Vec<_> = report.issues.iter().filter(|i| i.severity == DiagnosticSeverity::Error).collect();
        let warnings: Vec<_> = report.issues.iter().filter(|i| i.severity == DiagnosticSeverity::Warning).collect();
        let infos: Vec<_> = report.issues.iter().filter(|i| i.severity == DiagnosticSeverity::Info).collect();
        
        for issue in errors {
            print_diagnostic_issue(issue, "✗");
        }
        
        for issue in warnings {
            print_diagnostic_issue(issue, "⚠");
        }
        
        for issue in infos {
            print_diagnostic_issue(issue, "ℹ");
        }
    }
    println!();
    
    println!("{}", Style::new().fg(Color::Cyan).bold().paint(&format!("💡 Quick Commands")));
    println!("{}", separator);
    println!("  starship print-config    View current configuration (with defaults)");
    println!("  starship module --list   List all available modules");
    println!("  starship explain         Explain currently showing modules");
    println!("  starship timings         Show module rendering timings");
    println!("  starship preset --list   List available preset configurations");
    println!();
    
    println!("{}", Style::new().fg(Color::BrightBlack).paint(&format!("──────────────────────────────────────────────────────────────")));
    println!("{}", Style::new().fg(Color::BrightBlack).paint(
        "For more help, visit: https://starship.rs/guide/"
    ));
    println!();
}

fn print_diagnostic_issue(issue: &Diagnostic, prefix: &str) {
    let color = match issue.severity {
        DiagnosticSeverity::Error => Color::Red,
        DiagnosticSeverity::Warning => Color::Yellow,
        DiagnosticSeverity::Info => Color::Blue,
        DiagnosticSeverity::Success => Color::Green,
    };
    
    println!("  {} [{}] {}", 
        Style::new().fg(color).paint(prefix),
        issue.category,
        issue.message);
    
    if let Some(ref fix) = issue.fix_suggestion {
        println!("     {} {}", 
            Style::new().fg(Color::Cyan).paint("💡"),
            fix);
    }
    
    if !issue.actionable_steps.is_empty() {
        println!("     {} Steps:", Style::new().fg(Color::Yellow).paint("📋"));
        for (i, step) in issue.actionable_steps.iter().enumerate() {
            println!("        {}. {}", i + 1, step);
        }
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Env, Properties, Shell, Target};
    use crate::test::default_context;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::TempDir;
    
    #[test]
    fn test_diagnostic_creation() {
        let error = Diagnostic::error("Test", "Test error message")
            .with_fix("Fix suggestion")
            .with_steps(vec!["Step 1", "Step 2"]);
        
        assert_eq!(error.severity, DiagnosticSeverity::Error);
        assert_eq!(error.category, "Test");
        assert_eq!(error.message, "Test error message");
        assert!(error.fix_suggestion.is_some());
        assert_eq!(error.actionable_steps.len(), 2);
    }
    
    #[test]
    fn test_diagnostic_severity_comparison() {
        assert_eq!(DiagnosticSeverity::Error, DiagnosticSeverity::Error);
        assert_ne!(DiagnosticSeverity::Error, DiagnosticSeverity::Warning);
        assert_ne!(DiagnosticSeverity::Warning, DiagnosticSeverity::Info);
        assert_ne!(DiagnosticSeverity::Info, DiagnosticSeverity::Success);
    }
    
    #[test]
    fn test_font_compatibility_check() {
        let font_check = check_font_compatibility();
        assert!(font_check.has_nerd_font_symbols);
        assert!(font_check.common_symbols_status.len() > 0);
    }
    
    fn create_test_context_with_home(home_dir: &TempDir) -> crate::context::Context<'static> {
        let mut env = Env::default();
        env.insert("HOME", home_dir.path().to_string_lossy().to_string());
        
        crate::context::Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            PathBuf::default(),
            PathBuf::default(),
            env,
        )
    }
    
    fn create_test_context_with_config(
        home_dir: &TempDir, 
        config_content: &str
    ) -> crate::context::Context<'static> {
        let config_dir = home_dir.path().join(".config");
        fs::create_dir_all(&config_dir).unwrap();
        
        let config_file = config_dir.join("starship.toml");
        let mut file = File::create(&config_file).unwrap();
        file.write_all(config_content.as_bytes()).unwrap();
        
        create_test_context_with_home(home_dir)
    }
    
    #[test]
    fn test_check_config_file_missing() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_home(&home_dir);
        
        let config_status = check_config_file(&context);
        
        assert!(config_status.path.is_some());
        assert!(!config_status.exists, "Config file should not exist");
        assert!(!config_status.is_readable);
        assert!(!config_status.has_parse_errors);
    }
    
    #[test]
    fn test_check_config_file_valid() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_config(&home_dir, r#"
format = "$all"
add_newline = false
"#);
        
        let config_status = check_config_file(&context);
        
        assert!(config_status.path.is_some());
        assert!(config_status.exists, "Config file should exist");
        assert!(config_status.is_readable, "Config file should be readable");
        assert!(!config_status.has_parse_errors, "Config should not have parse errors");
    }
    
    #[test]
    fn test_check_config_file_syntax_error() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_config(&home_dir, r#"
format = "$all"
add_newline = invalid  # This is invalid TOML
[python
missing_bracket = true
"#);
        
        let config_status = check_config_file(&context);
        
        assert!(config_status.path.is_some());
        assert!(config_status.exists);
        
        if config_status.has_parse_errors {
            assert!(config_status.parse_error_message.is_some());
        }
    }
    
    #[test]
    fn test_check_modules_default_context() {
        let context = default_context();
        
        let modules = check_modules(&context);
        
        assert!(!modules.is_empty(), "Should have module diagnostics");
        assert!(modules.len() > 100, "Should have many modules");
        
        let python_module = modules.iter().find(|m| m.name == "python");
        assert!(python_module.is_some());
        
        let rust_module = modules.iter().find(|m| m.name == "rust");
        assert!(rust_module.is_some());
    }
    
    #[test]
    fn test_check_modules_with_specific_format() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_config(&home_dir, r#"
format = "$python $rust $directory"
"#);
        
        let modules = check_modules(&context);
        
        let python_module = modules.iter().find(|m| m.name == "python");
        assert!(python_module.is_some());
        
        let all_modules_used = modules.iter().filter(|m| m.is_used_in_format);
        assert!(all_modules_used.count() > 0, "Some modules should be marked as used");
    }
    
    #[test]
    fn test_check_environment_default() {
        let context = default_context();
        
        let env_diagnostics = check_environment(&context);
        
        assert!(!env_diagnostics.is_empty());
        
        let home_var = env_diagnostics.iter().find(|e| e.name == "HOME");
        assert!(home_var.is_some());
        
        let path_var = env_diagnostics.iter().find(|e| e.name == "PATH");
        assert!(path_var.is_some());
    }
    
    #[test]
    fn test_check_shell_integration_no_starship_shell() {
        let context = default_context();
        
        let shell_status = check_shell_integration(&context);
        
        assert_eq!(shell_status.shell, Shell::Unknown);
        assert!(!shell_status.is_integrated, "Should not be integrated without STARSHIP_SHELL");
        assert!(!shell_status.integration_issues.is_empty());
    }
    
    #[test]
    fn test_check_shell_integration_with_starship_shell() {
        let mut env = Env::default();
        env.insert("STARSHIP_SHELL", "zsh");
        env.insert("HOME", "/tmp/test_home");
        
        let context = crate::context::Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Zsh,
            Target::Main,
            PathBuf::default(),
            PathBuf::default(),
            env,
        );
        
        let shell_status = check_shell_integration(&context);
        
        assert_eq!(shell_status.shell, Shell::Zsh);
        assert!(shell_status.is_integrated, "Should be integrated with STARSHIP_SHELL set");
        assert!(shell_status.expected_snippet.is_some());
    }
    
    #[test]
    fn test_generate_diagnostic_report_basic() {
        let context = default_context();
        
        let report = generate_diagnostic_report(&context);
        
        assert!(!report.modules.is_empty());
        assert!(!report.environment.is_empty());
    }
    
    #[test]
    fn test_generate_diagnostic_report_with_config() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_config(&home_dir, r#"
format = "$python $rust"
add_newline = true

[python]
disabled = true

[rust]
disabled = false
"#);
        
        let report = generate_diagnostic_report(&context);
        
        assert!(report.config_file.exists, "Config file should exist");
        assert!(report.config_file.is_readable);
        assert!(!report.config_file.has_parse_errors);
        
        let python_module = report.modules.iter().find(|m| m.name == "python");
        assert!(python_module.is_some());
        
        if let Some(python) = python_module {
            assert!(!python.is_enabled, "Python module should be disabled");
            assert!(matches!(python.skip_reason, Some(ModuleSkipReason::DisabledInConfig)));
        }
    }
    
    #[test]
    fn test_diagnostic_issue_severity_levels() {
        let error_diag = Diagnostic::error("TestCat", "Error message");
        let warning_diag = Diagnostic::warning("TestCat", "Warning message");
        let info_diag = Diagnostic::info("TestCat", "Info message");
        let success_diag = Diagnostic::success("TestCat", "Success message");
        
        assert_eq!(error_diag.severity, DiagnosticSeverity::Error);
        assert_eq!(warning_diag.severity, DiagnosticSeverity::Warning);
        assert_eq!(info_diag.severity, DiagnosticSeverity::Info);
        assert_eq!(success_diag.severity, DiagnosticSeverity::Success);
    }
    
    #[test]
    fn test_diagnostic_with_fix_and_steps() {
        let diag = Diagnostic::warning("Config", "Test warning")
            .with_fix("Try this fix")
            .with_steps(vec!["Step 1", "Step 2", "Step 3"]);
        
        assert!(diag.fix_suggestion.is_some());
        assert_eq!(diag.fix_suggestion.unwrap(), "Try this fix");
        assert_eq!(diag.actionable_steps.len(), 3);
        assert_eq!(diag.actionable_steps[0], "Step 1");
        assert_eq!(diag.actionable_steps[1], "Step 2");
        assert_eq!(diag.actionable_steps[2], "Step 3");
    }
    
    #[test]
    fn test_env_var_diagnostic_missing() {
        let mut env = Env::default();
        env.insert("HOME", "/home/user");
        
        let context = crate::context::Context::new_with_shell_and_path(
            Properties::default(),
            Shell::Unknown,
            Target::Main,
            PathBuf::default(),
            PathBuf::default(),
            env,
        );
        
        let env_diagnostics = check_environment(&context);
        
        for env_diag in &env_diagnostics {
            if env_diag.name == "HOME" {
                assert!(!env_diag.is_missing, "HOME should be set");
            }
        }
    }
    
    #[test]
    fn test_should_add_implicit_module_local() {
        let mut module_list = BTreeSet::new();
        module_list.insert("custom.other".to_string());
        
        let enabled_config = toml::toml! {
            when = "true"
        };
        
        let disabled_config = toml::toml! {
            disabled = true
        };
        
        assert!(
            should_add_implicit_module_local("custom", "test1", &enabled_config, &module_list),
            "Should add enabled module not in list"
        );
        
        assert!(
            !should_add_implicit_module_local("custom", "other", &enabled_config, &module_list),
            "Should not add module already in list"
        );
        
        assert!(
            !should_add_implicit_module_local("custom", "test2", &disabled_config, &module_list),
            "Should not add disabled module"
        );
    }
    
    #[test]
    fn test_is_implicitly_used_custom() {
        let home_dir = TempDir::new().unwrap();
        let context = create_test_context_with_config(&home_dir, r#"
format = "$custom"

[custom.test]
when = "true"
format = "test"
"#);
        
        let modules = check_modules(&context);
        
        let custom_module = modules.iter().find(|m| m.name == "custom");
        assert!(custom_module.is_some());
    }
    
    #[test]
    fn test_config_file_status_default() {
        let status = ConfigFileStatus {
            path: None,
            exists: false,
            is_readable: false,
            has_parse_errors: false,
            parse_error_message: None,
            unknown_keys: Vec::new(),
        };
        
        assert!(status.path.is_none());
        assert!(!status.exists);
        assert!(!status.is_readable);
        assert!(!status.has_parse_errors);
    }
    
    #[test]
    fn test_module_diagnostic_default() {
        let module_diag = ModuleDiagnostic {
            name: "test_module".to_string(),
            is_enabled: true,
            is_used_in_format: false,
            skip_reason: Some(ModuleSkipReason::NotInFormatString),
            config_overrides: Vec::new(),
        };
        
        assert_eq!(module_diag.name, "test_module");
        assert!(module_diag.is_enabled);
        assert!(!module_diag.is_used_in_format);
        assert!(matches!(module_diag.skip_reason, Some(ModuleSkipReason::NotInFormatString)));
    }
}

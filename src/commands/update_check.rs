use anyhow::Result;
use colored::*;
use serde::Serialize;

use crate::backend::{PackageUpdate, PkgBackend};
use crate::config::{Config, FlatpakScope};

/// One section of the update check report.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateSection {
    pub label: String,
    pub updates: Vec<PackageUpdate>,
    pub warnings: Vec<String>,
    pub notes: Vec<String>,
}

impl UpdateSection {
    fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            updates: Vec::new(),
            warnings: Vec::new(),
            notes: Vec::new(),
        }
    }
}

/// Complete update check result.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckReport {
    pub package_manager: UpdateSection,
    pub flatpak: UpdateSection,
}

impl UpdateCheckReport {
    pub fn total_updates(&self) -> usize {
        self.package_manager.updates.len()
            + self.flatpak.updates.len()
    }

    fn has_warnings(&self) -> bool {
        !self.package_manager.warnings.is_empty()
            || !self.flatpak.warnings.is_empty()
    }
}

/// Collect available updates from the native package manager, and Flatpak.
pub fn collect(config: &Config, backend: &dyn PkgBackend) -> UpdateCheckReport {
    UpdateCheckReport {
        package_manager: check_package_manager(backend),
        flatpak: check_flatpak(config),
    }
}

/// Print the report as human-readable text or JSON.
pub fn print_report(report: &UpdateCheckReport, json: bool) -> Result<()> {
    if json {
        #[derive(Serialize)]
        struct JsonReport<'a> {
            package_manager: &'a UpdateSection,
            flatpak: &'a UpdateSection,
            total_updates: usize,
        }

        let output = JsonReport {
            package_manager: &report.package_manager,
            flatpak: &report.flatpak,
            total_updates: report.total_updates(),
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }

    println!();
    println!("{}", "=== Update Check ===".blue().bold());

    print_section(&report.package_manager);
    print_section(&report.flatpak);

    println!();
    let total = report.total_updates();
    if total == 0 {
        if report.has_warnings() {
            println!(
                "{}",
                "⚠ No updates found in the sources that could be checked".yellow()
            );
        } else {
            println!("{}", "✓ No updates found".green());
        }
    } else {
        println!(
            "{}",
            format!(
                "Total: {} update{} available",
                total,
                if total == 1 { "" } else { "s" }
            )
            .yellow()
            .bold()
        );
    }

    Ok(())
}

fn print_section(section: &UpdateSection) {
    println!();
    println!("{}:", section.label.as_str().cyan().bold());

    if section.updates.is_empty() {
        if !section.warnings.is_empty() {
            println!("  {}", "check incomplete".yellow());
        } else {
            println!("  {}", "no updates found".dimmed());
        }
    } else {
        let width = section
            .updates
            .iter()
            .map(|update| update.name.len())
            .max()
            .unwrap_or(0)
            .min(48);

        for update in &section.updates {
            let version = match (&update.current, &update.available) {
                (Some(current), Some(available)) => format!("{} -> {}", current, available),
                (None, Some(available)) => format!("-> {}", available),
                (Some(current), None) => current.clone(),
                (None, None) => String::new(),
            };
            if version.is_empty() {
                println!("  {}", update.name);
            } else {
                println!("  {:<width$}  {}", update.name, version, width = width);
            }
        }
    }

    for warning in &section.warnings {
        println!("  {} {}", "!".yellow(), warning.as_str().yellow());
    }
    for note in &section.notes {
        println!("  {} {}", "→".blue(), note.as_str().dimmed());
    }
}

fn check_package_manager(backend: &dyn PkgBackend) -> UpdateSection {
    let label = if backend.name() == "pacman" {
        "Package manager (pacman/AUR)".to_string()
    } else {
        format!("Package manager ({})", backend.name())
    };
    let mut section = UpdateSection::new(label);

    match backend.check_updates() {
        Ok(updates) => section.updates = updates,
        Err(error) => section
            .warnings
            .push(format!("Update check failed: {}", error)),
    }

    if backend.name() == "pacman" && which::which("checkupdates").is_err() {
        section.notes.push(
            "checkupdates not found; using the cached pacman database. Install pacman-contrib for a fresh check."
                .to_string(),
        );
    }

    if backend.name() == "apt" {
        section.notes.push(
            "Using cached apt package lists; run `sudo apt update` first for the freshest results."
                .to_string(),
        );
    }

    section
}

fn check_flatpak(config: &Config) -> UpdateSection {
    let (scope, scope_name) = match config.flatpak_scope {
        FlatpakScope::User => ("--user", "user"),
        FlatpakScope::System => ("--system", "system"),
    };
    let mut section = UpdateSection::new(format!("Flatpak ({})", scope_name));

    if which::which("flatpak").is_err() {
        section
            .notes
            .push("Skipped: Flatpak is not installed.".to_string());
        return section;
    }

    match crate::package::check_flatpak_updates(scope) {
        Ok(updates) => section.updates = updates,
        Err(error) => section
            .warnings
            .push(format!("Flatpak update check failed: {}", error)),
    }

    section
}

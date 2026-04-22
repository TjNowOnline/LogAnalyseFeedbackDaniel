use dialoguer::{Input, Select, theme::ColorfulTheme};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::fmt;

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Dialog(dialoguer::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO fejl: {}", e),
            AppError::Dialog(e) => write!(f, "Dialog fejl: {}", e),
        }
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> AppError {
        AppError::Io(err)
    }
}

impl From<dialoguer::Error> for AppError {
    fn from(err: dialoguer::Error) -> AppError {
        AppError::Dialog(err)
    }
}

type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum LogLevel {
    Info,
    Warning,
    Error,
    Unknown,
}

impl LogLevel {
    fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "INFO" => LogLevel::Info,
            "WARNING" => LogLevel::Warning,
            "ERROR" => LogLevel::Error,
            _ => LogLevel::Unknown,
        }
    }

    fn as_str(&self) -> &str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARNING",
            LogLevel::Error => "ERROR",
            LogLevel::Unknown => "UNKNOWN",
        }
    }
}

#[derive(Debug)]
struct LogEntry {
    level: LogLevel,
    service: Option<String>,
    message: String,
    full_line: String,
}

impl LogEntry {
    fn parse(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        
        if parts.len() < 4 {
            return None;
        }

        let level = LogLevel::from_str(parts[2]);
        let service = if parts.len() > 3 {
            Some(parts[3].to_string())
        } else {
            None
        };
        
        let message = if parts.len() > 4 {
            parts[4..].join(" ")
        } else {
            String::new()
        };

        Some(LogEntry {
            level,
            service,
            message,
            full_line: line.to_string(),
        })
    }
}

#[derive(Debug)]
struct LogAnalysis {
    total_lines: usize,
    info_count: usize,
    warning_count: usize,
    error_count: usize,
    unknown_count: usize,
    invalid_lines: usize,
    service_counts: HashMap<String, usize>,
    error_messages: HashMap<String, usize>,
}

impl LogAnalysis {
    fn new() -> Self {
        LogAnalysis {
            total_lines: 0,
            info_count: 0,
            warning_count: 0,
            error_count: 0,
            unknown_count: 0,
            invalid_lines: 0,
            service_counts: HashMap::new(),
            error_messages: HashMap::new(),
        }
    }

    fn add_entry(&mut self, entry: &LogEntry) {
        self.total_lines += 1;

        match entry.level {
            LogLevel::Info => self.info_count += 1,
            LogLevel::Warning => self.warning_count += 1,
            LogLevel::Error => {
                self.error_count += 1;
                let msg_key = entry.message.split_whitespace().take(5).collect::<Vec<_>>().join(" ");
                *self.error_messages.entry(msg_key).or_insert(0) += 1;
            }
            LogLevel::Unknown => self.unknown_count += 1,
        }

        if let Some(service) = &entry.service {
            *self.service_counts.entry(service.clone()).or_insert(0) += 1;
        }
    }

    fn add_invalid_line(&mut self) {
        self.invalid_lines += 1;
    }

    fn print_summary(&self) {
        println!("\n╔════════════════════════════════════════╗");
        println!("║        LOG ANALYSE OPSUMMERING         ║");
        println!("╚════════════════════════════════════════╝\n");

        println!("📊 Generel statistik:");
        println!("  ├─ Totalt antal linjer: {}", self.total_lines);
        println!("  ├─ INFO:     {} ({:.1}%)", self.info_count, self.percentage(self.info_count));
        println!("  ├─ WARNING:  {} ({:.1}%)", self.warning_count, self.percentage(self.warning_count));
        println!("  ├─ ERROR:    {} ({:.1}%)", self.error_count, self.percentage(self.error_count));
        
        if self.unknown_count > 0 {
            println!("  ├─ UNKNOWN:  {} ({:.1}%)", self.unknown_count, self.percentage(self.unknown_count));
        }
        
        if self.invalid_lines > 0 {
            println!("  └─ Ugyldige linjer: {}", self.invalid_lines);
        } else {
            println!("  └─ Ugyldige linjer: 0");
        }
    }

    fn print_top_services(&self, limit: usize) {
        if self.service_counts.is_empty() {
            return;
        }

        println!("\n🔧 Top {} services:", limit);
        let mut services: Vec<_> = self.service_counts.iter().collect();
        services.sort_by(|a, b| b.1.cmp(a.1));

        for (i, (service, count)) in services.iter().take(limit).enumerate() {
            println!("  {}. {} - {} forekomster", i + 1, service, count);
        }
    }

    fn print_top_errors(&self, limit: usize) {
        if self.error_messages.is_empty() {
            println!("\n❌ Ingen fejl fundet i loggen.");
            return;
        }

        println!("\n❌ Top {} fejlbeskeder:", limit);
        let mut errors: Vec<_> = self.error_messages.iter().collect();
        errors.sort_by(|a, b| b.1.cmp(a.1));

        for (i, (message, count)) in errors.iter().take(limit).enumerate() {
            println!("  {}. [{}x] {}", i + 1, count, message);
        }
    }

    fn percentage(&self, count: usize) -> f64 {
        if self.total_lines == 0 {
            0.0
        } else {
            (count as f64 / self.total_lines as f64) * 100.0
        }
    }
}

fn read_and_analyze_log(file_path: &str) -> io::Result<LogAnalysis> {
    let path = Path::new(file_path);
    
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Filen '{}' blev ikke fundet", file_path),
        ));
    }

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut analysis = LogAnalysis::new();

    println!("\n⏳ Læser og analyserer logfil...");

    for line in reader.lines() {
        let line = line?;
        
        if line.trim().is_empty() {
            continue;
        }

        match LogEntry::parse(&line) {
            Some(entry) => analysis.add_entry(&entry),
            None => analysis.add_invalid_line(),
        }
    }

    println!("✅ Analyse færdig!\n");
    Ok(analysis)
}

fn search_in_log(file_path: &str, search_term: &str) -> io::Result<Vec<String>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut results = Vec::new();
    let search_lower = search_term.to_lowercase();

    for line in reader.lines() {
        let line = line?;
        if line.to_lowercase().contains(&search_lower) {
            results.push(line);
        }
    }

    Ok(results)
}

fn filter_by_level(file_path: &str, level: LogLevel) -> io::Result<Vec<String>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut results = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(entry) = LogEntry::parse(&line) {
            if entry.level == level {
                results.push(line);
            }
        }
    }

    Ok(results)
}

fn show_main_menu() -> Result<()> {
    let mut current_file: Option<String> = None;

    loop {
        let file_status = if let Some(ref file) = current_file {
            format!("Aktuel fil: {}", file)
        } else {
            "Ingen fil valgt".to_string()
        };

        println!("\n{}", "=".repeat(50));
        println!("📋 LOG ANALYSE VÆRKTØJ");
        println!("{}", "=".repeat(50));
        println!("{}\n", file_status);

        let options = vec![
            "Vælg logfil",
            "Vis fuld analyse",
            "Filtrer efter logniveau",
            "Søg i loggen",
            "Vis top 5 services",
            "Vis top 5 fejl",
            "Afslut",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Vælg en handling")
            .items(&options)
            .default(0)
            .interact()?;

        match selection {
            0 => {
                let file_path: String = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("Indtast sti til logfil")
                    .default("test.log".to_string())
                    .interact_text()?;
                
                current_file = Some(file_path);
                println!("✅ Fil valgt: {}", current_file.as_ref().unwrap());
            }
            1 => {
                if let Some(ref file) = current_file {
                    match read_and_analyze_log(file) {
                        Ok(analysis) => {
                            analysis.print_summary();
                            analysis.print_top_services(5);
                            analysis.print_top_errors(5);
                        }
                        Err(e) => println!("❌ Fejl: {}", e),
                    }
                } else {
                    println!("⚠️  Vælg først en logfil!");
                }
            }
            2 => {
                if let Some(ref file) = current_file {
                    let levels = vec!["INFO", "WARNING", "ERROR"];
                    let level_selection = Select::with_theme(&ColorfulTheme::default())
                        .with_prompt("Vælg logniveau")
                        .items(&levels)
                        .interact()?;

                    let level = match level_selection {
                        0 => LogLevel::Info,
                        1 => LogLevel::Warning,
                        2 => LogLevel::Error,
                        _ => LogLevel::Unknown,
                    };

                    match filter_by_level(file, level) {
                        Ok(results) => {
                            println!("\n🔍 Fandt {} linjer med niveau {}:", results.len(), level.as_str());
                            for (i, line) in results.iter().take(20).enumerate() {
                                println!("  {}. {}", i + 1, line);
                            }
                            if results.len() > 20 {
                                println!("  ... og {} flere", results.len() - 20);
                            }
                        }
                        Err(e) => println!("❌ Fejl: {}", e),
                    }
                } else {
                    println!("⚠️  Vælg først en logfil!");
                }
            }
            3 => {
                if let Some(ref file) = current_file {
                    let search_term: String = Input::with_theme(&ColorfulTheme::default())
                        .with_prompt("Indtast søgeord")
                        .interact_text()?;

                    match search_in_log(file, &search_term) {
                        Ok(results) => {
                            println!("\n🔍 Fandt {} resultater for '{}':", results.len(), search_term);
                            for (i, line) in results.iter().take(20).enumerate() {
                                println!("  {}. {}", i + 1, line);
                            }
                            if results.len() > 20 {
                                println!("  ... og {} flere", results.len() - 20);
                            }
                        }
                        Err(e) => println!("❌ Fejl: {}", e),
                    }
                } else {
                    println!("⚠️  Vælg først en logfil!");
                }
            }
            4 => {
                if let Some(ref file) = current_file {
                    match read_and_analyze_log(file) {
                        Ok(analysis) => analysis.print_top_services(5),
                        Err(e) => println!("❌ Fejl: {}", e),
                    }
                } else {
                    println!("⚠️  Vælg først en logfil!");
                }
            }
            5 => {
                if let Some(ref file) = current_file {
                    match read_and_analyze_log(file) {
                        Ok(analysis) => analysis.print_top_errors(5),
                        Err(e) => println!("❌ Fejl: {}", e),
                    }
                } else {
                    println!("⚠️  Vælg først en logfil!");
                }
            }
            6 => {
                println!("\n👋 Farvel!");
                break;
            }
            _ => {}
        }

        if selection != 6 {
            println!("\nTryk Enter for at fortsætte...");
            let _: String = Input::new().allow_empty(true).interact_text()?;
        }
    }

    Ok(())
}

fn main() {
    println!("\n🚀 Velkommen til Log Analyse Værktøjet!");
    
    if let Err(e) = show_main_menu() {
        eprintln!("❌ Programfejl: {}", e);
        std::process::exit(1);
    }
}

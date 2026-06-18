use clap::{Parser, Subcommand};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::process::Command;

#[derive(Parser)]
#[command(name = "vitals", about = "Track your daily health habits automatically")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Log { category: String, value: String },
    Summary { period: String },
    AutoSleep,
    Remind { hours: u32 },
    RemindOff,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    date: String,
    category: String,
    value: String,
}

fn data_path() -> String {
    let home = std::env::var("HOME").unwrap_or(".".to_string());
    format!("{}/.vitals_log.json", home)
}

fn load_entries() -> Vec<Entry> {
    let path = data_path();
    if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        vec![]
    }
}

fn save_entries(entries: &Vec<Entry>) {
    let path = data_path();
    let json = serde_json::to_string_pretty(entries).unwrap();
    fs::write(path, json).unwrap();
}

fn emoji_for(category: &str) -> &'static str {
    match category {
        "water" => "💧",
        "sleep" => "😴",
        "med"   => "💊",
        "food"  => "🍎",
        "steps" => "🚶",
        _       => "📌",
    }
}

fn auto_detect_sleep() {
    println!("🔍 Reading system logs to detect sleep...");
    let output = Command::new("journalctl")
        .args(["-u", "systemd-suspend", "--no-pager", "-n", "20", "--output=short"])
        .output();
    match output {
        Ok(out) => {
            let log = String::from_utf8_lossy(&out.stdout);
            if log.trim().is_empty() {
                println!("⚠️  No sleep events found in system logs.");
                println!("💡 Tip: This works after your laptop has been suspended at least once.");
                return;
            }
            let mut suspend_time: Option<String> = None;
            let mut sleep_count = 0;
            for line in log.lines() {
                if line.contains("Suspending system") || line.contains("suspend") {
                    suspend_time = Some(line.to_string());
                } else if line.contains("Finished") || line.contains("resume") {
                    if suspend_time.is_some() {
                        sleep_count += 1;
                        suspend_time = None;
                    }
                }
            }
            if sleep_count > 0 {
                let mut entries = load_entries();
                let now = Local::now().format("%Y-%m-%d %H:%M").to_string();
                let value = format!("{}h (auto-detected)", sleep_count);
                entries.push(Entry {
                    date: now.clone(),
                    category: "sleep".to_string(),
                    value: value.clone(),
                });
                save_entries(&entries);
                println!("✅ Auto-logged: sleep {} at {}", value, now);
            } else {
                println!("⚠️  Could not detect a complete sleep cycle.");
                println!("💡 Try after waking your laptop from sleep.");
            }
        }
        Err(_) => {
            println!("⚠️  journalctl not available, trying syslog...");
            if let Ok(content) = fs::read_to_string("/var/log/syslog") {
                let sleep_lines: Vec<&str> = content
                    .lines()
                    .filter(|l| l.contains("suspend") || l.contains("sleep") || l.contains("resume"))
                    .collect();
                if sleep_lines.is_empty() {
                    println!("⚠️  No sleep events found in syslog either.");
                } else {
                    let mut entries = load_entries();
                    let now = Local::now().format("%Y-%m-%d %H:%M").to_string();
                    entries.push(Entry {
                        date: now.clone(),
                        category: "sleep".to_string(),
                        value: "auto-detected from syslog".to_string(),
                    });
                    save_entries(&entries);
                    println!("✅ Auto-logged sleep event at {}", now);
                }
            } else {
                println!("❌ Could not read system logs. Try: sudo vitals auto-sleep");
            }
        }
    }
}

fn setup_reminder(hours: u32) {
    let vitals_str = "/usr/local/bin/vitals";
    let cron_line = format!("0 */{} * * * {} remind-notify\n", hours, vitals_str);
    let existing = Command::new("crontab")
        .arg("-l")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let cleaned: String = existing
        .lines()
        .filter(|l| !l.contains("vitals remind-notify"))
        .collect::<Vec<_>>()
        .join("\n");
    let new_crontab = format!("{}\n{}", cleaned.trim(), cron_line);
    let mut child = Command::new("crontab")
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to run crontab");
    if let Some(stdin) = child.stdin.as_mut() {
        use std::io::Write;
        stdin.write_all(new_crontab.as_bytes()).unwrap();
    }
    child.wait().unwrap();
    println!("✅ Reminder set every {} hour(s).", hours);
    println!("💡 To remove: vitals remind-off");
}

fn remove_reminder() {
    let existing = Command::new("crontab")
        .arg("-l")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let cleaned: String = existing
        .lines()
        .filter(|l| !l.contains("vitals remind-notify"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut child = Command::new("crontab")
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to run crontab");
    if let Some(stdin) = child.stdin.as_mut() {
        use std::io::Write;
        stdin.write_all(cleaned.as_bytes()).unwrap();
    }
    child.wait().unwrap();
    println!("✅ All vitals reminders removed.");
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Log { category, value } => {
            let mut entries = load_entries();
            let now = Local::now().format("%Y-%m-%d %H:%M").to_string();
            entries.push(Entry { date: now.clone(), category: category.clone(), value: value.clone() });
            save_entries(&entries);
            println!("✅ Logged: {} {} at {}", category, value, now);
        }
        Commands::AutoSleep => { auto_detect_sleep(); }
        Commands::Remind { hours } => { setup_reminder(hours); }
        Commands::RemindOff => { remove_reminder(); }
        Commands::Summary { period } => {
            let entries = load_entries();
            let today = Local::now().format("%Y-%m-%d").to_string();
            let filtered: Vec<&Entry> = entries.iter().filter(|e| {
                if period == "today" { e.date.starts_with(&today) } else { true }
            }).collect();
            if filtered.is_empty() {
                println!("📭 No entries found for '{}'.", period);
                return;
            }
            if period == "today" {
                println!("📋 Summary for TODAY ({}):", today);
                println!("─────────────────────────────");
                let mut grouped: HashMap<&str, Vec<&str>> = HashMap::new();
                for e in &filtered { grouped.entry(&e.category).or_default().push(&e.value); }
                for (cat, values) in &grouped {
                    println!("  {} {} — logged {} time(s)", emoji_for(cat), cat, values.len());
                    for v in values { println!("      • {}", v); }
                }
            } else {
                println!("📅 Summary for the WEEK:");
                println!("─────────────────────────────");
                let mut by_day: HashMap<&str, Vec<&Entry>> = HashMap::new();
                for e in &filtered { let day = &e.date[..10]; by_day.entry(day).or_default().push(e); }
                let mut days: Vec<&&str> = by_day.keys().collect();
                days.sort();
                for day in days {
                    println!("\n  📆 {}:", day);
                    for e in &by_day[day] { println!("    {} {} — {}", emoji_for(&e.category), e.category, e.value); }
                }
            }
        }
    }
}

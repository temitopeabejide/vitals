use clap::{Parser, Subcommand};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Parser)]
#[command(name = "vitals", about = "Track your daily health habits")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Log {
        category: String,
        value: String,
    },
    Summary {
        period: String,
    },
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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Log { category, value } => {
            let mut entries = load_entries();
            let now = Local::now().format("%Y-%m-%d %H:%M").to_string();
            entries.push(Entry {
                date: now.clone(),
                category: category.clone(),
                value: value.clone(),
            });
            save_entries(&entries);
            println!("✅ Logged: {} {} at {}", category, value, now);
        }

        Commands::Summary { period } => {
            let entries = load_entries();
            let today = Local::now().format("%Y-%m-%d").to_string();

            let filtered: Vec<&Entry> = entries.iter().filter(|e| {
                if period == "today" {
                    e.date.starts_with(&today)
                } else {
                    true
                }
            }).collect();

            if filtered.is_empty() {
                println!("📭 No entries found for '{}'.", period);
                return;
            }

            if period == "today" {
                println!("📋 Summary for TODAY ({}):", today);
                println!("─────────────────────────────");

                // Group by category and count
                let mut grouped: HashMap<&str, Vec<&str>> = HashMap::new();
                for e in &filtered {
                    grouped.entry(&e.category).or_default().push(&e.value);
                }

                for (cat, values) in &grouped {
                    println!("  {} {} — logged {} time(s)", emoji_for(cat), cat, values.len());
                    for v in values {
                        println!("      • {}", v);
                    }
                }

            } else {
                println!("📅 Summary for the WEEK:");
                println!("─────────────────────────────");

                // Group by date
                let mut by_day: HashMap<&str, Vec<&Entry>> = HashMap::new();
                for e in &filtered {
                    let day = &e.date[..10]; // "YYYY-MM-DD"
                    by_day.entry(day).or_default().push(e);
                }

                let mut days: Vec<&&str> = by_day.keys().collect();
                days.sort();

                for day in days {
                    println!("\n  📆 {}:", day);
                    for e in &by_day[day] {
                        println!("    {} {} — {}", emoji_for(&e.category), e.category, e.value);
                    }
                }
            }
        }
    }
}

fn emoji_for(category: &str) -> &'static str {
    match category {
        "water"  => "💧",
        "sleep"  => "😴",
        "med"    => "💊",
        "food"   => "🍎",
        "steps"  => "🚶",
        _        => "📌",
    }
}

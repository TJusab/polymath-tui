use chrono::{NaiveDate, Utc};
use color_eyre::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct QuarterData {
    pub quarter: Quarter,
    pub pillars: Vec<Pillar>,
}

#[derive(Debug, Deserialize)]
pub struct Quarter {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub theme: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Pillar {
    pub name: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default = "default_color")]
    pub color: String,
    pub progress: u16,
    pub target: String,
    pub focus: String,
    pub weekly_habit: String,
    pub milestone: String,
    #[serde(default)]
    pub note: String,
}

fn default_icon() -> String {
    "◆".to_string()
}

fn default_color() -> String {
    "White".to_string()
}

impl QuarterData {
    pub fn load(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let parsed: QuarterData = serde_yaml::from_str(&content)?;
        Ok(parsed)
    }

    pub fn days_remaining(&self) -> i64 {
        let today = Utc::now().date_naive();
        (self.quarter.end - today).num_days().max(0)
    }

    pub fn total_days(&self) -> i64 {
        (self.quarter.end - self.quarter.start).num_days()
    }

    pub fn days_elapsed(&self) -> i64 {
        let today = Utc::now().date_naive();
        (today - self.quarter.start)
            .num_days()
            .clamp(0, self.total_days())
    }

    pub fn percent_complete(&self) -> f64 {
        let elapsed = self.days_elapsed() as f64;
        let total = self.total_days() as f64;
        if total == 0.0 {
            return 0.0;
        }
        (elapsed / total * 100.0).clamp(0.0, 100.0)
    }
}

impl Pillar {
    pub fn accent_color(&self) -> ratatui::style::Color {
        match self.color.as_str() {
            "Red" => ratatui::style::Color::Red,
            "LightRed" => ratatui::style::Color::LightRed,
            "Green" => ratatui::style::Color::Green,
            "Yellow" => ratatui::style::Color::Yellow,
            "Blue" => ratatui::style::Color::Blue,
            "Magenta" => ratatui::style::Color::Magenta,
            "Cyan" => ratatui::style::Color::Cyan,
            "White" => ratatui::style::Color::White,
            _ => ratatui::style::Color::White,
        }
    }
}

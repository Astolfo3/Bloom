#![allow(dead_code)]

// bloom 🌸 — a pastel-pink system monitor
// btop++ reimagined with cuteness :3
//
// features:
//   CPU per-core + gauge + sparkline + frequency
//   RAM + Swap gauges + history
//   Disk usage bars
//   Network RX/TX rates
//   Process list/tree with search, sort, kill, signals, follow, pause, detail
//   6 themes (pink, lavender, mint, sunset, cyber, monochrome)
//   3 presets (default, minimal, full)
//   Hotkey menu
//   Process detail popup
//   Signal menu
//   Mouse support
//   Config file at ~/.config/bloom/config.toml

mod app;
mod theme;
mod ui;
mod widgets;

use std::io::{stdout, IsTerminal};
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::app::App;
use crate::theme::{Theme, ThemeConfig};

// ─── CLI ──────────────────────────────────────────────────────────────────

/// bloom 🌸 — a pastel-pink system monitor (btop++ reimagined)
#[derive(Parser, Debug)]
#[command(name = "bloom", version = "1.0.0", about = "🌸 pastel-pink system monitor")]
struct Cli {
    #[arg(short, long, default_value = "terminal", help = "Theme: terminal, pink, lavender, mint, sunset, cyber, monochrome")]
    theme: String,

    #[arg(short, long, help = "Path to config file")]
    config: Option<String>,

    #[arg(short, long, help = "Preset: default, minimal, full")]
    preset: Option<String>,

    #[arg(long, help = "Pause at startup")]
    paused: bool,
}

// ─── Config ────────────────────────────────────────────────────────────────

fn load_config(path: Option<&str>) -> ThemeConfig {
    let config_path = path.map(std::path::PathBuf::from).unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        std::path::PathBuf::from(home).join(".config/bloom/config.toml")
    });

    if config_path.exists() {
        let content = std::fs::read_to_string(&config_path).unwrap_or_default();
        toml::from_str(&content).unwrap_or_default()
    } else {
        ThemeConfig::default()
    }
}

// ─── Main ──────────────────────────────────────────────────────────────────

fn main() -> Result<()> {
    let cli = Cli::parse();

    if !stdout().is_terminal() {
        eprintln!("🌸 bloom needs a real terminal to blossom! try running me directly :3");
        std::process::exit(1);
    }

    // Load config
    let config = load_config(cli.config.as_deref());

    // Pick theme
    let theme_name = if cli.theme != "pink" {
        &cli.theme
    } else {
        &config.resolved_theme()
    };
    let theme = Theme::by_name(theme_name).unwrap_or_else(|| {
        eprintln!("unknown theme \"{}\", using pink :3", theme_name);
        Theme::pink()
    });

    // Enter the pink dimension 🌸
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;
    terminal.hide_cursor()?;
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;

    let mut app = App::new(theme);

    // CLI overrides
    if cli.paused {
        app.paused = true;
    }

    // ── Main loop ───────────────────────────────────────────────────────
    while !app.should_quit {
        app.handle_events()?;
        app.refresh();

        terminal.draw(|f| ui::render(f, &mut app))?;
        app.frame_count = app.frame_count.wrapping_add(1);

        // ~16 FPS refresh rate
        std::thread::sleep(Duration::from_millis(60));
    }

    // ── Clean exit ──────────────────────────────────────────────────────
    crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)?;
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    println!("🌸 bloom says bye! stay cute~ :3");
    Ok(())
}

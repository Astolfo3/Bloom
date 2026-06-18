// widgets.rs 🌸 — btop-style meters, graphs, and cute boxes
// performance > pretty, but we have both :3

use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::Block;
use std::collections::VecDeque;

use crate::theme::Theme;

// ─── Borders ───────────────────────────────────────────────────────────────

pub fn rounded_set() -> border::Set {
    border::Set {
        top_left: "╭", top_right: "╮",
        bottom_left: "╰", bottom_right: "╯",
        vertical_left: "│", vertical_right: "│",
        horizontal_top: "─", horizontal_bottom: "─",
    }
}

pub fn square_set() -> border::Set {
    border::Set {
        top_left: "┌", top_right: "┐",
        bottom_left: "└", bottom_right: "┘",
        vertical_left: "│", vertical_right: "│",
        horizontal_top: "─", horizontal_bottom: "─",
    }
}

/// Only set background if it's an explicit color (not Reset/transparent)
pub fn style_bg(style: Style, color: Color) -> Style {
    if color == Color::Reset {
        style
    } else {
        style.bg(color)
    }
}

/// Create a box with theme color, title, and rounded corners
pub fn themed_box<'a>(title: &str, theme: &Theme, box_type: &str) -> Block<'a> {
    let fg = theme.box_color(box_type);
    Block::bordered()
        .title(Line::from(format!(" {} ", title)).style(Style::new().fg(theme.title).add_modifier(Modifier::BOLD)))
        .border_set(rounded_set())
        .border_style(Style::new().fg(fg))
        .style(style_bg(Style::new(), theme.bg))
}

/// Create a box with TWO titles (like btop's CPU box with clock)
pub fn themed_box_dual<'a>(title: &str, title2: &str, theme: &Theme, box_type: &str) -> Block<'a> {
    let fg = theme.box_color(box_type);
    Block::bordered()
        .title(Line::from(format!(" {} ", title)).style(Style::new().fg(theme.title).add_modifier(Modifier::BOLD)))
        .title(
            Line::from(format!(" {} ", title2))
                .style(Style::new().fg(theme.clock))
                .right_aligned(),
        )
        .border_set(rounded_set())
        .border_style(Style::new().fg(fg))
        .style(style_bg(Style::new(), theme.bg))
}

// ─── History Buffer ────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct History {
    data: VecDeque<f64>,
    max_len: usize,
}

impl History {
    pub fn new(max_len: usize) -> Self {
        Self { data: VecDeque::with_capacity(max_len), max_len }
    }

    pub fn push(&mut self, value: f64) {
        if self.data.len() >= self.max_len {
            self.data.pop_front();
        }
        self.data.push_back(value);
    }

    pub fn as_u64_slice(&self) -> Vec<u64> {
        self.data.iter().map(|v| (*v * 100.0) as u64).collect()
    }

    pub fn latest(&self) -> f64 {
        self.data.back().copied().unwrap_or(0.0)
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn max_value(&self) -> f64 {
        self.data.iter().fold(0.0_f64, |a, &b| a.max(b))
    }
}

// ─── Smooth Gauge (like btop's Meter) ──────────────────────────────────────

#[derive(Debug, Clone)]
pub struct SmoothGauge {
    pub current: f64,
    pub target: f64,
    speed: f64,
}

impl SmoothGauge {
    pub fn new() -> Self {
        Self { current: 0.0, target: 0.0, speed: 0.12 }
    }

    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    pub fn tick(&mut self) {
        let diff = self.target - self.current;
        if diff.abs() > 0.3 {
            self.current += diff * self.speed;
        } else {
            self.current = self.target;
        }
    }

    pub fn display_percent(&self) -> u16 {
        (self.current * 100.0).clamp(0.0, 100.0) as u16
    }
}

impl Default for SmoothGauge {
    fn default() -> Self { Self::new() }
}

// ─── Meter (btop-style ascii meter bar) ────────────────────────────────────

pub fn meter_bar(percent: u16, width: u16, color: Color, bg: Color) -> Line<'static> {
    let filled = (percent as usize * width as usize / 100).min(width as usize);
    let empty = (width as usize).saturating_sub(filled);
    let fill_str = "█".repeat(filled);
    let empty_str = "░".repeat(empty);
    Line::from(Span::styled(
        fill_str + &empty_str,
        Style::new().fg(color).bg(bg),
    ))
}

// ─── Graph (btop-style sparkline / multi-line graph) ───────────────────────

/// Generate a braille-dot graph (like btop's braille graph mode)
pub fn braille_graph(data: &[u64], height: u16, color: Color, max: u64) -> Vec<Line<'static>> {
    if data.is_empty() || height == 0 {
        return vec![Line::from("")];
    }

    let max_val = if max > 0 { max } else { 1 };
    let h = height as u64;
    let mut lines = Vec::new();

    for row in 0..height {
        let threshold = (h - row as u64) * max_val / h;
        let mut spans = Vec::new();
        for &val in data.iter() {
            let ch = if val >= threshold {
                "█"
            } else if val > threshold.saturating_sub(max_val / h / 2) {
                "▓"
            } else if val > threshold.saturating_sub(max_val / h) {
                "▒"
            } else {
                "░"
            };
            spans.push(Span::styled(ch, Style::new().fg(color)));
        }
        lines.push(Line::from(spans));
    }
    lines
}

/// Block-style graph (simpler, cleaner)
pub fn block_graph(data: &[u64], height: u16, color: Color, max: u64) -> Vec<Line<'static>> {
    braille_graph(data, height, color, max) // same implementation for now
}

/// Auto-scaling: determine max value from data or use provided max
pub fn auto_max(data: &[u64], current_max: u64) -> u64 {
    let data_max = data.iter().max().copied().unwrap_or(1);
    data_max.max(current_max)
}

// ─── Scrollbar ─────────────────────────────────────────────────────────────

/// Generate a vertical scrollbar as a Vec of Spans
pub fn scrollbar(pos: usize, total: usize, height: usize, fg: Color, bg: Color) -> Vec<ratatui::text::Span<'static>> {
    if total <= height {
        return Vec::new();
    }
    let mut spans = Vec::with_capacity(height);
    let thumb_pos = if total > height {
        (pos * (height - 1) / (total - 1)).min(height - 1)
    } else {
        0
    };
    for i in 0..height {
        if i == thumb_pos {
            spans.push(ratatui::text::Span::styled("▐", ratatui::style::Style::new().fg(fg)));
        } else {
            spans.push(ratatui::text::Span::styled("│", ratatui::style::Style::new().fg(bg)));
        }
    }
    spans
}

// ─── Clock / Time string ──────────────────────────────────────────────────

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{}d {:02}h {:02}m", days, hours, mins)
    } else if hours > 0 {
        format!("{:02}h {:02}m", hours, mins)
    } else {
        format!("{:02}m", mins)
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size > 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.1}{}", size, UNITS[unit])
}

pub fn format_rate(bytes_per_sec: u64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec))
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

/// Parse a usize from char key (for 1-7 theme shortcuts)
pub fn char_to_index(c: char, max: usize) -> Option<usize> {
    let n = c as u8;
    if n >= b'1' && (n - b'1') as usize <= max.saturating_sub(1) {
        Some((n - b'1') as usize)
    } else {
        None
    }
}

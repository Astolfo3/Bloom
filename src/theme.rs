// theme.rs 🌸 — bloom's theme system
// inspired by btop's .theme format, but make it cute :3

use ratatui::style::{Color, Style};
use serde::Deserialize;

/// A complete theme for bloom — maps closely to btop's theme keys
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: &'static str,
    // backgrounds
    pub bg: Color,
    pub main_bg: Color,
    // text
    pub main_fg: Color,
    pub title: Color,
    pub hi_fg: Color,
    pub selected_bg: Color,
    pub selected_fg: Color,
    pub inactive_fg: Color,
    // box outlines
    pub cpu_box: Color,
    pub mem_box: Color,
    pub net_box: Color,
    pub disk_box: Color,
    pub proc_box: Color,
    pub gpu_box: Color,
    pub batt_box: Color,
    // graphs & meters
    pub graph_cpu: Color,
    pub graph_mem: Color,
    pub graph_net: Color,
    pub graph_disk: Color,
    pub graph_gpu: Color,
    pub meter_cpu: Color,
    pub meter_mem: Color,
    pub meter_gpu: Color,
    // process list
    pub proc_pause_bg: Color,
    pub proc_banner_fg: Color,
    pub followed_bg: Color,
    pub followed_fg: Color,
    // misc
    pub temp: Color,
    pub clock: Color,
}

impl Theme {
    pub fn all() -> Vec<Self> {
        vec![
            Self::terminal(),
            Self::pink(),
            Self::lavender(),
            Self::mint(),
            Self::sunset(),
            Self::cyber(),
            Self::monochrome(),
        ]
    }

    pub fn by_name(name: &str) -> Option<Self> {
        Self::all().into_iter().find(|t| t.name.eq_ignore_ascii_case(name))
    }

    pub fn box_color(&self, name: &str) -> Color {
        match name {
            "cpu" | "CPU" => self.cpu_box,
            "mem" | "memory" => self.mem_box,
            "net" | "network" => self.net_box,
            "disk" | "disks" => self.disk_box,
            "proc" | "process" => self.proc_box,
            "gpu" | "GPU" => self.gpu_box,
            "batt" | "battery" => self.batt_box,
            _ => self.main_fg,
        }
    }

    /// Apply background color only if it's not Reset (preserves terminal transparency)
    pub fn apply_bg(&self, style: Style) -> Style {
        if self.bg == Color::Reset {
            style
        } else {
            style.bg(self.bg)
        }
    }

    /// Apply a custom background color only if it's not Reset
    pub fn apply_custom_bg(&self, style: Style, color: Color) -> Style {
        if color == Color::Reset {
            style
        } else {
            style.bg(color)
        }
    }

    pub fn graph_color(&self, name: &str) -> Color {
        match name {
            "cpu" => self.graph_cpu,
            "mem" | "memory" => self.graph_mem,
            "net" | "network" => self.graph_net,
            "disk" | "disks" => self.graph_disk,
            "gpu" => self.graph_gpu,
            _ => self.main_fg,
        }
    }

    // ─── Terminal (use terminal defaults + opacity/transparency) ───────
    // Uses Color::Reset for backgrounds so terminal transparency shows through.
    // Foregrounds use Reset too, inheriting your terminal's colorscheme.
    // Subtle ANSI shades add just enough structure for readability.
    pub fn terminal() -> Self {
        Self {
            name: "terminal",
            bg: Color::Reset,
            main_bg: Color::Reset,
            main_fg: Color::Reset,
            title: Color::Reset,
            hi_fg: Color::Reset,
            selected_bg: Color::DarkGray,
            selected_fg: Color::Reset,
            inactive_fg: Color::Gray,
            cpu_box: Color::Reset,
            mem_box: Color::Reset,
            net_box: Color::Reset,
            disk_box: Color::Reset,
            proc_box: Color::Reset,
            gpu_box: Color::Reset,
            batt_box: Color::Reset,
            graph_cpu: Color::Reset,
            graph_mem: Color::Reset,
            graph_net: Color::Reset,
            graph_disk: Color::Reset,
            graph_gpu: Color::Reset,
            meter_cpu: Color::Reset,
            meter_mem: Color::Reset,
            meter_gpu: Color::Reset,
            proc_pause_bg: Color::DarkGray,
            proc_banner_fg: Color::Reset,
            followed_bg: Color::DarkGray,
            followed_fg: Color::Reset,
            temp: Color::Reset,
            clock: Color::Reset,
        }
    }

    // ─── Pink (default) ─────────────────────────────────────────────────
    pub fn pink() -> Self {
        Self {
            name: "pink",
            bg: Color::Rgb(0x1A, 0x1A, 0x2E),
            main_bg: Color::Rgb(0x1A, 0x1A, 0x2E),
            main_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            title: Color::Rgb(0xFF, 0x8F, 0xAB),
            hi_fg: Color::Rgb(0xFF, 0xB7, 0xC9),
            selected_bg: Color::Rgb(0x3A, 0x2A, 0x44),
            selected_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            inactive_fg: Color::Rgb(0x66, 0x66, 0x88),
            cpu_box: Color::Rgb(0xFF, 0x8F, 0xAB),
            mem_box: Color::Rgb(0xC9, 0xA9, 0xFF),
            net_box: Color::Rgb(0xA9, 0xFF, 0xD1),
            disk_box: Color::Rgb(0xFF, 0xB7, 0xC9),
            proc_box: Color::Rgb(0xFF, 0x8F, 0xAB),
            gpu_box: Color::Rgb(0xC9, 0xA9, 0xFF),
            batt_box: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_cpu: Color::Rgb(0xFF, 0x8F, 0xAB),
            graph_mem: Color::Rgb(0xC9, 0xA9, 0xFF),
            graph_net: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_disk: Color::Rgb(0xFF, 0xB7, 0xC9),
            graph_gpu: Color::Rgb(0xC9, 0xA9, 0xFF),
            meter_cpu: Color::Rgb(0xFF, 0x8F, 0xAB),
            meter_mem: Color::Rgb(0xC9, 0xA9, 0xFF),
            meter_gpu: Color::Rgb(0xC9, 0xA9, 0xFF),
            proc_pause_bg: Color::Rgb(0x3A, 0x2A, 0x44),
            proc_banner_fg: Color::Rgb(0xFF, 0xB7, 0xC9),
            followed_bg: Color::Rgb(0x44, 0x2A, 0x3A),
            followed_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            temp: Color::Rgb(0xFF, 0x6B, 0x91),
            clock: Color::Rgb(0xFF, 0xB7, 0xC9),
        }
    }

    // ─── Lavender ───────────────────────────────────────────────────────
    pub fn lavender() -> Self {
        let base = Self::pink();
        Self { name: "lavender",
            cpu_box: Color::Rgb(0xB0, 0x8F, 0xFF),
            mem_box: Color::Rgb(0xB0, 0x8F, 0xFF),
            net_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            disk_box: Color::Rgb(0xB0, 0x8F, 0xFF),
            proc_box: Color::Rgb(0xB0, 0x8F, 0xFF),
            gpu_box: Color::Rgb(0xB0, 0x8F, 0xFF),
            batt_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            graph_cpu: Color::Rgb(0xCC, 0xB5, 0xFF),
            graph_mem: Color::Rgb(0xCC, 0xB5, 0xFF),
            graph_net: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_disk: Color::Rgb(0xCC, 0xB5, 0xFF),
            graph_gpu: Color::Rgb(0xCC, 0xB5, 0xFF),
            meter_cpu: Color::Rgb(0xCC, 0xB5, 0xFF),
            meter_mem: Color::Rgb(0xCC, 0xB5, 0xFF),
            meter_gpu: Color::Rgb(0xCC, 0xB5, 0xFF),
            ..base }
    }

    // ─── Mint ───────────────────────────────────────────────────────────
    pub fn mint() -> Self {
        let base = Self::pink();
        Self { name: "mint",
            bg: Color::Rgb(0x18, 0x2E, 0x20), main_bg: Color::Rgb(0x18, 0x2E, 0x20),
            cpu_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            mem_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            net_box: Color::Rgb(0xA9, 0xD1, 0xFF),
            disk_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            proc_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            gpu_box: Color::Rgb(0x7F, 0xFF, 0xB5),
            batt_box: Color::Rgb(0xA9, 0xD1, 0xFF),
            graph_cpu: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_mem: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_net: Color::Rgb(0xA9, 0xD1, 0xFF),
            graph_disk: Color::Rgb(0xA9, 0xFF, 0xD1),
            graph_gpu: Color::Rgb(0xA9, 0xFF, 0xD1),
            meter_cpu: Color::Rgb(0xA9, 0xFF, 0xD1),
            meter_mem: Color::Rgb(0xA9, 0xFF, 0xD1),
            meter_gpu: Color::Rgb(0xA9, 0xFF, 0xD1),
            hi_fg: Color::Rgb(0x7F, 0xFF, 0xB5),
            title: Color::Rgb(0x7F, 0xFF, 0xB5),
            inactive_fg: Color::Rgb(0x55, 0x88, 0x66),
            clock: Color::Rgb(0xA9, 0xFF, 0xD1),
            temp: Color::Rgb(0x4F, 0xFF, 0x91),
            ..base }
    }

    // ─── Sunset ─────────────────────────────────────────────────────────
    pub fn sunset() -> Self {
        let base = Self::pink();
        Self { name: "sunset",
            bg: Color::Rgb(0x2E, 0x1A, 0x18), main_bg: Color::Rgb(0x2E, 0x1A, 0x18),
            cpu_box: Color::Rgb(0xFF, 0xA8, 0x7F),
            mem_box: Color::Rgb(0xFF, 0xA8, 0x7F),
            net_box: Color::Rgb(0xFF, 0xCC, 0xA9),
            disk_box: Color::Rgb(0xFF, 0xA8, 0x7F),
            proc_box: Color::Rgb(0xFF, 0xA8, 0x7F),
            gpu_box: Color::Rgb(0xFF, 0xA8, 0x7F),
            batt_box: Color::Rgb(0xFF, 0xCC, 0xA9),
            graph_cpu: Color::Rgb(0xFF, 0xCC, 0xA9),
            graph_mem: Color::Rgb(0xFF, 0xCC, 0xA9),
            graph_net: Color::Rgb(0xFF, 0xA9, 0xD1),
            graph_disk: Color::Rgb(0xFF, 0xCC, 0xA9),
            graph_gpu: Color::Rgb(0xFF, 0xCC, 0xA9),
            meter_cpu: Color::Rgb(0xFF, 0xCC, 0xA9),
            meter_mem: Color::Rgb(0xFF, 0xCC, 0xA9),
            meter_gpu: Color::Rgb(0xFF, 0xCC, 0xA9),
            hi_fg: Color::Rgb(0xFF, 0xA8, 0x7F),
            title: Color::Rgb(0xFF, 0xA8, 0x7F),
            inactive_fg: Color::Rgb(0x88, 0x66, 0x55),
            clock: Color::Rgb(0xFF, 0xCC, 0xA9),
            temp: Color::Rgb(0xFF, 0x8C, 0x4F),
            ..base }
    }

    // ─── Cyber ──────────────────────────────────────────────────────────
    pub fn cyber() -> Self {
        Self { name: "cyber",
            bg: Color::Rgb(0x0A, 0x0A, 0x14), main_bg: Color::Rgb(0x0A, 0x0A, 0x14),
            main_fg: Color::Rgb(0xCC, 0xCC, 0xCC),
            title: Color::Rgb(0xFF, 0x00, 0x88),
            hi_fg: Color::Rgb(0x00, 0xFF, 0xCC),
            selected_bg: Color::Rgb(0x20, 0x10, 0x30),
            selected_fg: Color::Rgb(0xFF, 0x00, 0xFF),
            inactive_fg: Color::Rgb(0x44, 0x44, 0x66),
            cpu_box: Color::Rgb(0xFF, 0x00, 0x88),
            mem_box: Color::Rgb(0x88, 0x00, 0xFF),
            net_box: Color::Rgb(0x00, 0xFF, 0xCC),
            disk_box: Color::Rgb(0xFF, 0x00, 0x88),
            proc_box: Color::Rgb(0x88, 0x00, 0xFF),
            gpu_box: Color::Rgb(0x00, 0xFF, 0xCC),
            batt_box: Color::Rgb(0x00, 0xFF, 0xCC),
            graph_cpu: Color::Rgb(0xFF, 0x00, 0x88),
            graph_mem: Color::Rgb(0x88, 0x00, 0xFF),
            graph_net: Color::Rgb(0x00, 0xFF, 0xCC),
            graph_disk: Color::Rgb(0xFF, 0x00, 0x88),
            graph_gpu: Color::Rgb(0x00, 0xFF, 0xCC),
            meter_cpu: Color::Rgb(0xFF, 0x00, 0x88),
            meter_mem: Color::Rgb(0x88, 0x00, 0xFF),
            meter_gpu: Color::Rgb(0x00, 0xFF, 0xCC),
            proc_pause_bg: Color::Rgb(0x20, 0x10, 0x20),
            proc_banner_fg: Color::Rgb(0xFF, 0x00, 0x88),
            followed_bg: Color::Rgb(0x20, 0x00, 0x20),
            followed_fg: Color::Rgb(0xFF, 0x00, 0xFF),
            temp: Color::Rgb(0xFF, 0x44, 0x44),
            clock: Color::Rgb(0x00, 0xFF, 0xCC),
        }
    }

    // ─── Monochrome ─────────────────────────────────────────────────────
    pub fn monochrome() -> Self {
        Self { name: "monochrome",
            bg: Color::Rgb(0x10, 0x10, 0x10), main_bg: Color::Rgb(0x10, 0x10, 0x10),
            main_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            title: Color::Rgb(0xFF, 0xFF, 0xFF),
            hi_fg: Color::Rgb(0xAA, 0xAA, 0xAA),
            selected_bg: Color::Rgb(0x28, 0x28, 0x28),
            selected_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            inactive_fg: Color::Rgb(0x55, 0x55, 0x55),
            cpu_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            mem_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            net_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            disk_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            proc_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            gpu_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            batt_box: Color::Rgb(0xAA, 0xAA, 0xAA),
            graph_cpu: Color::Rgb(0xCC, 0xCC, 0xCC),
            graph_mem: Color::Rgb(0xCC, 0xCC, 0xCC),
            graph_net: Color::Rgb(0xCC, 0xCC, 0xCC),
            graph_disk: Color::Rgb(0xCC, 0xCC, 0xCC),
            graph_gpu: Color::Rgb(0xCC, 0xCC, 0xCC),
            meter_cpu: Color::Rgb(0xAA, 0xAA, 0xAA),
            meter_mem: Color::Rgb(0xAA, 0xAA, 0xAA),
            meter_gpu: Color::Rgb(0xAA, 0xAA, 0xAA),
            proc_pause_bg: Color::Rgb(0x28, 0x28, 0x28),
            proc_banner_fg: Color::Rgb(0xCC, 0xCC, 0xCC),
            followed_bg: Color::Rgb(0x33, 0x33, 0x33),
            followed_fg: Color::Rgb(0xFF, 0xFF, 0xFF),
            temp: Color::Rgb(0x88, 0x88, 0x88),
            clock: Color::Rgb(0xCC, 0xCC, 0xCC),
        }
    }
}

/// Config deserialization
#[derive(Debug, Deserialize)]
pub struct ThemeConfig {
    pub theme: Option<String>,
    pub color_theme: Option<String>,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self { theme: Some("terminal".to_string()), color_theme: None }
    }
}

impl ThemeConfig {
    pub fn resolved_theme(&self) -> String {
        self.color_theme
            .as_deref()
            .or(self.theme.as_deref())
            .unwrap_or("terminal")
            .to_string()
    }
}

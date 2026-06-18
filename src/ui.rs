// ui.rs 🌸 — bloom's rendering engine
// responsive, mouse-aware, no empty gaps, all cute :3

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Cell, Clear, Gauge, Paragraph, Row, Table, TableState,
};
use ratatui::Frame;

use crate::app::{App, AppMode, PanelId, ProcMode};
use crate::theme::Theme;
use crate::widgets;

// ─── Master Render ─────────────────────────────────────────────────────────

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    // ── Minimal terminal guard ───────────────────────────────────────────
    if area.height < 8 || area.width < 40 {
        let msg = Paragraph::new("🌸 terminal too small! resize me :3")
            .style(Style::new().fg(app.theme.hi_fg).bg(app.theme.bg))
            .centered();
        frame.render_widget(msg, area);

        // Reset layout info
        app.layout_info = Default::default();
        return;
    }

    // ── Overlay modes ──────────────────────────────────────────────────
    if matches!(app.mode, AppMode::Menu) {
        render_bg(frame, area, &app.theme);
        render_menu(frame, area, app);
        app.layout_info = Default::default();
        return;
    }
    if let AppMode::Searching = &app.mode {
        // Draw normal UI underneath, then overlay search bar
    }
    if let AppMode::ProcessDetail(_) = &app.mode {
        render_bg(frame, area, &app.theme);
        render_main(frame, area, app);
        render_process_detail(frame, area, app);
        app.layout_info = Default::default();
        return;
    }
    if matches!(app.mode, AppMode::ConfirmKill(_) | AppMode::ConfirmSignal(_, _) | AppMode::SignalMenu(_)) {
        render_bg(frame, area, &app.theme);
        render_main(frame, area, app);
        render_dialog(frame, area, app);
        app.layout_info = Default::default();
        return;
    }

    render_main(frame, area, app);

    // If searching, overlay the search bar
    if let AppMode::Searching = &app.mode {
        render_search_bar(frame, area, app);
    }
}

// ─── Main UI (header + panels + proc + bottom bar) ────────────────────────

fn render_main(frame: &mut Frame, area: Rect, app: &mut App) {
    let theme = &app.theme;
    let h = area.height;
    let w = area.width;

    // ── Background fill ─────────────────────────────────────────────────
    render_bg(frame, area, theme);

    // ── Header (1 line) ─────────────────────────────────────────────────
    render_header(frame, Rect { height: 1, ..area }, app);

    // ── Content area (header + bottom bar = 2 lines reserved) ───────────
    let content_y = 1u16;
    let content_h = h.saturating_sub(2);
    let content = Rect { y: content_y, height: content_h, ..area };

    // ── Responsive layout ───────────────────────────────────────────────
    // Filter out rows that only contain Proc (rendered separately as the full table)
    let real_panels: Vec<&Vec<PanelId>> = app.preset.panels.iter()
        .filter(|row| row.iter().any(|p| *p != PanelId::Proc))
        .collect();
    let panel_rows = real_panels.len();
    let total_panel_rows = panel_rows as u16;

    // Minimum height per panel row
    let min_panel_row_h = 5u16;
    let max_panel_row_h = 12u16.min(content.height / (total_panel_rows + 1).max(1));

    // Process table minimum
    let min_proc_h = 5u16;

    // Build constraints
    let mut panel_total_h = 0u16;
    let mut constraints: Vec<Constraint> = Vec::new();

    if total_panel_rows > 0 && total_panel_rows * min_panel_row_h < content.height {
        let ideal_proc_h = (content.height * 2 / 5).max(min_proc_h);
        let ideal_panels = content.height.saturating_sub(ideal_proc_h);

        if total_panel_rows > 0 && ideal_panels >= total_panel_rows * min_panel_row_h {
            let per_panel = (ideal_panels / total_panel_rows).clamp(min_panel_row_h, max_panel_row_h);
            for _ in 0..total_panel_rows {
                constraints.push(Constraint::Length(per_panel));
                panel_total_h += per_panel;
            }
            constraints.push(Constraint::Min(min_proc_h));
        } else {
            for _ in 0..total_panel_rows {
                constraints.push(Constraint::Length(min_panel_row_h));
                panel_total_h += min_panel_row_h;
            }
            let remaining = content.height.saturating_sub(panel_total_h).max(min_proc_h);
            constraints.push(Constraint::Length(remaining));
        }
    } else {
        // Very small terminal — just show process list
        constraints.push(Constraint::Fill(1));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(content);

    let proc_chunk_idx = panel_rows.min(chunks.len().saturating_sub(1));

    // Store layout info for mouse hit-testing
    if proc_chunk_idx < chunks.len() {
        app.layout_info.proc_table_y = chunks[proc_chunk_idx].y;
        app.layout_info.proc_table_rows = match app.proc_mode {
            ProcMode::List => app.processes.len(),
            ProcMode::Tree => app.proc_tree.len(),
        };
    }

    // ── Render panel rows ───────────────────────────────────────────────
    for (row_idx, row) in real_panels.iter().enumerate() {
        if row_idx >= chunks.len().saturating_sub(1) {
            break;
        }
        // Filter out Proc from mixed rows (shouldn't happen, but be safe)
        let real_panels_in_row: Vec<&PanelId> = row.iter().filter(|p| **p != PanelId::Proc).collect();
        if real_panels_in_row.is_empty() {
            continue;
        }
        let n = real_panels_in_row.len().max(1);
        let col_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Constraint::Ratio(1, n as u32); n])
            .split(chunks[row_idx]);

        for (col_idx, panel) in real_panels_in_row.iter().enumerate() {
            if col_idx >= col_chunks.len() {
                break;
            }
            let panel_area = col_chunks[col_idx];
            if panel_area.width < 14 || panel_area.height < 4 {
                continue;
            }
            match panel {
                PanelId::Cpu => render_cpu_box(frame, panel_area, app),
                PanelId::Memory => render_mem_box(frame, panel_area, app),
                PanelId::Disk => render_disk_box(frame, panel_area, app),
                PanelId::Net => render_net_box(frame, panel_area, app),
                PanelId::Gpu => render_gpu_box(frame, panel_area, app),
                PanelId::Batt => render_batt_box(frame, panel_area, app),
                PanelId::Temp => render_temp_box(frame, panel_area, app),
                PanelId::Proc => unreachable!(), // filtered out above
            }

            // Store panel rect for potential click handling
            app.layout_info.panel_rects.push(crate::app::PanelRect {
                id: **panel,
                rect: panel_area,
            });
        }
    }

    // ── Render process table ────────────────────────────────────────────
    if proc_chunk_idx < chunks.len() {
        render_proc_box(frame, chunks[proc_chunk_idx], app);
    }

    // ── Bottom bar (1 line) ─────────────────────────────────────────────
    render_bottom_bar(frame, Rect { y: h.saturating_sub(1), height: 1, ..area }, app);


}

fn render_bg(frame: &mut Frame, area: Rect, theme: &Theme) {
    // Only paint a background if it's an explicit color (not Reset/transparent)
    if theme.bg != Color::Reset {
        frame.render_widget(
            Block::default().style(Style::new().bg(theme.bg)),
            area,
        );
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// HEADER
// ═══════════════════════════════════════════════════════════════════════════

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let sparkle = match app.anim_frame % 12 {
        0 | 6 => "🌸", 1 | 7 => "💖", 2 | 8 => "✨",
        3 | 9 => "🩷", 4 | 10 => "🦋", _ => "💗",
    };

    let mode_str = match &app.mode {
        AppMode::Searching => format!(" 🔍 search: {}█", app.filter_text),
        AppMode::ConfirmKill(pid) => format!(" ⚠ kill {}? [y/n]", pid),
        AppMode::ConfirmSignal(pid, sig) => format!(" ⚠ send {:?} to {}? [y/n]", sig, pid),
        AppMode::SignalMenu(_) => " 📡 signal: 1:TERM 2:KILL 3:HUP 4:INT 5:QUIT 6:STOP 7:CONT 8:USR1 9:USR2".into(),
        AppMode::ProcessDetail(_) => " 🔍 detail".into(),
        AppMode::Menu => " 📋 menu".into(),
        AppMode::Normal => {
            let mut s = String::new();
            if app.proc_paused { s.push_str(" ⏸"); }
            if app.follow_pid.is_some() { s.push_str(" 📎"); }
            if app.paused { s.push_str(" ❄"); }
            if !app.filter_text.is_empty() && app.proc_mode == ProcMode::List {
                s.push_str(&format!(" 🔍\"{}\"", app.filter_text));
            }
            s
        }
    };

    let center = format!(" {} bloom v1.0.0 {} ⋆｡°✩ {} ", sparkle, sparkle, app.theme.name);

    // Build header spans — truncate if terminal is narrow
    let header_line = if area.width < 60 {
        Line::from(vec![
            Span::styled(&mode_str, Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD)),
        ])
    } else {
        Line::from(vec![
            Span::styled(&mode_str, Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(&center, Style::new().fg(theme.title).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!(" {} {}", app.boot_info.hostname, app.boot_info.os_name),
                Style::new().fg(theme.inactive_fg),
            ),
        ])
    };

    let header = Paragraph::new(header_line)
        .style(Style::new().bg(theme.bg))
        .centered();
    frame.render_widget(header, area);
}

// ═══════════════════════════════════════════════════════════════════════════
// SEARCH BAR OVERLAY
// ═══════════════════════════════════════════════════════════════════════════

fn render_search_bar(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let prompt = format!(" 🔍 search: {}█", app.filter_text);
    let prompt_len = prompt.len() as u16;
    let pw = (prompt_len + 4).min(area.width);
    let px = area.width.saturating_sub(pw) / 2;
    let py = 1u16; // right below header

    let popup = Rect { x: px, y: py, width: pw, height: 3 };
    let block = Block::bordered()
        .border_set(widgets::rounded_set())
        .border_style(Style::new().fg(theme.hi_fg))
        .style(Style::new().bg(theme.bg));
    let inner = block.inner(popup);
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(&prompt, Style::new().fg(theme.main_fg))))
            .style(Style::new().bg(theme.bg)),
        inner,
    );
}

// ═══════════════════════════════════════════════════════════════════════════
// DIALOG (confirm kill/signal)
// ═══════════════════════════════════════════════════════════════════════════

fn render_dialog(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let (msg, extra): (String, String) = match &app.mode {
        AppMode::ConfirmKill(pid) => (format!(" Kill PID {}? ", pid), " [y]es / [n]o ".into()),
        AppMode::ConfirmSignal(pid, sig) => (format!(" Send {:?} to PID {}? ", sig, pid), " [y]es / [n]o ".into()),
        AppMode::SignalMenu(pid) => (format!(" Signal PID {}? ", pid), " 1:TERM 2:KILL 3:HUP 4:INT 5:QUIT 6:STOP 7:CONT 8:USR1 9:USR2 ".into()),
        _ => return,
    };

    let pw = (msg.len() as u16 + extra.len() as u16 + 6).min(area.width).max(30);
    let ph = 5u16.min(area.height).max(3);
    let popup = Rect {
        x: area.width.saturating_sub(pw) / 2,
        y: area.height.saturating_sub(ph) / 2,
        width: pw, height: ph,
    };

    let block = Block::bordered()
        .border_set(widgets::rounded_set())
        .border_style(Style::new().fg(theme.hi_fg))
        .style(Style::new().bg(theme.bg));
    let inner = block.inner(popup);
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);
    let lines = vec![
        Line::from(Span::styled(&msg, Style::new().fg(theme.main_fg).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(&extra, Style::new().fg(theme.inactive_fg))),
    ];
    frame.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.bg)), inner);
}

// ═══════════════════════════════════════════════════════════════════════════
// CPU BOX
// ═══════════════════════════════════════════════════════════════════════════

fn render_cpu_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let freq = app.cpu_info.frequency;
    let freq_str = if freq > 0 { format!(" {}MHz", freq) } else { String::new() };
    let title = format!("CPU{}", freq_str);
    let clock = &app.clock_str;

    let block = widgets::themed_box_dual(&title, clock, theme, "cpu");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let ih = inner.height;
    if ih < 3 { return; }

    let gauge_h = 1u16.min(ih.saturating_sub(2));
    let rem_h = ih.saturating_sub(gauge_h);
    let cores_h = (rem_h / 2).max(1);
    let graph_h = rem_h.saturating_sub(cores_h).max(1);

    let mut y = inner.y;

    // CPU gauge (compact: single line percentage bar)
    if gauge_h > 0 {
        let gauge_area = Rect { y, height: gauge_h, ..inner };
        let gauge = Gauge::default()
            .gauge_style(Style::new().fg(theme.graph_cpu).bg(theme.bg))
            .percent(app.cpu_gauge.display_percent())
            .label(Span::styled(
                format!(" {:.1}% ", app.cpu_gauge.target * 100.0),
                Style::new().fg(theme.main_fg).add_modifier(Modifier::BOLD),
            ));
        frame.render_widget(gauge, gauge_area);
        y += gauge_h;
    }

    // Per-core mini bars (compact)
    if cores_h > 0 {
        let cores = app.system.cpus();
        let per_line = (cores.len() + cores_h.saturating_sub(1) as usize) / cores_h.max(1) as usize;
        let per_line = per_line.max(1);
        let mut lines = Vec::new();
        for chunk in cores.chunks(per_line) {
            let spans: Vec<Span> = chunk.iter().map(|c| {
                let pct = c.cpu_usage() as u16;
                let bar_w = ((area.width as usize / per_line).saturating_sub(6)).min(10).max(3);
                let filled = (pct as usize * bar_w / 100).min(bar_w);
                let empty = bar_w.saturating_sub(filled);
                let bar = "█".repeat(filled) + "░".repeat(empty).as_str();
                let name = c.name().replace("CPU ", "");
                Span::styled(format!("{:>2}{} ", name, bar), Style::new().fg(theme.graph_cpu))
            }).collect();
            lines.push(Line::from(spans));
        }
        if !lines.is_empty() {
            let core_area = Rect { y, height: lines.len().min(cores_h as usize) as u16, ..inner };
            frame.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.bg)), core_area);
            y += core_area.height;
        }
    }

    // Graph (fill remaining)
    if graph_h > 0 && ih > 1 {
        let spark_data = app.cpu_history.as_u64_slice();
        if !spark_data.is_empty() && graph_h > 0 {
            let graph_area = Rect { y, height: graph_h.min(inner.y + ih - y).max(1), ..inner };
            let lines = widgets::block_graph(&spark_data, graph_area.height, theme.graph_cpu, 100);
            frame.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.bg)), graph_area);
        } else {
            let blank = Rect { y, height: graph_h.min(inner.y + ih - y).max(1), ..inner };
            frame.render_widget(Block::default().style(Style::new().bg(theme.bg)), blank);
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// MEMORY BOX
// ═══════════════════════════════════════════════════════════════════════════

fn render_mem_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("MEMORY", theme, "mem");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let ih = inner.height;
    if ih < 4 { return; }

    let total = app.system.total_memory();
    let used = app.system.used_memory();
    let total_swap = app.system.total_swap();
    let used_swap = app.system.used_swap();

    let gauge_h = 1u16;
    let swap_h = if total_swap > 0 { 1u16 } else { 0u16 };
    let graph_h = ih.saturating_sub(gauge_h + swap_h).max(1);

    let mut y = inner.y;

    // RAM
    let ram_gauge = Gauge::default()
        .gauge_style(Style::new().fg(theme.graph_mem).bg(theme.bg))
        .percent(app.mem_gauge.display_percent())
        .label(Span::styled(
            format!(" RAM {} / {} ", widgets::format_bytes(used), widgets::format_bytes(total)),
            Style::new().fg(theme.main_fg),
        ));
    frame.render_widget(ram_gauge, Rect { y, height: gauge_h, ..inner });
    y += gauge_h;

    // Swap
    if swap_h > 0 {
        let swap_pct = (used_swap as f64 / total_swap as f64 * 100.0) as u16;
        let swap_gauge = Gauge::default()
            .gauge_style(Style::new().fg(theme.graph_net).bg(theme.bg))
            .percent(swap_pct)
            .label(Span::styled(
                format!(" SWAP {} / {} ", widgets::format_bytes(used_swap), widgets::format_bytes(total_swap)),
                Style::new().fg(theme.inactive_fg),
            ));
        frame.render_widget(swap_gauge, Rect { y, height: swap_h, ..inner });
        y += swap_h;
    }

    // Graph
    if graph_h > 0 {
        let spark_data = app.mem_history.as_u64_slice();
        if !spark_data.is_empty() && graph_h > 0 {
            let graph_area = Rect { y, height: graph_h.max(1), ..inner };
            let lines = widgets::block_graph(&spark_data, graph_area.height, theme.graph_mem, 100);
            frame.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.bg)), graph_area);
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// DISK BOX
// ═══════════════════════════════════════════════════════════════════════════

fn render_disk_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("DISKS", theme, "disk");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let ih = inner.height;
    if ih < 2 { return; }

    if app.disk_stats.is_empty() {
        frame.render_widget(
            Paragraph::new(" no disks ").style(Style::new().fg(theme.inactive_fg).bg(theme.bg)),
            inner,
        );
        return;
    }

    let n = app.disk_stats.len().min((ih / 2).max(1) as usize);
    let row_h = (ih / n as u16).min(2).max(1);
    let total_h = (n as u16 * row_h).min(ih);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Length(row_h); n])
        .split(Rect { height: total_h, ..inner });

    for (i, disk) in app.disk_stats.iter().enumerate().take(n) {
        if i >= chunks.len() { break; }
        let used = disk.total.saturating_sub(disk.available);
        let pct = if disk.total > 0 { (used as f64 / disk.total as f64 * 100.0) as u16 } else { 0 };
        let label = format!(" {} {} / {} ", disk.name, widgets::format_bytes(used), widgets::format_bytes(disk.total));
        let gauge = Gauge::default()
            .gauge_style(Style::new().fg(theme.graph_disk).bg(theme.bg))
            .percent(pct.min(100))
            .label(Span::styled(&label, Style::new().fg(theme.main_fg)));
        frame.render_widget(gauge, chunks[i]);
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// NETWORK BOX
// ═══════════════════════════════════════════════════════════════════════════

fn render_net_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("NETWORK", theme, "net");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let ih = inner.height;
    if ih < 3 { return; }

    let gauge_h = 1u16;
    let tx_h = 1u16;
    let info_h = 1u16;
    let total_content = gauge_h + tx_h + info_h;
    let remaining = ih.saturating_sub(total_content);

    let mut y = inner.y;

    let rx_pct = 100u16.min((app.net_stats.rx_rate as f64 / 10_000_000.0 * 100.0) as u16);
    let tx_pct = 100u16.min((app.net_stats.tx_rate as f64 / 10_000_000.0 * 100.0) as u16);

    let rx_gauge = Gauge::default()
        .gauge_style(Style::new().fg(theme.graph_net).bg(theme.bg))
        .percent(rx_pct)
        .label(Span::styled(format!(" ▼ RX {} ", widgets::format_rate(app.net_stats.rx_rate)), Style::new().fg(theme.main_fg)));
    frame.render_widget(rx_gauge, Rect { y, height: gauge_h, ..inner });
    y += gauge_h;

    let tx_gauge = Gauge::default()
        .gauge_style(Style::new().fg(theme.graph_mem).bg(theme.bg))
        .percent(tx_pct)
        .label(Span::styled(format!(" ▲ TX {} ", widgets::format_rate(app.net_stats.tx_rate)), Style::new().fg(theme.main_fg)));
    frame.render_widget(tx_gauge, Rect { y, height: tx_h, ..inner });
    y += tx_h;

    let total_line = Line::from(vec![
        Span::styled(format!(" tot: {} / {}", widgets::format_bytes(app.net_stats.total_rx), widgets::format_bytes(app.net_stats.total_tx)), Style::new().fg(theme.inactive_fg)),
    ]);
    frame.render_widget(Paragraph::new(total_line).style(Style::new().bg(theme.bg)), Rect { y, height: info_h, ..inner });
    y += info_h;

    // Fill any remaining space with bg
    if remaining > 0 {
        frame.render_widget(Block::default().style(Style::new().bg(theme.bg)), Rect { y, height: remaining, ..inner });
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// GPU / BATTERY / TEMP — placeholder panels
// ═══════════════════════════════════════════════════════════════════════════

fn render_gpu_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("GPU", theme, "gpu");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(" ✨ GPU coming soon! ").style(Style::new().fg(theme.inactive_fg).bg(theme.bg)).centered(),
        inner,
    );
}

fn render_batt_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("BATTERY", theme, "batt");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(" 🔋 battery coming soon! ").style(Style::new().fg(theme.inactive_fg).bg(theme.bg)).centered(),
        inner,
    );
}

fn render_temp_box(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let block = widgets::themed_box("TEMPS", theme, "cpu");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(" 🌡️  temp sensors coming soon! ").style(Style::new().fg(theme.inactive_fg).bg(theme.bg)).centered(),
        inner,
    );
}

// ═══════════════════════════════════════════════════════════════════════════
// PROCESS BOX
// ═══════════════════════════════════════════════════════════════════════════

fn render_proc_box(frame: &mut Frame, area: Rect, app: &App) {
    if area.width < 20 || area.height < 3 { return; }
    let theme = &app.theme;

    let paused_label = if app.proc_paused { " ⏸" } else { "" };
    let follow_label = app.follow_pid.map(|_| " 📎").unwrap_or("");
    let filter_label = if !app.filter_text.is_empty() {
        format!(" \"{}\"", app.filter_text)
    } else {
        String::new()
    };

    let list_len = match app.proc_mode {
        ProcMode::List => app.processes.len(),
        ProcMode::Tree => app.proc_tree.len(),
    };

    let title = format!(
        "PROCESSES [{}{}]{} {}{} {}",
        app.sort_mode.label(),
        if app.sort_asc { "↑" } else { "↓" },
        match app.proc_mode { ProcMode::List => "", ProcMode::Tree => " 🌳" },
        paused_label, follow_label,
        if filter_label.is_empty() {
            format!("{}", list_len)
        } else {
            format!("\"{}\" {}", app.filter_text, list_len)
        }
    );

    let block = widgets::themed_box(&title, theme, "proc");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Determine which list to show
    let list: Vec<&crate::app::ProcessInfo> = match app.proc_mode {
        ProcMode::List => app.processes.iter().collect(),
        ProcMode::Tree => app.proc_tree.iter().map(|(_, p)| p).collect(),
    };

    if list.is_empty() {
        frame.render_widget(
            Paragraph::new(" no processes :3 ").style(Style::new().fg(theme.inactive_fg).bg(theme.bg)).centered(),
            inner,
        );
        return;
    }

    let visible_rows = (inner.height.saturating_sub(1) as usize).max(1);
    let half = visible_rows / 2;
    let start = app.selected_idx.saturating_sub(half);
    let end = (start + visible_rows).min(list.len());

    if start >= end { return; }

    // Column widths
    let pid_w = 7u16;
    let name_w = inner.width.saturating_sub(pid_w + 7 + 7 + 1); // 7 for CPU%, 7 for MEM%, 1 for spaces
    let name_w = name_w.max(4) as usize;

    let rows: Vec<Row> = list[start..end].iter().map(|info| {
        let total_mem = app.system.total_memory();
        let mem_pct = if total_mem > 0 { info.memory as f64 / total_mem as f64 * 100.0 } else { 0.0 };
        let name = if matches!(app.proc_mode, ProcMode::Tree) {
            let depth = app.proc_tree.iter().find(|(_, p)| p.pid == info.pid).map(|(d, _)| *d).unwrap_or(0);
            format!("{}{}", "  ".repeat(depth), info.name)
        } else {
            info.name.clone()
        };
        let cpu_sty = cpu_gradient(info.cpu_usage, theme);
        let cells = vec![
            Cell::from(Span::styled(truncate_pid(info.pid, pid_w as usize), Style::new().fg(theme.inactive_fg))),
            Cell::from(Span::styled(widgets::truncate(&name, name_w), Style::new().fg(theme.main_fg))),
            Cell::from(Span::styled(format!("{:>6.1}", info.cpu_usage), cpu_sty)),
            Cell::from(Span::styled(format!("{:>6.1}", mem_pct), Style::new().fg(theme.graph_mem))),
        ];
        Row::new(cells).height(1)
    }).collect();

    let table = Table::new(rows, vec![
        Constraint::Length(pid_w),
        Constraint::Min(name_w as u16),
        Constraint::Length(7),
        Constraint::Length(7),
    ])
    .header(
        Row::new(vec![
            Cell::from(Span::styled("PID", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled("NAME", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled("CPU%", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled("MEM%", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))),
        ]).style(Style::new().bg(theme.bg)).height(1),
    )
    .row_highlight_style(Style::new().bg(theme.selected_bg))
    .highlight_symbol("  ");

    let mut state = TableState::default();
    state.select(Some(app.selected_idx.saturating_sub(start)));
    frame.render_stateful_widget(table, inner, &mut state);
}

/// Format PID with truncation
fn truncate_pid(pid: sysinfo::Pid, max: usize) -> String {
    let s = format!("{}", pid);
    if s.len() <= max {
        format!("{:>width$}", s, width = max)
    } else {
        format!("…{}", &s[s.len() - max + 1..])
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// PROCESS DETAIL POPUP
// ═══════════════════════════════════════════════════════════════════════════

fn render_process_detail(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;

    // Find the pid from the current mode
    let pid = match &app.mode {
        AppMode::ProcessDetail(pid) => *pid,
        _ => return,
    };

    let info = app.processes.iter().find(|p| p.pid == pid);

    let pw = 52u16.min(area.width).max(32);
    let ph = 18u16.min(area.height).max(8);
    let popup = Rect {
        x: area.width.saturating_sub(pw) / 2,
        y: area.height.saturating_sub(ph) / 2,
        width: pw, height: ph,
    };

    let block = Block::bordered()
        .title(" Process Detail ")
        .border_set(widgets::rounded_set())
        .border_style(Style::new().fg(theme.title))
        .style(Style::new().bg(theme.bg));
    let inner = block.inner(popup);
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);

    if let Some(p) = info {
        let total_mem = app.system.total_memory();
        let mem_pct = if total_mem > 0 { p.memory as f64 / total_mem as f64 * 100.0 } else { 0.0 };
        let parent_info = p.parent.and_then(|pp| app.processes.iter().find(|cp| cp.pid == pp));
        let parent_str = parent_info.map(|pp| pp.name.as_str()).unwrap_or("(none)");

        let lines = vec![
            Line::from(Span::styled(format!(" PID:       {}", p.pid), Style::new().fg(theme.main_fg))),
            Line::from(Span::styled(format!(" Name:      {}", p.name), Style::new().fg(theme.main_fg))),
            Line::from(Span::styled(format!(" Parent:    {} ({})", parent_str, p.parent.map(|pp| format!("{}", pp)).unwrap_or_else(|| "-".into())), Style::new().fg(theme.inactive_fg))),
            Line::from(Span::styled(format!(" CPU:       {:.1}%", p.cpu_usage), Style::new().fg(theme.graph_cpu))),
            Line::from(Span::styled(format!(" Memory:    {} ({:.1}%)", widgets::format_bytes(p.memory), mem_pct), Style::new().fg(theme.graph_mem))),
            Line::from(Span::styled(format!(" State:     {}", p.state), Style::new().fg(theme.inactive_fg))),
            Line::from(Span::styled(format!(" Cmd:       {}", widgets::truncate(&p.cmd, 40)), Style::new().fg(theme.inactive_fg))),
            Line::from(Span::styled("", Style::new().fg(theme.inactive_fg))),
            Line::from(Span::styled(" [Esc/q] close ", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))),
        ];
        frame.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.bg)), inner);
    } else {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(" process not found ", Style::new().fg(theme.inactive_fg))))
                .style(Style::new().bg(theme.bg)).centered(), inner,
        );
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// MENU OVERLAY
// ═══════════════════════════════════════════════════════════════════════════

fn render_menu(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;

    let pw = 50u16.min(area.width).max(30);
    let ph = 24u16.min(area.height).max(10);
    let popup = Rect {
        x: area.width.saturating_sub(pw) / 2,
        y: area.height.saturating_sub(ph) / 2,
        width: pw, height: ph,
    };

    let block = Block::bordered()
        .title(" 📋 bloom menu ")
        .border_set(widgets::rounded_set())
        .border_style(Style::new().fg(theme.title))
        .style(Style::new().bg(theme.bg));
    let inner = block.inner(popup);
    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);

    let current_preset = &app.presets[app.current_preset_idx];
    let preset_names: Vec<&str> = app.presets.iter().map(|p| p.name.as_str()).collect();
    let themes_list = crate::theme::Theme::all();

    let mut items = vec![
        Line::from(Span::styled(" SETTINGS", Style::new().fg(theme.title).add_modifier(Modifier::BOLD))),
        Line::from(vec![
            Span::styled("  [t] theme: ", Style::new().fg(theme.inactive_fg)),
            Span::styled(app.theme.name, Style::new().fg(theme.main_fg)),
        ]),
        Line::from(vec![
            Span::styled("  [Tab] preset: ", Style::new().fg(theme.inactive_fg)),
            Span::styled(&current_preset.name, Style::new().fg(theme.main_fg)),
        ]),
        Line::from(vec![
            Span::styled("  [Space] pause: ", Style::new().fg(theme.inactive_fg)),
            Span::styled(if app.paused { "yes" } else { "no" }, Style::new().fg(theme.main_fg)),
        ]),
        Line::from(Span::styled("", Style::new().fg(theme.inactive_fg))),
        Line::from(Span::styled(" THEMES", Style::new().fg(theme.title).add_modifier(Modifier::BOLD))),
    ];
    for th in &themes_list {
        let marker = if th.name == app.theme.name { " ◉" } else { " ○" };
        items.push(Line::from(vec![
            Span::styled(format!("{}", marker), Style::new().fg(theme.main_fg)),
            Span::styled(th.name, Style::new().fg(theme.main_fg)),
        ]));
    }
    items.push(Line::from(Span::styled("", Style::new().fg(theme.inactive_fg))));
    items.push(Line::from(Span::styled(" PRESETS", Style::new().fg(theme.title).add_modifier(Modifier::BOLD))));
    for p in &preset_names {
        let marker = if *p == current_preset.name { " ◉" } else { " ○" };
        items.push(Line::from(vec![
            Span::styled(format!("{}", marker), Style::new().fg(theme.main_fg)),
            Span::styled(*p, Style::new().fg(theme.main_fg)),
        ]));
    }
    items.push(Line::from(Span::styled("", Style::new().fg(theme.inactive_fg))));
    items.push(Line::from(Span::styled(" [Esc/q] close", Style::new().fg(theme.hi_fg).add_modifier(Modifier::BOLD))));

    frame.render_widget(Paragraph::new(items).style(Style::new().bg(theme.bg)), inner);
}

// ═══════════════════════════════════════════════════════════════════════════
// BOTTOM BAR
// ═══════════════════════════════════════════════════════════════════════════

fn render_bottom_bar(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let uptime = widgets::format_uptime(app.boot_info.uptime_secs);

    // Core keybinds only — rest are in the [m] menu
    let keys = [
        ("q", "quit"), ("↑↓", "sel"), ("s", "sort"), ("/", "find"),
        ("x", "kill"), ("v", "info"), ("m", "menu"),
    ];

    let mut spans = vec![
        Span::styled(format!(" {} ", uptime), Style::new().fg(theme.inactive_fg)),
        Span::styled("│ ", Style::new().fg(theme.inactive_fg)),
    ];

    let mut used = (uptime.len() + 4) as u16;
    for (key, desc) in &keys {
        let seg = format!("{}:{} ", key, desc);
        if used + seg.len() as u16 > area.width {
            break;
        }
        spans.push(Span::styled(format!("{}", key), Style::new().fg(theme.title).add_modifier(Modifier::BOLD)));
        spans.push(Span::styled(format!(":{} ", desc), Style::new().fg(theme.inactive_fg)));
        used += seg.len() as u16;
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme.apply_bg(Style::new())),
        area,
    );
}

// ═══════════════════════════════════════════════════════════════════════════
// HELPERS
// ═══════════════════════════════════════════════════════════════════════════

fn cpu_gradient(cpu_usage: f32, theme: &Theme) -> Style {
    let pct = (cpu_usage.clamp(0.0, 100.0) / 100.0) as f64;
    let (sr, sg, sb) = color_to_rgb(theme.graph_cpu);
    let (er, eg, eb) = color_to_rgb(theme.temp);
    Style::new().fg(Color::Rgb(
        lerp(sr as f64, er as f64, pct),
        lerp(sg as f64, eg as f64, pct),
        lerp(sb as f64, eb as f64, pct),
    ))
}

fn color_to_rgb(c: Color) -> (u8, u8, u8) {
    match c {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (128, 128, 128), // default grey for non-RGB colors
    }
}

fn lerp(a: f64, b: f64, t: f64) -> u8 {
    (a + (b - a) * t).clamp(0.0, 255.0) as u8
}

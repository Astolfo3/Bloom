// app.rs 🌸 — core state machine for bloom
// handles all the data, events, and panel logic like btop++

use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, MouseEventKind};
use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Networks, Pid, ProcessesToUpdate, Signal, System,
};

use crate::theme::Theme;
use crate::widgets::{History, SmoothGauge};

// ─── Panel IDs (which boxes are shown) ─────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelId {
    Cpu,
    Memory,
    Disk,
    Net,
    Proc,
    Gpu,
    Batt,
    Temp,
}

pub const ALL_PANELS: &[PanelId] = &[
    PanelId::Cpu, PanelId::Memory, PanelId::Disk, PanelId::Net,
    PanelId::Proc, PanelId::Gpu, PanelId::Batt, PanelId::Temp,
];

// ─── Preset (saved layout) ─────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Preset {
    pub name: String,
    pub columns: u16,
    pub panels: Vec<Vec<PanelId>>, // rows of columns
}

impl Preset {
    pub fn default_preset() -> Self {
        Self {
            name: "default".into(),
            columns: 4,
            panels: vec![
                vec![PanelId::Cpu, PanelId::Memory, PanelId::Disk, PanelId::Net],
            ],
        }
    }

    pub fn minimal() -> Self {
        Self {
            name: "minimal".into(),
            columns: 2,
            panels: vec![
                vec![PanelId::Cpu, PanelId::Memory],
            ],
        }
    }

    pub fn full() -> Self {
        Self {
            name: "full".into(),
            columns: 4,
            panels: vec![
                vec![PanelId::Cpu, PanelId::Memory, PanelId::Disk, PanelId::Net],
                vec![PanelId::Gpu],
            ],
        }
    }
}

// ─── Process Modes ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum ProcMode {
    List,
    Tree,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SortMode {
    Pid,
    Cpu,
    Memory,
    Name,
}

impl SortMode {
    pub fn next(&self) -> Self {
        match self {
            Self::Pid => Self::Cpu,
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Name,
            Self::Name => Self::Pid,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::Pid => "PID",
            Self::Cpu => "CPU",
            Self::Memory => "MEM",
            Self::Name => "NAME",
        }
    }
}

// ─── App Modes (interaction states) ────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    Searching,
    ConfirmKill(Pid),
    ConfirmSignal(Pid, Signal),
    SignalMenu(Pid),
    ProcessDetail(Pid),
    Menu,
}

// ─── Layout Info (for mouse hit-testing) ─────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct LayoutInfo {
    pub proc_table_y: u16,
    pub proc_table_rows: usize,
    pub panel_rects: Vec<PanelRect>,
}

#[derive(Debug, Clone)]
pub struct PanelRect {
    pub id: PanelId,
    pub rect: ratatui::layout::Rect,
}

impl Default for PanelRect {
    fn default() -> Self {
        Self { id: PanelId::Cpu, rect: ratatui::layout::Rect::default() }
    }
}

// ─── Data structs ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct BootInfo {
    pub hostname: String,
    pub os_name: String,
    pub kernel: String,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Default)]
pub struct NetStats {
    pub rx_rate: u64,
    pub tx_rate: u64,
    pub total_rx: u64,
    pub total_tx: u64,
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: Pid,
    pub name: String,
    pub cmd: String,
    pub cpu_usage: f32,
    pub memory: u64,
    pub state: String,
    pub user: String,
    pub parent: Option<Pid>,
    pub children: Vec<Pid>,
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub total: u64,
    pub available: u64,
    // IO stats (accumulated, need to diff)
    pub read_bytes: u64,
    pub write_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub has_battery: bool,
    pub percentage: f32,
    pub status: String,
    pub time_remaining: String,
}

#[derive(Debug, Clone, Default)]
pub struct TempInfo {
    pub label: String,
    pub temperature: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CpuInfo {
    pub frequency: u64,
    pub temps: Vec<TempInfo>,
}

// ─── The Main App ──────────────────────────────────────────────────────────

pub struct App {
    pub mode: AppMode,
    pub theme: Theme,
    pub should_quit: bool,
    pub frame_count: u64,
    pub anim_frame: u64,
    pub paused: bool,

    // system data
    pub system: System,
    pub disks: Disks,
    pub networks: Networks,

    // UI layout info (populated during render)
    pub layout_info: LayoutInfo,

    // layout
    pub preset: Preset,
    pub presets: Vec<Preset>,
    pub current_preset_idx: usize,

    // CPU
    pub cpu_history: History,
    pub per_cpu_history: Vec<History>,
    pub cpu_gauge: SmoothGauge,
    pub cpu_info: CpuInfo,

    // Memory
    pub mem_history: History,
    pub mem_gauge: SmoothGauge,
    pub swap_history: History,

    // Disk
    pub disk_stats: Vec<DiskInfo>,
    pub disk_io_history: Vec<History>,

    // Network
    pub net_stats: NetStats,
    pub net_rx_history: History,
    pub net_tx_history: History,

    // Processes
    pub processes: Vec<ProcessInfo>,
    pub proc_tree: Vec<(usize, ProcessInfo)>, // (depth, info) for tree view
    pub sort_mode: SortMode,
    pub sort_asc: bool,
    pub filter_text: String,
    pub selected_idx: usize,
    pub proc_mode: ProcMode,
    pub follow_pid: Option<Pid>,
    pub proc_paused: bool,

    // Battery
    pub battery: BatteryInfo,

    // Previous values for rate calculation
    pub prev_rx: u64,
    pub prev_tx: u64,
    pub prev_disk_read: Vec<u64>,
    pub prev_disk_write: Vec<u64>,

    // Info
    pub boot_info: BootInfo,
    pub clock_str: String,
}

impl App {
    pub fn new(theme: Theme) -> Self {
        let mut system = System::new();
        system.refresh_cpu_specifics(CpuRefreshKind::everything());
        system.refresh_memory_specifics(MemoryRefreshKind::everything());
        system.refresh_processes(ProcessesToUpdate::All, true);

        let disks = Disks::new_with_refreshed_list();
        let mut networks = Networks::new_with_refreshed_list();
        networks.refresh(true);

        let num_cpus = system.cpus().len();
        let per_cpu_history = (0..num_cpus).map(|_| History::new(100)).collect();

        let prev_rx: u64 = networks.iter().map(|(_, n)| n.received()).sum();
        let prev_tx: u64 = networks.iter().map(|(_, n)| n.transmitted()).sum();

        let prev_disk_read: Vec<u64> = disks.iter().map(|d| d.usage().read_bytes).collect();
        let prev_disk_write: Vec<u64> = disks.iter().map(|d| d.usage().written_bytes).collect();

        // Count disks
        let disk_count = disks.len();
        let disk_io_history = (0..disk_count).map(|_| History::new(60)).collect();

        let boot_info = BootInfo {
            hostname: sysinfo::System::host_name().unwrap_or_default(),
            os_name: sysinfo::System::long_os_version().unwrap_or_default(),
            kernel: sysinfo::System::kernel_version().unwrap_or_default(),
            uptime_secs: sysinfo::System::uptime(),
        };

        let cpu_info = CpuInfo {
            frequency: system.cpus().first().map(|c| c.frequency()).unwrap_or(0),
            temps: Vec::new(),
        };

        let disk_stats = Self::collect_disk_info(&disks);

        let mut app = Self {
            mode: AppMode::Normal,
            theme,
            should_quit: false,
            frame_count: 0,
            anim_frame: 0,
            paused: false,

            system,
            disks,
            networks,

            layout_info: LayoutInfo::default(),

            preset: Preset::default_preset(),
            presets: vec![Preset::default_preset(), Preset::minimal(), Preset::full()],
            current_preset_idx: 0,

            cpu_history: History::new(60),
            per_cpu_history,
            cpu_gauge: SmoothGauge::new(),
            cpu_info,

            mem_history: History::new(60),
            mem_gauge: SmoothGauge::new(),
            swap_history: History::new(60),

            disk_stats,
            disk_io_history,

            net_stats: NetStats::default(),
            net_rx_history: History::new(60),
            net_tx_history: History::new(60),

            processes: Vec::new(),
            proc_tree: Vec::new(),
            sort_mode: SortMode::Cpu,
            sort_asc: false,
            filter_text: String::new(),
            selected_idx: 0,
            proc_mode: ProcMode::List,
            follow_pid: None,
            proc_paused: false,

            battery: BatteryInfo::default(),

            prev_rx,
            prev_tx,
            prev_disk_read,
            prev_disk_write,

            boot_info,
            clock_str: String::new(),
        };

        app.refresh();
        app
    }

    fn collect_disk_info(disks: &Disks) -> Vec<DiskInfo> {
        disks.iter().map(|d| DiskInfo {
            name: d.name().to_string_lossy().to_string(),
            mount: d.mount_point().to_string_lossy().to_string(),
            total: d.total_space(),
            available: d.available_space(),
            read_bytes: d.usage().read_bytes,
            write_bytes: d.usage().written_bytes,
        }).collect()
    }

    pub fn refresh(&mut self) {
        if self.paused {
            self.anim_frame = self.anim_frame.wrapping_add(1);
            return;
        }

        // CPU
        self.system.refresh_cpu_specifics(CpuRefreshKind::everything());
        let global_cpu = self.system.global_cpu_usage() as f64 / 100.0;
        self.cpu_history.push(global_cpu);
        self.cpu_gauge.set_target(global_cpu);
        for (i, cpu) in self.system.cpus().iter().enumerate() {
            if i < self.per_cpu_history.len() {
                self.per_cpu_history[i].push(cpu.cpu_usage() as f64 / 100.0);
            }
        }
        self.cpu_info.frequency = self.system.cpus().first().map(|c| c.frequency()).unwrap_or(0);

        // Memory
        self.system.refresh_memory_specifics(MemoryRefreshKind::everything());
        let total_mem = self.system.total_memory();
        let used_mem = self.system.used_memory();
        let mem_pct = if total_mem > 0 { used_mem as f64 / total_mem as f64 } else { 0.0 };
        self.mem_history.push(mem_pct);
        self.mem_gauge.set_target(mem_pct);

        let total_swap = self.system.total_swap();
        let used_swap = self.system.used_swap();
        let swap_pct = if total_swap > 0 { used_swap as f64 / total_swap as f64 } else { 0.0 };
        self.swap_history.push(swap_pct);

        // Disks
        self.disks.refresh(true);
        let new_stats = Self::collect_disk_info(&self.disks);
        // Resize history if disk count changed
        if new_stats.len() != self.disk_io_history.len() {
            while self.disk_io_history.len() < new_stats.len() {
                self.disk_io_history.push(History::new(60));
            }
            while self.disk_io_history.len() > new_stats.len() {
                self.disk_io_history.pop();
            }
        }
        // Resize prev vectors if needed
        while self.prev_disk_read.len() < new_stats.len() {
            self.prev_disk_read.push(0);
        }
        while self.prev_disk_read.len() > new_stats.len() {
            self.prev_disk_read.pop();
        }
        while self.prev_disk_write.len() < new_stats.len() {
            self.prev_disk_write.push(0);
        }
        while self.prev_disk_write.len() > new_stats.len() {
            self.prev_disk_write.pop();
        }
        // Calculate IO rates
        for (i, disk) in new_stats.iter().enumerate() {
            if i < self.disk_io_history.len() {
                let read_rate = disk.read_bytes.saturating_sub(self.prev_disk_read.get(i).copied().unwrap_or(0));
                let write_rate = disk.write_bytes.saturating_sub(self.prev_disk_write.get(i).copied().unwrap_or(0));
                let io_total = (read_rate + write_rate) as f64;
                self.disk_io_history[i].push(io_total);
            }
        }
        self.prev_disk_read = new_stats.iter().map(|d| d.read_bytes).collect();
        self.prev_disk_write = new_stats.iter().map(|d| d.write_bytes).collect();
        self.disk_stats = new_stats;

        // Network
        self.networks.refresh(true);
        let total_rx: u64 = self.networks.iter().map(|(_, n)| n.received()).sum();
        let total_tx: u64 = self.networks.iter().map(|(_, n)| n.transmitted()).sum();
        let rx_rate = total_rx.saturating_sub(self.prev_rx);
        let tx_rate = total_tx.saturating_sub(self.prev_tx);
        self.prev_rx = total_rx;
        self.prev_tx = total_tx;
        self.net_stats = NetStats { rx_rate, tx_rate, total_rx, total_tx };
        self.net_rx_history.push(rx_rate as f64);
        self.net_tx_history.push(tx_rate as f64);

        // Processes
        self.refresh_process_list();

        // Follow PID: scroll to followed process
        if let Some(follow_pid) = self.follow_pid {
            match self.proc_mode {
                ProcMode::List => {
                    if let Some(idx) = self.processes.iter().position(|p| p.pid == follow_pid) {
                        self.selected_idx = idx;
                    } else {
                        self.follow_pid = None; // process gone
                    }
                }
                ProcMode::Tree => {
                    if let Some(idx) = self.proc_tree.iter().position(|(_, p)| p.pid == follow_pid) {
                        self.selected_idx = idx;
                    } else {
                        self.follow_pid = None;
                    }
                }
            }
        }

        // Uptime
        self.boot_info.uptime_secs = sysinfo::System::uptime();

        // Advance gauges
        if !self.proc_paused {
            self.cpu_gauge.tick();
            self.mem_gauge.tick();
        }

        // Clock
        if self.frame_count % 10 == 0 {
            let now = chrono::Local::now();
            self.clock_str = now.format("%H:%M:%S").to_string();
        }

        self.anim_frame = self.anim_frame.wrapping_add(1);
    }

    fn refresh_process_list(&mut self) {
        let mut procs: Vec<(Pid, String, String, f32, u64, String, String, Option<Pid>)> = self
            .system.processes().iter()
            .map(|(pid, p)| {
                let cmd = if p.cmd().is_empty() {
                    p.name().to_string_lossy().to_string()
                } else {
                    p.cmd().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join(" ")
                };
                (
                    *pid,
                    p.name().to_string_lossy().to_string(),
                    cmd,
                    p.cpu_usage(),
                    p.memory(),
                    p.status().to_string(),
                    String::new(), // user (placeholder)
                    p.parent(),
                )
            })
            .collect();

        // Filter
        if !self.filter_text.is_empty() {
            let f = self.filter_text.to_lowercase();
            procs.retain(|(_, name, cmd, _, _, _, _, _)| {
                name.to_lowercase().contains(&f) || cmd.to_lowercase().contains(&f)
            });
        }

        // Sort
        match self.sort_mode {
            SortMode::Pid => procs.sort_by_key(|(pid, _, _, _, _, _, _, _)| *pid),
            SortMode::Cpu => procs.sort_by(|(_, _, _, a, _, _, _, _), (_, _, _, b, _, _, _, _)| {
                b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortMode::Memory => procs.sort_by_key(|(_, _, _, _, mem, _, _, _)| *mem),
            SortMode::Name => procs.sort_by(|(_, a, _, _, _, _, _, _), (_, b, _, _, _, _, _, _)| a.cmp(b)),
        }
        if self.sort_asc { procs.reverse(); }

        // Convert to ProcessInfo
        self.processes = procs.into_iter().map(|(pid, name, cmd, cpu, mem, state, _, parent)| {
            ProcessInfo {
                pid, name, cmd, cpu_usage: cpu, memory: mem, state, user: String::new(),
                parent, children: Vec::new(),
            }
        }).collect();

        // Build children lists
        let pid_map: std::collections::HashMap<Pid, usize> = self.processes.iter().enumerate()
            .map(|(i, p)| (p.pid, i)).collect();
        let children: Vec<(Pid, Pid)> = self.processes.iter()
            .filter_map(|p| p.parent.map(|parent| (parent, p.pid)))
            .filter(|(parent, _)| pid_map.contains_key(parent))
            .collect();
        for (parent, child) in &children {
            if let Some(&parent_idx) = pid_map.get(parent) {
                self.processes[parent_idx].children.push(*child);
            }
        }

        // Build tree
        self.build_tree();

        // Clamp selection
        let len = match self.proc_mode {
            ProcMode::List => self.processes.len(),
            ProcMode::Tree => self.proc_tree.len(),
        };
        self.selected_idx = if len > 0 { self.selected_idx.min(len - 1) } else { 0 };
        self.processes.truncate(200);
    }

    fn build_tree(&mut self) {
        self.proc_tree.clear();
        let pid_map: std::collections::HashMap<Pid, usize> = self.processes.iter().enumerate()
            .map(|(i, p)| (p.pid, i)).collect();

        // Find roots (no parent or parent not in list)
        let mut visited = vec![false; self.processes.len()];
        for i in 0..self.processes.len() {
            if visited[i] { continue; }
            let p = &self.processes[i];
            let is_root = p.parent.map_or(true, |parent| !pid_map.contains_key(&parent));
            if is_root {
                self.add_to_tree(i, 0, &pid_map, &mut visited);
            }
        }
        // Add orphans
        for i in 0..self.processes.len() {
            if !visited[i] {
                self.add_to_tree(i, 0, &pid_map, &mut visited);
            }
        }
    }

    fn add_to_tree(
        &mut self, idx: usize, depth: usize,
        pid_map: &std::collections::HashMap<Pid, usize>,
        visited: &mut Vec<bool>,
    ) {
        if idx >= self.processes.len() || visited[idx] { return; }
        visited[idx] = true;
        let info = self.processes[idx].clone();
        self.proc_tree.push((depth, info));
        for child_pid in self.processes[idx].children.clone() {
            if let Some(&child_idx) = pid_map.get(&child_pid) {
                self.add_to_tree(child_idx, depth + 1, pid_map, visited);
            }
        }
    }

    pub fn panel_is_visible(&self, panel: PanelId) -> bool {
        self.preset.panels.iter().any(|row| row.contains(&panel))
    }

    pub fn cycle_preset(&mut self) {
        self.current_preset_idx = (self.current_preset_idx + 1) % self.presets.len();
        self.preset = self.presets[self.current_preset_idx].clone();
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn cycle_sort(&mut self) {
        self.sort_mode = self.sort_mode.next();
        // Default direction: CPU, MEM, PID are desc; NAME is asc
        self.sort_asc = matches!(self.sort_mode, SortMode::Name);
        self.refresh_process_list();
    }

    pub fn toggle_proc_mode(&mut self) {
        self.proc_mode = match self.proc_mode {
            ProcMode::List => ProcMode::Tree,
            ProcMode::Tree => ProcMode::List,
        };
        self.selected_idx = 0;
    }

    pub fn send_signal(&mut self, pid: Pid, signal: Signal) {
        if let Some(process) = self.system.process(pid) {
            process.kill_with(signal);
        }
    }

    pub fn selected_pid(&self) -> Option<Pid> {
        match self.proc_mode {
            ProcMode::List => self.processes.get(self.selected_idx).map(|p| p.pid),
            ProcMode::Tree => self.proc_tree.get(self.selected_idx).map(|(_, p)| p.pid),
        }
    }

    pub fn toggle_follow(&mut self) {
        if let Some(pid) = self.selected_pid() {
            if self.follow_pid == Some(pid) {
                self.follow_pid = None;
            } else {
                self.follow_pid = Some(pid);
            }
        }
    }

    pub fn toggle_pause(&mut self) {
        self.proc_paused = !self.proc_paused;
    }

    pub fn get_selected_process_info(&self) -> Option<&ProcessInfo> {
        match self.proc_mode {
            ProcMode::List => self.processes.get(self.selected_idx),
            ProcMode::Tree => self.proc_tree.get(self.selected_idx).map(|(_, p)| p),
        }
    }
}

// ─── Event Handling ────────────────────────────────────────────────────────

impl App {
    pub fn handle_events(&mut self) -> Result<()> {
        if !event::poll(Duration::from_millis(60))? {
            return Ok(());
        }
        let event = event::read()?;

        let current_mode = self.mode.clone();
        match &current_mode {
            AppMode::Searching => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Esc | KeyCode::Enter => self.mode = AppMode::Normal,
                            KeyCode::Char(c) => { self.filter_text.push(c); self.refresh_process_list(); }
                            KeyCode::Backspace => { self.filter_text.pop(); self.refresh_process_list(); }
                            _ => {}
                        }
                    }
                }
            }
            AppMode::ConfirmKill(pid) => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Enter => {
                                self.send_signal(*pid, Signal::Term);
                                self.mode = AppMode::Normal;
                                self.refresh_process_list();
                            }
                            KeyCode::Char('n') | KeyCode::Esc => self.mode = AppMode::Normal,
                            _ => {}
                        }
                    }
                }
            }
            AppMode::ConfirmSignal(pid, signal) => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Enter => {
                                self.send_signal(*pid, *signal);
                                self.mode = AppMode::Normal;
                                self.refresh_process_list();
                            }
                            KeyCode::Char('n') | KeyCode::Esc => self.mode = AppMode::Normal,
                            _ => {}
                        }
                    }
                }
            }
            AppMode::SignalMenu(pid) => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        let signal = match key.code {
                            KeyCode::Char('1') => Some(Signal::Term),
                            KeyCode::Char('2') => Some(Signal::Kill),
                            KeyCode::Char('3') => Some(Signal::Hangup),
                            KeyCode::Char('4') => Some(Signal::Interrupt),
                            KeyCode::Char('5') => Some(Signal::Quit),
                            KeyCode::Char('6') => Some(Signal::Stop),
                            KeyCode::Char('7') => Some(Signal::Continue),
                            KeyCode::Char('8') => Some(Signal::User1),
                            KeyCode::Char('9') => Some(Signal::User2),
                            KeyCode::Esc => { self.mode = AppMode::Normal; None }
                            _ => None,
                        };
                        if let Some(sig) = signal {
                            self.mode = AppMode::ConfirmSignal(*pid, sig);
                        }
                    }
                }
            }
            AppMode::ProcessDetail(_pid) => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') =>
                                self.mode = AppMode::Normal,
                            _ => {}
                        }
                    }
                }
            }
            AppMode::Menu => {
                if let Event::Key(key) = event {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('m') => self.mode = AppMode::Normal,
                            KeyCode::Tab => { self.cycle_preset(); }
                            KeyCode::Char('t') => {
                                let themes = crate::theme::Theme::all();
                                let idx = themes.iter().position(|t| t.name == self.theme.name).unwrap_or(0);
                                let next = (idx + 1) % themes.len();
                                self.set_theme(themes[next].clone());
                            }
                            KeyCode::Char('r') => { self.paused = !self.paused; }
                            _ => {}
                        }
                    }
                }
            }
            AppMode::Normal => {
                match event {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
                            KeyCode::Down | KeyCode::Char('j') => {
                                let len = match self.proc_mode {
                                    ProcMode::List => self.processes.len(),
                                    ProcMode::Tree => self.proc_tree.len(),
                                };
                                if len > 0 { self.selected_idx = (self.selected_idx + 1).min(len - 1); }
                            }
                            KeyCode::Up | KeyCode::Char('k') => {
                                self.selected_idx = self.selected_idx.saturating_sub(1);
                            }
                            KeyCode::PageDown => {
                                let len = match self.proc_mode {
                                    ProcMode::List => self.processes.len(),
                                    ProcMode::Tree => self.proc_tree.len(),
                                };
                                if len > 0 { self.selected_idx = (self.selected_idx + 15).min(len - 1); }
                            }
                            KeyCode::PageUp => {
                                self.selected_idx = self.selected_idx.saturating_sub(15);
                            }
                            KeyCode::Home => self.selected_idx = 0,
                            KeyCode::End => {
                                let len = match self.proc_mode {
                                    ProcMode::List => self.processes.len(),
                                    ProcMode::Tree => self.proc_tree.len(),
                                };
                                self.selected_idx = len.saturating_sub(1);
                            }
                            KeyCode::Char('/') => {
                                self.mode = AppMode::Searching;
                                self.filter_text.clear();
                            }
                            KeyCode::Char('s') => self.cycle_sort(),
                            KeyCode::Char('x') => {
                                if let Some(pid) = self.selected_pid() {
                                    self.mode = AppMode::ConfirmKill(pid);
                                }
                            }
                            KeyCode::Char('S') => {
                                if let Some(pid) = self.selected_pid() {
                                    self.mode = AppMode::SignalMenu(pid);
                                }
                            }
                            KeyCode::Char('t') => {
                                let themes = crate::theme::Theme::all();
                                let idx = themes.iter().position(|t| t.name == self.theme.name).unwrap_or(0);
                                let next = (idx + 1) % themes.len();
                                self.set_theme(themes[next].clone());
                            }
                            KeyCode::Char('1') | KeyCode::Char('2') | KeyCode::Char('3')
                            | KeyCode::Char('4') | KeyCode::Char('5') | KeyCode::Char('6')
                            | KeyCode::Char('7') => {
                                let themes = crate::theme::Theme::all();
                                if let Some(idx) = crate::widgets::char_to_index(
                                    key.code.to_string().chars().next().unwrap(),
                                    themes.len(),
                                ) {
                                    if idx < themes.len() {
                                        self.set_theme(themes[idx].clone());
                                    }
                                }
                            }
                            KeyCode::Esc => {
                                if !self.filter_text.is_empty() {
                                    self.filter_text.clear();
                                    self.refresh_process_list();
                                }
                            }
                            KeyCode::Char('r') => { self.sort_asc = !self.sort_asc; self.refresh_process_list(); }
                            KeyCode::Char('v') => {
                                if let Some(pid) = self.selected_pid() {
                                    self.mode = AppMode::ProcessDetail(pid);
                                }
                            }
                            KeyCode::Char('w') => self.toggle_proc_mode(),
                            KeyCode::Char('f') => self.toggle_follow(),
                            KeyCode::Char('p') => self.toggle_pause(),
                            KeyCode::Char('m') => self.mode = AppMode::Menu,
                            KeyCode::Tab => { self.cycle_preset(); }
                            KeyCode::Char(' ') => { self.paused = !self.paused; }
                            _ => {}
                        }
                    }
                    Event::Mouse(mouse) => {
                        if mouse.kind == MouseEventKind::Down(crossterm::event::MouseButton::Left) {
                            // Use layout info to map mouse Y to process row
                            let proc_y = self.layout_info.proc_table_y;
                            let proc_rows = self.layout_info.proc_table_rows;
                            if mouse.row >= proc_y {
                                let row = (mouse.row - proc_y).saturating_sub(1) as usize; // -1 for table header
                                if row < proc_rows { self.selected_idx = row; }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

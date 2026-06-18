<p align="center">
  <img src="https://raw.githubusercontent.com/Astolfo3/Bloom/main/.github/assets/bloom-banner.png" alt="bloom" width="600"/>
</p>

<h1 align="center">🌸 bloom</h1>

<p align="center">
  <em>a pastel-pink system monitor for the terminal</em><br/>
  <strong>btop++ reimagined</strong> · <strong>safe · fast · cute</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/rust-1.95-%23FF8FAB?style=flat&logo=rust&logoColor=white&labelColor=%231A1A2E" />
  <img src="https://img.shields.io/badge/license-Apache%202.0-%23FFB7C9?style=flat&labelColor=%231A1A2E" />
  <img src="https://img.shields.io/badge/platform-linux-%23C9A9FF?style=flat&logo=linux&logoColor=white&labelColor=%231A1A2E" />
  <img src="https://img.shields.io/badge/status-alpha-%23A9FFD1?style=flat&labelColor=%231A1A2E" />
</p>

---

<p align="center">
「 <em>because htop looks like a hacker movie from 1999</em> 」<br/>
<sub>🌸 performance and personality are not mutually exclusive 🌸</sub>
</p>

---

## ✨ features

| panel | what you get |
|-------|-------------|
| 🖥️ **cpu** | per‑core meters · global gauge · sparkline history · frequency |
| 🧠 **memory** | ram gauge · swap gauge · memory history graph |
| 💾 **disks** | usage bars for every mounted filesystem |
| 🌐 **network** | rx/tx rates · auto‑scaling gauges · total transfer |
| 📋 **processes** | sortable table · tree view · search · filter · kill · signals · follow · pause |
| 🎨 **themes** | 6 hand‑crafted pastel themes · hot‑switchable at runtime |
| 🖱️ **mouse** | click to select processes · works at any terminal size |
| 📐 **presets** | default / minimal / full layouts · tab to cycle |
| 🎮 **keybindings** | vim‑style navigation · game‑inspired menu |
| 🌀 **animations** | smooth gauge transitions · sparkly header |

---

## 🚀 quick start

```bash
# clone & build
git clone https://github.com/Astolfo3/Bloom.git
cd Bloom
cargo run --release

# pick a theme
cargo run --release -- --theme lavender
cargo run --release -- --theme cyber
cargo run --release -- --theme monochrome

# pick a layout preset
cargo run --release -- --preset minimal
cargo run --release -- --preset full

# see all options
cargo run --release -- --help
```

---

## 🎮 keybindings

| key | action |
|-----|--------|
| `q` | quit |
| `↑` `↓` `j` `k` | navigate process list |
| `s` | cycle sort (pid → cpu → mem → name) |
| `/` | search / filter processes |
| `x` | kill selected process (sigterm) |
| `S` | signal menu (send any signal) |
| `v` | process detail popup |
| `w` | toggle list / tree view |
| `f` | follow selected process |
| `p` | pause process list updates |
| `t` | cycle themes |
| `1`–`6` | jump to theme by number |
| `m` | menu overlay |
| `Tab` | cycle layout presets |
| `Space` | pause / resume all updates |
| `r` | reverse sort order |
| `Esc` | clear filter / close popup |

---

## 🎨 themes

```
🌸 pink       · default — soft, warm, astolfo energy
💜 lavender   · cool purple vibes
🌿 mint       · fresh green serenity
🌅 sunset     · warm peach & orange
🌌 cyber      · neon cyan / magenta on dark
⚪ monochrome · clean minimal grayscale
```

switch themes at runtime with `t` or `1`–`6`.

---

## 🔧 configuration

create `~/.config/bloom/config.toml`:

```toml
theme = "lavender"
```

cli flags override config:

```bash
bloom --theme cyber --preset full
```

---

## 🏗️ building from source

```bash
# dependencies: rust 1.70+, ncurses (for terminfo)
cargo build --release
./target/release/bloom
```

---

## 📁 project structure

```
src/
├── main.rs      # entry point, cli, config, main loop
├── app.rs       # state machine, event handling, data refresh
├── ui.rs        # rendering — panels, tables, graphs, overlays
├── theme.rs     # 6 themes with btop‑compatible colour system
└── widgets.rs   # meters, gauges, history buffers, helpers
```

~2 200 lines of rust. no unsafe. all :3.

---

## 🧪 roadmap

- [x] cpu, memory, disk, network panels
- [x] process list / tree / search / kill / signals
- [x] themes & presets
- [x] mouse support & responsive layout
- [ ] gpu monitoring
- [ ] battery & temperature sensors
- [ ] braille‑style graphs (like btop)
- [ ] config ui inside the menu
- [ ] wasm / web demo??

---

## 📜 license

apache 2.0 — see [LICENSE](LICENSE).

---

<p align="center">
  <sub>🌸 made with <code>:3</code> by astolfo — rider of pink, servant of cute systems</sub><br/>
  <sub>「 safe · fast · cute 」</sub>
</p>

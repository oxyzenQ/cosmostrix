<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Deep Cosmic Dragon Architecture

cosmostrix "The Cosmic Dragon" is built on a **defense-in-depth** philosophy.
Every critical path has multiple recovery layers, so if one fails, the next
catches it. This document maps the Cosmic Dragon's anatomy to the actual codebase
layers and explains how the "deep" structure provides dependable core reliability.

## The 7-Layer Cosmic Dragon

```
┌─────────────────────────────────────────────────────────────────┐
│  Layer 7: Cosmic Dragon Incubator (src/cosmic_dragon_incubator/)                        │
│  Experimental features, future v15+ subsystems                  │
│  -> Never touches stable engine internals                         │
├─────────────────────────────────────────────────────────────────┤
│  Layer 6: CLI + Helpers (src/cli/, output/)                      │
│  Argument parsing, color output, help text, version info        │
│  -> Strict whitelist security on all file ops                    │
├─────────────────────────────────────────────────────────────────┤
│  Layer 5: Config System (src/config/, safepath/, validation/) │
│  TOML config parsing, validation, live reload                   │
│  -> Strict validation: invalid = exit 2, no silent fallback      │
├─────────────────────────────────────────────────────────────────┤
│  Layer 4: Interactive Engine (src/interactive/)                 │
│  Event loop, HUD, input, watchdog, adaptive pacing              │
│  -> Only 'q' quits (consistent policy, no accidental exit)       │
├─────────────────────────────────────────────────────────────────┤
│  Layer 3: Ambient Scheduler (src/engine/crystal_dragon_engine/ambient*/)
│  Time-driven scene scheduling, low-rate adaptive modulation    │
│  -> Opt-in via config (default: off)                             │
├─────────────────────────────────────────────────────────────────┤
│  Layer 2: Cloud Renderer (src/engine/cosmic_dragon_engine/cloud/)                           │
│  Droplet lifecycle, phosphor, 14 rain styles (glyph cascade,     │
│  monolith pillars, vortex polar orbits, flux PIC/FLIP liquid,    │
│  lorenz strange attractor, dragon serpentine chain, physarum     │
│  stigmergy, black_hole Keplerian, aeolian weave, solar_flare     │
│  corona, dna_helix ladder, murmuration flock, quasar, neural),   │
│  scene runtime                                                   │
│  -> Zero-allocation hot path (dirty_map Vec<u8>, phosphor reuse) │
├─────────────────────────────────────────────────────────────────┤
│  Layer 1: Terminal I/O (cosmic_dragon_engine/terminal/, frame.rs, color_cache)   │
│  ANSI escape sequencing, diff-based rendering, sync output      │
│  -> 5-layer --reset-terminal recovery for SIGKILL survival       │
└─────────────────────────────────────────────────────────────────┘
```

## Defense-in-Depth: Terminal Recovery

The `--reset-terminal` feature is the exemplar of the Cosmic Dragon's defense-in-depth
philosophy. When `kill -9` (SIGKILL) hits cosmostrix, the process dies instantly
— no cleanup runs. The terminal is left in a broken state:

- Alternate screen still active (rain visible, shell hidden)
- Raw mode still on (no echo, can't type commands)
- Mouse reporting still on (clicks do weird things)
- Cursor hidden
- Synchronized output stuck (terminal buffers output)

### 5-Layer Recovery

`--reset-terminal` runs 5 independent recovery layers, each best-effort:

| Layer | What | Why |
|-------|------|-----|
| 1. ANSI restore | `\x1b[?2026l ?1000l ?1002l ?1003l ?1006l ?1015l ?2004l ?1004l ?1049l ?25h` | Disables all optional terminal modes cosmostrix may have enabled |
| 2. ANSI reset | `\x1b[H \x1b[2J \x1b[3J \x1b[H` | Clears visible screen + scrollback + cursor home |
| 3. crossterm | LeaveAlternateScreen, Clear, Show, EnableLineWrap | Redundant with ANSI but belt-and-suspenders |
| 4. stty sane | External `stty sane` command | Restores kernel termios (raw mode off, echo on) — ANSI can't fix this |
| 5. reset + tput | External `reset` + `tput reset` | Full terminal reset utility, clears everything |

### Why 5 Layers?

- **Layer 1-2** (ANSI): Fast, always available, but only works if the
  terminal is still processing escape sequences. If the terminal is
  stuck in a broken state, ANSI might be ignored.
- **Layer 3** (crossterm): Same as ANSI but via a library — redundant
  but ensures the sequences are well-formed.
- **Layer 4** (stty): Critical — raw mode is a kernel termios setting,
  not an ANSI mode. ANSI escapes CANNOT fix raw mode. `stty sane`
  restores the kernel's terminal line discipline.
- **Layer 5** (reset/tput): Last resort — these external utilities
  send the terminal's full init sequence from the terminfo database.
  May not exist on all systems (embedded, minimal containers), so
  failure is silently ignored.

### What's New in v15

The restore/reset sequences were expanded with 4 additional mode resets:

| Mode | Escape | Why |
|------|--------|-----|
| Synchronized output | `\x1b[?2026l` | If cosmostrix was killed mid-sync, the terminal buffers output forever |
| Scroll region | `\x1b[r` | If cosmostrix set a scroll region, it persists after SIGKILL |
| Character set | `\x1b(B` | Reset to US ASCII (in case cosmostrix changed it for box drawing) |
| Auto-wrap | `\x1b[?7h` | Enable auto-wrap (in case it was disabled) |

## Defense-in-Depth: Process Lifecycle

The Cosmic Dragon survives every kill signal through a 3-layer process guard:

```
                    ┌──────────────────────────────┐
                    │  User presses Ctrl+C (key)   │
                    │  -> ignored (only q quits)     │
                    └──────────────────────────────┘
                                  │
                    ┌─────────────▼────────────────┐
                    │  User presses 'q'             │
                    │  -> Terminal::drop() cleanup   │
                    │  -> Layer 1-3 ANSI restore     │
                    └──────────────────────────────┘
                                  │
                    ┌─────────────▼────────────────┐
                    │  pkill -TERM cosmostrix       │
                    │  -> Signal handler sets        │
                    │    GRACEFUL_SHUTDOWN          │
                    │  -> Main loop exits cleanly    │
                    │  -> Terminal::drop() cleanup   │
                    │  -> drop() restores terminal   │
                    └──────────────────────────────┘
                                  │
                    ┌─────────────▼────────────────┐
                    │  kill -9 cosmostrix (SIGKILL) │
                    │  -> Process dies instantly     │
                    │  -> No cleanup runs            │
                    │  -> Fork guard child detects   │
                    │    ppid != orig_ppid           │
                    │  -> Child restores termios     │
                    │  -> Child runs restore_terminal │
                    │  -> best_effort()              │
                    └──────────────────────────────┘
                                  │
                    ┌─────────────▼────────────────┐
                    │  Terminal still broken?       │
                    │  -> cosmostrix --reset-terminal│
                    │  -> 5-layer final recovery     │
                    └──────────────────────────────┘
```

### Layer 1: Clean Exit (q or SIGTERM)

- `q` key -> `cloud.raining = false` -> main loop exits -> `Terminal::drop()`
- SIGTERM -> signal handler -> `GRACEFUL_SHUTDOWN` atomic -> main loop exits -> `Terminal::drop()`
- `Terminal::drop()` runs the full restore sequence (Layer 1-3 ANSI + crossterm)
- No extra viewport clear: cleanup is the same as a normal `q` exit —
  `LeaveAlternateScreen` swaps the alternate buffer out invisibly, so
  rain residue never reaches the main screen (the old signal-exit
  `Clear(All)` step was removed to protect VTE scrollback)

### Layer 2: Fork Guard (SIGKILL, Linux-only)

- Before the main loop, cosmostrix forks a child process
- Child saves the original `termios` state via `tcgetattr`
- Child blocks SIGTERM, sets `PR_SET_PDEATHSIG(SIGTERM)`
- Child calls `sigwait(SIGTERM)` — sleeps until parent dies
- When parent dies (ANY reason, including SIGKILL), kernel sends
  SIGTERM to child via `PR_SET_PDEATHSIG`
- Child polls `getppid()` against the `orig_ppid` captured at fork
  (a move away from it = parent dead; never a magic value like 1,
  so subreaper containers and the fork-vs-prctl race are covered)
- If parent dead: child restores `termios` via `tcsetattr` + runs
  `restore_terminal_best_effort()`
- Child calls `_exit(0)` (not `exit()` — avoids atexit handlers)

This is Linux-only because it requires `fork()` + `PR_SET_PDEATHSIG`.
macOS and Windows don't have this guard — they rely on Layer 3.

### Layer 3: Manual Recovery (--reset-terminal)

- If both Layer 1 and Layer 2 fail (or on macOS/Windows), the user
  runs `cosmostrix --reset-terminal`
- This runs the full 5-layer recovery sequence described above
- It's the "last resort" — clears screen + scrollback, but
  guarantees a clean terminal state

## Defense-in-Depth: Config Security

All file-reading/writing CLI options enforce the same strict whitelist:

```
┌─────────────────────────────────────────────────────────┐
│  --config <path>          -> whitelist + .toml extension │
│  --dump-config <path>     -> whitelist + .toml extension │
│  --dump-config (no arg)   -> stdout only, redirect blocked│
└─────────────────────────────────────────────────────────┘
```

### Whitelist (strict, no exceptions)

- `~/.config/cosmostrix/` (Linux, FreeBSD, macOS, Android/Termux — user config, XDG)
- `/etc/cosmostrix/` (Linux/macOS, system-wide)
- `~/Library/Application Support/cosmostrix/` (macOS native user config)
- `/usr/local/etc/cosmostrix/` (FreeBSD system-wide — ports/packages path)
- `%APPDATA%\cosmostrix\` (Windows, user config)
- `%ProgramData%\cosmostrix\` (Windows, system-wide)
- `$PREFIX/etc/cosmostrix/` (Android/Termux system-wide)
- `/sdcard/cosmostrix/` (Android external storage)

### Rejected (everything else)

- Current directory (`.`)
- `/tmp/`
- Home root (`~`)
- `~/.local/`, `/usr/`, `/opt/`, `/var/`
- All relative paths
- All other absolute paths
- Shell redirection (`--dump-config > file`) — blocked via fstat detection

## Defense-in-Depth: Color Capability

The CLI color system degrades gracefully across 4 tiers:

```
TrueColor (24-bit)  ->  #A855F7 exact RGB (modern terminals)
Color256 (8-bit)    ->  index 135 closest palette match (older xterm)
Color16 (4-bit)     ->  ANSI Magenta (legacy terminals)
Mono                ->  plain text (NO_COLOR, dumb, piped)
```

Detection follows the de-facto standard (NO_COLOR, CLICOLOR, CLICOLOR_FORCE,
COLORTERM, TERM) used by `bat`, `fd`, `ripgrep`, and `cargo`.

## Defense-in-Depth: Screensaver Policy

Consistent with the "only q quits" policy:

| Key                                   | Normal mode          | Screensaver mode    |
|---------------------------------------|----------------------|---------------------|
| `q`                                   | Quit                 | Quit                |
| `c`/`C`, `s`/`S`, `p`, `x`        | Interactive control  | Interactive control |
| `[` / `]`                             | Density down / up    | Density down / up   |
| `Up` / `Down`                         | Speed up / down      | Speed up / down     |
| `r`                                   | Reset animation      | Reset animation     |
| `i`                       | HUD toggle           | HUD toggle          |
| `a`, `m`, `g`, `B`/`b`, `z`, Tab, F1-F12, Home/End, PageUp/Down, Esc, Ctrl+C, Ctrl+Z | Silently ignored | Silently ignored |
| Mouse click                           | Click wave effect (always on, no flag) | Click wave effect (does NOT exit) |

No key causes a visual glitch. No key causes an accidental exit.
Only `q` exits. Mouse click does NOT exit (v17: removed the
`--mouse` flag and the click-to-exit behavior for consistency with
the only-q-quits policy; mouse hover glow + click wave remain always on).

v30 keybind audit: `-`/`_`/`+`/`=` (legacy density aliases) and the
explicit `Tab`/`BackTab` no-op arm were removed. `Ctrl+Z` in-app suspend
was removed (terminal-driven SIGTSTP still works via `signal_handlers.rs`).
Stale doc references to `a`, `m`, `g`, `b`/`B` as "interactive" keys were
purged — these were never active v30 keybinds.

v50-beta.3 keybind audit: deep sweep across all docs, source comments,
and the help text confirmed zero stale references to the historical
zombie keybinds `g` (toggle glitch), `o` (toggle monolith), `+`/`-`
(adjust speed — real keybinds are `Up`/`Down`), `<`/`>` (adjust FPS —
no such keybind exists). The table above is the source of truth: any
key not listed there is silently ignored (catch-all `_ => {}` in
`handle_keybinding`). Future doc edits MUST cross-check against
`src/interactive/input.rs` before claiming a keybind exists.

## Module Organization

The Cosmic Dragon's codebase is organized by responsibility:

| Layer | Modules |
|-------|---------|
| Terminal I/O | cosmic_dragon_engine/terminal/, frame.rs, chroma_dragon_engine/color_cache.rs, sgr_format.rs, termdetect/ |
| Cloud Renderer | cosmic_dragon_engine/cloud/ + tests |
| Ambient Scheduler | crystal_dragon_engine/ambient/, crystal_dragon_engine/ambient_scheduler/ |
| Interactive Engine | interactive/ |
| Config System | config/ (config_apply, configfile, config_hints, live_config), safepath/, validation/, testconf/ |
| CLI + Helpers | cli/, output/, diagnostics/ |
| Diagnostics | bench/, doctor/, output/report.rs |
| Cosmic Dragon Incubator | cosmic_dragon_incubator/ |

**Total: ~100K+ LOC of Rust under `src/` — see `cargo test --all` for the current test count.**

## The Cosmic Dragon's Promise

1. **No silent failures** — every error prints a message and exits with
   a meaningful code (0 = success, 1 = runtime error, 2 = config/input error)
2. **No security bypass** — all file ops enforce the strict whitelist,
   no shell-redirection escape hatch
3. **No accidental exit** — only `q` quits, all other keys are silently
   ignored (no glitch, no surprise)
4. **No terminal left broken** — 5-layer recovery for SIGKILL, 3-layer
   process guard for clean exit, fork guard for Linux
5. **No color leak** — capability-aware escapes, plain text when piped,
   ANSI never leaks into scripts or log files
6. **No config ambiguity** — strict .toml extension, strict whitelist,
   strict validation (invalid = exit 2, no silent fallback)
7. **No stale docs** — CLI helpers, help text, and docs are kept in sync;
   the "semut" (ants) are regularly evicted from the house

<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->

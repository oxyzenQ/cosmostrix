// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The --help reference manual text, split out of `help_detail.rs`
//! (night-T-1, 2026-11-11): `help_detail.rs` sat exactly at the
//! 800-line hard cap (src/RULES_LOC.md), and the zelynic-shaped help
//! head (banner, description, usage, examples) needed room. The const
//! and its layout contract live here; the print path (`print_help()`)
//! and the NIGHT-boost-2 hygiene tests stay in `help_detail.rs`.

/// The full --help reference manual as a single constant.
///
/// Module-level (not a print_help local) so the NIGHT-boost-2 hygiene
/// tests in help_detail.rs can assert on its layout directly: `#`
/// annotations sit ABOVE their example line, never as right-side
/// comments.
pub(crate) const HELP_TEXT: &str = "━━━ cosmostrix — cinematic Matrix rain renderer ━━━

Professional-grade cinematic Matrix rain renderer for serious
terminal environments. Diff-based rendering, perceptual color,
ambient intelligence — one binary, no daemon.

Usage:
  cosmostrix [options]

Examples:
  cosmostrix -c rainbow -v
  # diagnostics report
  cosmostrix --doctor

Common options:
  -c, --color <name>
      Color theme or custom palette name. See --list-colors.
      cosmostrix --color rainbow
      # custom palette from config
      cosmostrix -c cyberpunk_2077

  --color-tune <key=value[,key=value]>
      Tune theme colors. Accepted keys: sat/saturation, bright/brightness,
      head, body, tail. Range 0.0-3.0 (1.0 = no change).
      cosmostrix --color-tune sat=1.5,bright=0.9
      # grayscale
      cosmostrix --color-tune sat=0.0
      # bright head, dim tail
      cosmostrix --color-tune head=1.5,tail=0.5
      Also configurable in config.toml via [color.tune] section.

  --colors-custom <name>
      Load a custom color palette from config (see --list-colors).
      Equivalent to -c <name> for custom palettes: accepts the built-in
      themes AND names defined under [colors-custom.<name>] in
      config.toml (bg + rain stops; see --dump-config for the block
      template).
      cosmostrix --colors-custom tron_legacy

  -C, --charset [--charset-custom] <name>
      Character set. See --list-charsets for available sets.
      Accepts built-in presets or custom names from [charset-custom.<name>].
      cosmostrix --charset binary
      # custom charset from config
      cosmostrix -C cyberpunk_2077

      Custom charsets can be defined in config.toml under
      [charset-custom.<name>] and loaded by name. Custom names take
      precedence over built-in presets with the same name. Example:

        [charset-custom.zen]
        set = \"|\"

      Then: cosmostrix --charset zen
      Or set in config: charset = \"zen\"

      Live reload: editing the [charset-custom] block takes effect on
      the next config save (no restart needed).

  -f, --fps <1-240>
      Target FPS (interactive mode frame limiter). The loop sleeps between
      frames to maintain this cap; press 'i' to see it as `tgt:` in the HUD
      (alongside the render-work `fps:` line, which can be much higher
      because it measures 1000/work_ms, not the capped cadence). Adaptive
      idle throttle may halve the effective rate after 30s of no input
      (shown as `tgt: 30 idle`). In --benchmark mode this sets the
      simulation rate only — avg_fps in the report is unconstrained render
      throughput; check `target_fps` to confirm what you set.
      cosmostrix --fps 30

  -S, --speed <1-100>
      Rain speed as a canonical integer. Runtime Up/Down controls use the
      same safe range.
      cosmostrix --speed 12

  -d, --density <0.01-5.0>
      Rain density multiplier.
      cosmostrix --density 1.25

  --monolith-size <small|normal|large>
      Monolith-only terminal-cell segment scale, not pixel size.
      cosmostrix --scene monolith --monolith-size large

  --async-mode <true|false>
      Async variable column speeds (default: true). When false, all
      columns move at the same speed (uniform pacing) for a rigid,
      mechanical look instead of organic rain. Replaces the old
      --uniform option (removed in v50-beta.3).
      cosmostrix --async-mode false

  --crystal-dragon <true|false>
      Crystal Dragon ambient color drift (default: false). When true,
      enables point-based temperature group system that drifts the
      color palette based on CPU usage or wall-clock time.
      cosmostrix --crystal-dragon true
      (Numeric values are rejected with a hint — seconds belong on
      --crystal-dragon-secs, not this boolean option.)

  --crystal-dragon-secs <SECS>
      Crystal Dragon drift cadence in seconds (default: 60). Range
      0.0-86400.0 — the same range contract as ambient-snapback-secs.
      Accepts the human duration forms (v80.0.0-alpha.2): 60, 60s, 1m,
      1h30m — one vocabulary with the config key and --duration.
      This is the harmony knob for running crystal-dragon together
      with ambient: keep ambient-snapback-secs BELOW this value so
      each drift gets its full visibility window before ambient
      reverts. With ambient active the rhythm is the interlock of the
      two knobs (each drift is visible ambient-snapback-secs, then the
      ambient phase re-asserts; the owner's tuned pair: --crystal-
      dragon-secs 15s + ambient-snapback-secs 10s). Snapback >= polling
      stretches the drift cycle (snapback >= polling edge case — by
      design, not a bug). Tunable live via the crystal-dragon-secs
      config key (live-reload applies edits immediately). The min-dwell
      anti-flicker floor is min(60s, cadence): at the 60s default (or
      slower) palette flips cap at one per minute; an explicit faster
      cadence lowers the floor to match — the value you set is the
      rhythm you get. 86400 = poll once per 24h.
      cosmostrix --crystal-dragon-secs 120
      cosmostrix --crystal-dragon-secs 2m        (same as 120)
      cosmostrix --crystal-dragon-secs 86400     (once per day)

  --power-dragon <true|false>
      Power Dragon adaptive protection (default: true). When false,
      disables aggressive throttle + idle FPS reduction — rain stays
      at user-configured density/speed regardless of CPU pressure.
      cosmostrix --power-dragon false

  --msg-mode <true|false>
      Message overlay master switch (default: true). When false,
      disables BOTH the default message AND any config message/
      message-border. CLI -m / -mb always wins over msg-mode=false.
      cosmostrix --msg-mode false

  --no-effects
      Disable ALL cosmetic effects (default: effects on) — even the
      most valuable ones, per the owner peak-performance directive.
      When set, the following subsystems become no-ops:
        - mouse-click shockwave (the wave-equation field on the cell grid)
        - anomaly zones (LuminanceSurge / GlyphCorruption / PulseWave)
        - ghost events (cinematic glyph streaks)
        - emergent storytelling moments (LuminanceSwell/DensityPulse)
        - msg-fill-style particle sidecars (engrave spark,
          hologram scanline, scorch smoke)
        - border-touch glow pulse (the halo over border-hit columns)
        - CRT vignette (top/bottom edge dim post-process)
        - cursor hover glow (elliptical brightening near the mouse)
      v80.0.0-alpha.1 audit closed the last two leaks: the CRT
      vignette and the hover glow used to keep running under this
      option. Rain-core visuals are NOT cosmetics and stay on:
      droplet trails, phosphor fade, palette wave transitions,
      climate drift. CLI-only (no config key). Useful for VTE
      terminals (Konsole, GNOME Terminal) where particle effects
      cause fullscreen lag, and for simple no-effects mode.
      Existing in-flight particles fade out naturally on the next
      update tick — no visual pop. On low terminals (raw console
      TTY, dumb, pure-CPU renderers) effects auto-disable at startup
      (NIGHT-hunter-18 / S-master-HUNT-24) — this option forces the
      same state everywhere else too.

      S-master-HUNT-24 AUTO-GATE: on CPU-rendered terminals (VTE
      family — GNOME Terminal/kgx, konsole; foot; xterm.js hosts;
      raw Linux console TTY) the effects layer is now disabled
      AUTOMATICALLY at startup — a pure-CPU renderer cannot sustain
      the effects' ANSI rate at fullscreen cell counts (the same
      contract this option expresses manually). GPU terminals
      (Alacritty, kitty, ghostty, WezTerm) and unknown terminals
      keep effects; unknowns are covered by a runtime gate that
      disables effects after sustained output congestion (visible
      in --verbose as [auto-fx] diagnostics). The AUTO-GATE note
      below the bench note explains when the option is redundant.

      Auto-enabled by --benchmark / --bench-all / --bench-frames:
      particles are input-driven (mouse clicks) and never spawn
      during a benchmark run, so the option is redundant in bench mode.
      The bench CONFIG report's no_effects field always shows true
      for any bench mode.
      cosmostrix --no-effects

      Tip: typing the old name --disable-effects gets a migration
      hint pointing to --no-effects (no silent failure; NIGHT-hunt-46 —
      the names are too distant for a typo tip, so the removed-options
      table carries the rename).

  --intro-color <name>
      Intro animation color override. Accepts any builtin theme name
      (see --list-colors) or custom palette name. When unset, the
      intro uses the brand energy-zen palette — -c/--color/
      --colors-custom never repaint the intro logo.
      cosmostrix --intro-color energy-zen

  -s, --screensaver
      Screensaver mode. Only 'q' exits — same quit policy as the default
      mode (no accidental exits from Esc, Ctrl+C, or stray keys). All
      runtime keys still work for interactive control: c/C (cycle colors
      fwd/back), s/S (cycle charsets), x/X (cycle scenes), p (pause),
      i (HUD), [ ] (density), r (reset), Up/Down (speed).
      Mouse click does NOT exit (v17: removed for consistency with the
      only-q-quits policy — this applies to BOTH modes). Mouse events are
      still captured to block text selection and trigger the always-on
      glow/click wave effects.
      Behaviorally the option is nearly a no-op: see
      docs/SCREENSAVER_MODE.md for the full audit of what actually
      differs (two sub-frame scheduling details only).
      cosmostrix --screensaver

  --intro [cosmic|logo|none]
      Cinematic intro played before the rain engine starts. Pick one
      of three modes (default: logo). The intro plays automatically
      when cosmostrix starts; pass --intro none to skip it entirely.
      The intro is identity (NIGHT-hunter-18 revision): it plays on
      EVERY terminal class — high-perf and low (console TTY, dumb,
      pure-CPU renderers) alike — the terminal class never gates it.
      Only the cosmetic-effects layer is perf-gated on low terminals
      (see --no-effects); an explicit --intro value always wins.
        logo    cosmostrix Logo intro (~4.5s). The ASCII logo fades in
                character by character, a spark falls from the top of
                the screen and ignites the logo on impact, then the
                logo dissolves into Matrix rain starting from the
                outer edges and moving inward. Rain engine takes
                over seamlessly.
        cosmic  Cosmic Burst intro (~5s). A singularity appears at
                center screen, pulses with rising frequency, then
                bursts into cosmic particles (gold, purple, cyan)
                that spiral outward. The particles slow and morph
                into Matrix rain.
        none    Skip the intro entirely.
      Press q (or Q) to skip the intro mid-animation. No other key
      skips — stray keypresses can't cut the cinematic short. Auto-
      skipped only on terminals smaller than 10x5 (MIN_INTRO_COLS x
      MIN_INTRO_LINES). The intro is NOT skipped in --screensaver
      mode — it plays there too (q still skips it). The intro choice
      can be set permanently in config.toml
      via the 'intro' key (e.g. intro = \"cosmic\"). CLI option wins
      over config.

      cosmostrix --intro logo
      cosmostrix --intro cosmic --scene matrix
      cosmostrix --intro none

  Mouse interaction (always on, no option needed)
      Cursor glow: cells near the mouse cursor get a subtle brightness
      boost (ambient halo). Click shockwave: the click injects an
      impulse into a real 2D wave-equation field on the cell grid —
      the solver (leapfrog FDTD, CFL-stable, absorbing edges) produces
      the expanding circular ripple that lights cells toward the
      palette's head color, and simultaneous clicks genuinely
      interfere. Mouse reporting is always active to block text
      selection (drag-select is captured; Shift+drag still selects in
      most terminals — this is a terminal-emulator feature that cannot
      be disabled).

  -m <text>
      Display overlay message (no border).
      cosmostrix -m \"hello\"
      Attached values are refused (-mhello errors) — a flag-shaped
      token must never silently become message text. Use the space
      form (-m \"hello\") or the equals form (-m=hello).

  -mb <text>
      Display overlay message with border.
      cosmostrix -mb \"hello\"
      Same rule as -m: attached values are refused (-mbhello errors).
      Use -mb \"hello\" or -mb=hello.

      Both -m and -mb can also be set in config.toml:
        message         = \"hello\"   (no border, matches -m)
        message-border  = \"hello\"   (with border, matches -mb)
      When neither CLI nor config provides a message, interactive mode
      defaults to a bordered overlay showing \"Experience with
      cosmostrix v<VERSION>\"
      (version is dynamic, read from Cargo.toml at compile time).
      Benchmark mode never shows a message overlay.
      msg-mode = false in config (or --msg-mode false on CLI) disables
      BOTH the default message AND any config message/message-border.
      CLI -m / -mb always wins over msg-mode=false.

  -mfs, --msg-fill-style <style>
      Message overlay reveal animation (default: engrave — v80.0.0-beta.2 owner champion). Eleven
      styles — nine driven purely by elapsed time (stateless, zero
      per-frame cost), plus engrave and scorch (each adds a bounded
      particle sidecar):
        typewriter  The classic reveal: one character every 80 ms, each
                    fading in from 30% to 100% brightness over 100 ms.
                    The border lags behind the text (ease-out curve).
                    This is the pre-v80.0.0-beta.1 default — bit-identical.
        fade        Text appears instantly; the whole block (text and
                    border) fades from 0% to 100% over 800 ms. Fastest
                    path to a readable message.
        words       Word-by-word cascade with land impact: one word
                    every 200 ms, each fading in over 150 ms, then
                    punching in with a 1.3x brightness flash that
                    decays over 80 ms — the word lands with impact,
                    distinct from plain fade (no punch). Progressive
                    but quicker than per-character typing.
        slide       Characters slide up: each glyph fades in one row
                    below its final position (60 ms stagger), then
                    lands and completes its fade. Cinematic credits
                    feel.
        instant     Text appears immediately at full brightness; only
                    the border animates (clockwise draw over 1 s).
        engrave     Laser engraving: each character is burned in at
                    full brightness the moment the head reaches it
                    (80 ms/char), glows 2x white-hot at the engraving
                    head and cools to 100% over 300 ms (a heat trail
                    follows the head), and every newly engraved char
                    throws a small spark burst that flies outward and
                    fades in 200 ms. Respects --no-effects.
        hologram    Holographic projection: each character snaps on
                    at full brightness (80 ms/char — no fade-in),
                    flickers with deterministic per-cell interference
                    for 150 ms (±30% brightness noise), then breathes
                    with a 2% sin ripple that decays over 2 s. A
                    single horizontal scanline sweeps the box top-to-
                    bottom over 600 ms (a thin ▔ line at the cell top,
                    not obscuring the glyph body). Fully stateless.
                    Respects --no-effects (the scanline pass early-outs
                    when effects are disabled, like every particle
                    subsystem).
        glitch      Cyberpunk distortion settle: characters do NOT
                    appear left-to-right — each char's reveal time is
                    a deterministic scramble of its index (cell N can
                    reveal up to 560 ms after its base 80 ms·N slot).
                    Each newly revealed char flickers between 2-3
                    wrong glyphs (deterministic per-cell hash into a
                    fixed ASCII table) for 90 ms before settling on
                    the true one — Matrix-decode feel. Brightness
                    modulates ±20% during the settle. Fully stateless;
                    the glyph substitution IS the reveal math, so
                    --no-effects does not gate it (no particle sidecar).
        scorch      Scorch/burn: each character is scorched in at
                    full brightness in an ember tint (warm orange
                    RGB, not pure red) the moment the head reaches it
                    (80 ms/char), cools over 400 ms — the factor dips
                    1.5 → 0.8 → 1.0 (the charred dim sub-effect,
                    then recovery) and the ember blend fades 1.0 → 0.0
                    (palette color at settle). Every newly scorch'd
                    char throws a slow upward gray smoke puff (░,
                    700 ms lifetime, 16-slot pool, ±20% speed
                    variance + horizontal sway). Extends CellReveal
                    with a tint field (the color-shifting API surface).
                    Respects --no-effects (the smoke sidecar self-gates
                    like every particle subsystem).
        cascade    Waterfall reveal: each column lights up left-to-
                    right (60 ms/column — faster than typewriter's
                    80 ms), and each char drops from 3 rows above
                    its final position, fading in from 40% to 100%
                    brightness over 240 ms. The drop-from-above is
                    visible even on a 1-line overlay (the glyph
                    appears to fall from outside the box) — distinct
                    from typewriter (no drop) and slide (drops from
                    BELOW). Fully stateless; reuses the signed
                    slide_rows field (negative = above). No particle
                    sidecar.
        radar      Sonar sweep reveal: a radar beam rotates clockwise
                    from the top-left corner anchor over 1500 ms,
                    and each content cell pings (dim 0.50 -> 1.4x
                    peak -> settle over 200 ms) when the beam crosses
                    its angle from the anchor. The first SPATIAL
                    style — cells reveal based on POSITION, not
                    index. On a 1-line overlay, cells reveal right-
                    to-left (the sweep crosses small angles last).
                    Fully stateless, zero API extension. No particle
                    sidecar.
      The style applies to the DEFAULT overlay and to -m / -mb /
      config message/message-border alike. Also settable in config.toml:
        msg-fill-style = \"fade\"
      CLI option wins over the config key. Case-insensitive in config
      (typewriter/Fade both accepted), case-sensitive on CLI.
      Typing a close misspelling of the long option (e.g. --msg-fill-styl)
      triggers clap's built-in did-you-mean hint; a short-option typo
      (e.g. -mfss) is rejected with the same suggestion instead of
      silently becoming a message text.
      cosmostrix --msg-fill-style words -mb \"wake up, neo\"
      cosmostrix -mfs engrave -mb \"wake up, neo\"
      cosmostrix -mfs hologram -mb \"wake up, neo\"
      cosmostrix -mfs glitch -mb \"wake up, neo\"
      cosmostrix -mfs scorch -mb \"wake up, neo\"
      cosmostrix -mfs cascade -mb \"wake up, neo\"
      cosmostrix -mfs radar -mb \"wake up, neo\"

  --glitch-level <none|subtle|default|intense>
      Glitch intensity preset.

  --scene <name>
      Apply a built-in scene atmosphere. Scenes set color, charset,
      fps, speed, density, glitch-level, and rain style to curated
      values. Explicit CLI options always override scene-managed values.
      Built-in scenes: cinematic (default), matrix, monolith, vortex,
      flux, lorenz, cosmic_dragon, physarum,
      sorgonemous_intrascals, aeolian, solar_flare, dna_helix,
      murmuration, quasar, neural, signal, classic,
      calm, storm, cosmos, neon, hacker, low-power, matrix_film,
      cosmic-dragon, dragon_hunt, carbonic, crystal-dragon, orange-cat,
      north-stars, curiosity.
      Use --list-scenes to see all entries with descriptions.

      cosmic-dragon is the temporal-prediction milestone scene — a
      deep-space binary rain commemorating the breakthrough
      where horizon=12 + skip-draw + persistent cells slashed dirty_ratio
      from 18.33% to 0.39% and boosted avg_fps from 7,843 to 29,773
      (+280%). It is the visible reward for the achievement, not part
      of the interactive x cycle.

      dragon_hunt is the biggest-bug-hunt milestone scene (cycle
      position 19, right after cosmic-dragon): the Lorenz butterfly
      gliding through the nebula palette on blocks glyphs — the
      visible reward for running the \"glitch rain shift\" to ground
      (NIGHT-hunter-2, HUNT-23..26). Glitch level none: the glitch
      is dead.

      carbonic is a tribute to that same experiment. The temporal-
      prediction code was ultimately reverted in v25 because it
      compromised the cinematic visual quality, but the lessons learned
      about prediction, drift tolerance, and the tension between
      performance and beauty remain invaluable. `carbonic` evokes the
      aesthetic of carbon fiber: dark, dense, futuristic, and resilient.
      Palette `carbon` (dark-grey-to-silver ramp) + charset `binary`
      + speed 18 + density 0.95 produce a dense, energetic metallic
      rain that showcases the engine's throughput.

      cosmostrix --scene matrix
      cosmostrix --scene signal --fps 60
      cosmostrix --scene storm
      cosmostrix --scene low-power
      cosmostrix --scene cosmic-dragon
      cosmostrix --scene dragon_hunt
      cosmostrix --scene carbonic

  --scene-custom <name>
      Apply a user-defined custom scene from config. Custom scenes use
      the [scene-custom.<name>] namespace. At startup, explicit CLI
      options override custom-scene values; at RUNTIME a config save
      (live-reload) overrides the locked CLI values — the block fields
      are config content.

      Custom scenes are first-class citizens: a block is a COMPLETE
      seven-dimension profile (rain, color OR colors-custom, charset OR
      charset-custom, fps, speed, density, glitch-level — ALL
      required; incomplete blocks are rejected by --testconf,
      startup, and live-reload). rain picks the motion style by label
      (glyph, monolith, vortex, flux, lorenz, dragon, physarum,
      black_hole, aeolian, solar_flare, dna_helix, murmuration, quasar,
      neural — a typo'd label is rejected by --testconf, startup, and
      the live-reload watcher like any other invalid value, never
      silently ignored).
      v80.0.0-beta.2: base-scene inheritance is REMOVED — the block's
      own rain field owns the motion style (NIGHT-research-5);
      bold/shading-mode/async-mode are top-level keys, not
      per-block fields. When active, the verbose output shows
      `scene: <name>` and live reload re-applies the block fields
      immediately.

      cosmostrix --scene-custom hacker-mode
      cosmostrix --scene-custom nightcore --fps 60

Config:
  --config <path>
      Load config from an explicit path instead of the default
      ~/.config/cosmostrix/config.toml (Linux, macOS, FreeBSD, Android
      Termux — or $XDG_CONFIG_HOME/cosmostrix/config.toml if set) or
      %APPDATA%/cosmostrix/config.toml (Windows).
      Security: strict whitelist — path must be inside one of:
        ~/.config/cosmostrix/                  (Linux, macOS, FreeBSD, Termux)
        /etc/cosmostrix/                       (Linux, macOS — system-wide)
        /usr/local/etc/cosmostrix/             (FreeBSD — system-wide)
        $PREFIX/etc/cosmostrix/                (Termux — system-wide)
        /sdcard/cosmostrix/                    (Termux — external storage)
        %APPDATA%/cosmostrix/ or %ProgramData%/cosmostrix/ (Windows)
      Everything else is rejected (current directory, /tmp/, ~/, etc.).
      Must have .toml extension.

  --dump-config [path]
      Print a complete, commented example config and exit.
      With a path argument, writes to that file instead of stdout.

      Without a path: prints to stdout. Shell redirection (>, >|) is
      BLOCKED — cosmostrix detects stdout-redirected-to-file and refuses
      to write, because the shell bypasses the whitelist. Use the
      explicit path form for file output. Piping to another command
      (cosmostrix --dump-config | less) is allowed.

      With a path: writes to that file. The path must:
        1. Be inside one of the whitelisted cosmostrix directories
           (strict whitelist, same set as --config: ~/.config/cosmostrix/,
           /etc/cosmostrix/, /usr/local/etc/cosmostrix/,
           $PREFIX/etc/cosmostrix/, /sdcard/cosmostrix/,
           %APPDATA%\\cosmostrix\\ or %ProgramData%\\cosmostrix\\)
        2. Have a .toml extension (strict, same as --config;
           case-insensitive: CONFIG.TOML is accepted)
      Everything else is rejected.

      If the target file already exists, --dump-config refuses to
      overwrite it (data-loss guard) and suggests a sibling name
      like config.new.toml — a suggestion that satisfies both rules
      above, so following it verbatim works. --force overwrites.

      Examples (correct):
        # view on TTY
        cosmostrix --dump-config
        # pipe to pager
        cosmostrix --dump-config | less
        # write to file
        cosmostrix --dump-config ~/.config/cosmostrix/config.toml
      Examples (rejected):
        # blocked (shell redirect)
        cosmostrix --dump-config > /tmp/a.txt
        # wrong extension
        cosmostrix --dump-config ~/.config/cosmostrix/test.conf
        # outside whitelist
        cosmostrix --dump-config /tmp/a.toml

      Config policy: invalid values print an error and exit (code 2).
      No silent fallback — strict validation.

  --config-path
      Print the resolved default config path and exit.

  --testconf
      Validate config file and report errors
      (typos, unknown keys, invalid values). Exit 0 = pass, 2 = fail.
      Run --config-path to see the resolved path for your platform.

  --force
      Force overwrite when writing files. Currently scoped to --dump-config
      ONLY: allows overwriting an existing config at the target path.
      Default --dump-config refuses to overwrite (data-loss guard).
      Other write operations (--save-baseline, etc.) are NOT affected
      by --force — --save-baseline's own policy is always-overwrite (no
      refuse guard, --force not involved).
      Examples:
        cosmostrix --dump-config ~/.config/cosmostrix/config.toml --force
      Destructive: replaces the existing file with the example template.

  Precedence (highest wins):
      STARTUP: built-in defaults < scene defaults (fills unset keys
      only) < config values < config scene-custom < CLI scene
      < CLI scene-custom < explicit CLI options.
      RUNTIME: built-in defaults < scene defaults < CLI lock (locked
      startup value) < config keys incl. scene-custom block fields
      < ambient scene (while a phase is active) < user shortkeys.

      Key rules: a value set in config.toml ALWAYS wins over a scene's
      hardcoded default (scenes only fill keys the user did NOT set);
      at runtime a present config key beats the locked CLI value (the
      CLI lock is only the fallback when the key is removed); while an
      ambient phase is active, the scheduled scene owns scene, color,
      charset, fps, speed, density, and glitch-level. A
      [scene-custom.<name>] block layer overrides CLI locks only when
      config-side intent selected it (the config scene key or the
      ambient scheduler); a CLI-selected custom scene keeps the
      CLI-shadowed fields locked at runtime.

Diagnostics:
  --doctor       Build info, renderer details, environment diagnostics, and
      terminal compatibility check. (v17: --info merged into --doctor)
  sig            Verify the embedded build signature: the six-depth
      report (runtime identity, embedded marker, blake3 anchor integrity,
      binary self-hash) plus the embedded engine oracle (a pinned 16-frame
      synthetic sequence rendered in-memory against the compile-time vector)
      plus the commit-signature binding (the commit the binary was built
      from is GPG-signed by the pinned maintainer key, verified at build
      time). A build on a signed HEAD ends `SIGNATURE: AUTHENTIC (6/6
      depths verified)`; a build on an unsigned HEAD refuses D5 by name
      (5/6) — both are the honest verdict for their build. A depth that
      cannot run here renders `unavailable` with its reason and never
      fails the verdict; a contradicting depth renders `refused` and the
      verdict names it.
      Exit codes (the zejtron estate law): 0 = AUTHENTIC (the only
      green exit), 1 = UNSIGNED and TAMPERED alike (a refused depth is
      a failed gate, with a labeled error line on stderr), 2 = usage.
      `sig` is a subcommand (`signature` is its alias) and takes one
      option: `--print-json` prints the same matrix as one jq-ready
      JSON line (the retired --sig flag spelling is no longer a valid
      flag). See docs/INNOVATIONS.md entry 31 for the mechanism and
      its honest limits.
      cosmostrix sig
      cosmostrix sig --print-json
  --bench-cosmetics
      Benchmark the bench-skipped cosmetics paths: message overlay +
      HUD write into the measured frame (use with --benchmark).
      Measures what bench mode deliberately skips; pair with
      --message/--msg-fill-style/--message-border to pick the overlay
      configuration.
      cosmostrix --benchmark --bench-cosmetics
  --docs         Print engine documentation and architecture overview.
      Plain-text dump of The Cosmic Dragon Diff-Based Rendering Engine: the
      five cooperating subsystems (diff-based cell renderer, 3-layer
      parallax, phosphor persistence, density noise + wind gusts),
      the performance profile, and the design constraints. Pipes cleanly into less, grep, or docs
      generators (no ANSI codes).
      cosmostrix --docs
  --benchmark    Renderer benchmark (5 seconds default; override with --bench-duration).
      Runs DRY by default (no ANSI written to any file descriptor) to
      measure pure engine throughput. Add --bench-io for wet I/O.
  --bench-duration <N>
      Benchmark duration (default 5s). Accepts compound forms: 5, 6s, 30m,
      1h30m (integer-second grammar — fractional forms like 0.5d are
      --duration / --crystal-dragon-secs only). Minimum 1s, maximum 24h —
      the hard OS-protection ceiling
      (v80.0.0-alpha.1: every time-scale input is capped at one day; use
      endurance runs up to 24h, then relaunch). Use with --benchmark for
      long-run drift / leak / thermal-throttle detection.
      The DRIFT section of the report compares first-half FPS vs second-half FPS.
  --screen-size <WxH>
      Fixed virtual screen size (e.g. 120x40). Min 1x1; 7680x4320 (8K UHD)
      cap in --benchmark mode. Interactive mode has no hard cap — a size
      larger than the terminal is accepted, warned about, and clipped to
      the terminal's top-left. Useful
      for benchmarking at exact dimensions or rendering independent of
      terminal resize.
  --json         Output benchmark as JSON (use with --benchmark).
      Machine-readable single-line JSON for CI/scripts. Mirrors the text
      report's section set (19 top-level JSON sections). Option fields
      emit null; NaN/Inf emit null. --bench-all --json emits the
      scaling-ladder schema instead.
  --bench-io     Benchmark with wet terminal I/O — writes ANSI to /dev/null
      so the kernel syscall path is exercised without terminal emulator
      overhead. Measures real write bandwidth + latency. Default is dry
      (no I/O).
      cosmostrix --benchmark --bench-io --bench-duration 30
  --bench-all    Run benchmark across a fixed ladder of screen sizes
      (6x6 -> 20x20 -> 40x20 -> 80x24 -> 120x40 -> 200x60). Prints a
      Scaling summary table at the end. Use with --bench-duration to set
      per-size duration (default 2s each).
      cosmostrix --bench-all --bench-duration 5s
  --bench-scene <NAME>
      Benchmark I/O scene (used with --bench-io). Selects which render
      path the wet benchmark exercises:
        lean             (default) emit_cell_lean path — per-dirty-cell
                         SGR emission. The fastest interactive path.
        production-draw  mirrors Terminal::draw full-redraw path:
                         MoveTo per row + ColorCache SGR + BOLT bold
                         escape. Use to measure the BOLT-backed production
                         render path the user actually sees.
      Strict: only the two values above are accepted. Typos (e.g.
      \"leanax\", \"production-drawmadadadaxa\") are rejected with an error
      at parse time — never silently fallback'd to the default lean path.
      cosmostrix --benchmark --bench-io --bench-scene production-draw
  --save-baseline <path>
      Save benchmark JSON to a file (whitelist-enforced absolute path,
      same as --config). Use to lock in a regression baseline for later
      diffing. ALWAYS overwrites an existing baseline file (no refuse
      guard, --force not involved).
      cosmostrix --benchmark --save-baseline \"$HOME/.config/cosmostrix/base.json\"
  --compare-baseline <path>
      Compare the current benchmark run against a saved baseline JSON.
      Seven metrics with per-metric thresholds; per-row statuses
      OK / + BETTER / - WORSE, verdicts \"! N REGRESSION(S) detected\",
      \"+ N improvement(s) detected. No regressions.\" or
      \"OK: no significant changes detected.\". A missing, corrupt or
      foreign baseline fails the comparison and exits 2 so CI gates
      stay honest.
      cosmostrix --benchmark --compare-baseline \"$HOME/.config/cosmostrix/base.json\"
  --reset-terminal
      Emergency terminal recovery — the last resort.
      Use after SIGKILL (kill -9) or crash leaves the terminal broken.
      5-layer defense-in-depth recovery:
        1. ANSI restore: disable mouse, focus, paste, alt screen, sync output
        2. ANSI reset: clear screen + scrollback + cursor home
        3. crossterm: LeaveAlternateScreen, Clear, Show cursor, EnableLineWrap
        4. stty sane: restore terminal line discipline (raw mode off)
        5. reset + tput reset: external terminal reset utilities
      Also resets scroll region, character set, and auto-wrap.
      Repeat-safe: an accidental double invocation is harmless (idempotent).
      cosmostrix --reset-terminal
  -v, --verbose   Print diagnostic info to stderr before launching. Shows
      config path, resolved values, terminal detection, system feeling
      state. Includes a dedicated Ambient section showing the schedule
      entries + the effective `ambient-snapback-secs` value (from config
      or default 30s) + the auto-snapback idle threshold. On exit, prints
      a final runtime state section with the local exit time and total run
      duration (v50.0.0-rc.1), followed by any live-reload field changes,
      the always-printed `snapback_secs` + `ambient_entries`
      effective values (v50.0.0-beta.7 LTS), and the ambient diagnostics
      summary. v80.0.0-beta.2 (S-master-LOGIC-1): the change-tracked
      field list is COMPLETE — every live-reload-able dimension
      (color_scheme, scene, charset, speed, density, fps, glitch_level,
      bold, shading, monolith, color_bg, color_tune, msg_*, dragons,
      async_mode, intro_color) discloses a `value (was startup_value)`
      line, so heavy mid-run editing shows every change from the
      startup baseline.
      NIGHT-boost-3: in interactive mode -v also implies the full
      session telemetry — the per-frame performance accounting and the
      exit PERFORMANCE REPORT that --perf-stats prints (timing, frames,
      motion/dirty-cell stats, backpressure, alloc ledger, terminal
      encoding stats), so one option is the complete debugging
      instrument: config at startup, behavior during the run, telemetry
      at exit. Benchmark mode is excluded (the bench report is the
      comprehensive one).

Discovery:
  --list-colors         Show color theme names.
                        There are 44 built-in themes.
  --list-charsets       Show available character sets.
  --list-scenes         Show built-in and custom scenes (from config).
  --show-scene <NAME>   Show full details for a built-in or custom scene.

Advanced (intentionally not in clap's auto-list, but documented here — honest disclosure):
  These options are intentionally excluded from clap's auto-generated argument
  list to keep the first impression clean, but they ARE documented in this
  manual. They are NOT deprecated, NOT experimental, and NOT internal-only
  — every one of them is a stable, supported knob. Most have an equivalent
  config key (see config.toml via --dump-config).

  Appearance:
  -b, --bold <0|1|2>
      Bold style (0=off, 1=random [default], 2=all).
      Config: bold = 1
  --color-bg <black|default-background>
      Background rendering mode. 'black' (default) forces solid #000000;
      'default-background' follows the terminal emulator background.
      Config: color-bg = \"black\"
  -M, --shading-mode <0|1>
      Shading mode (0=random, 1=cinematic [default]).
      Config: shading-mode = 1
  --color-mode <0|16|256|24>
      Force color depth (auto-detected by default). Allowed: 0 (mono),
      16, 8/256 (8-bit), 24/32 (truecolor). Default: 24-bit if supported
      (COLORTERM), else 8-bit (TERM=...256color), else 16-color.

  Timing & glitch:
  -g, --glitch-ms <LOW,HIGH>
      Glitch duration range in ms (min 1, max 5000). Default: 300,400.
      Config: (via --glitch-level preset)
  -l, --linger-ms <LOW,HIGH>
      Linger time range in ms (min 1, max 60000). Default: 1,3000.
      Config: (via --glitch-level preset)
  --duration <seconds>
      Interactive auto-exit after N seconds (min 0.1, max 86400; <=0 disables).
      Accepts the human duration forms (v80.0.0-alpha.2): 5, 5s, 30m, 1h30m —
      the same vocabulary as --crystal-dragon-secs and the -secs config keys.
      NOOP in --benchmark/--bench-frames/--bench-all mode (warned at startup).
  --perf-stats
      Print performance statistics summary on exit (interactive mode).
      In --benchmark mode the BenchReportData is always emitted; this
      option is for interactive runs that want a final perf summary.
      NIGHT-boost-3: implied by --verbose in interactive mode — pass it
      explicitly only for a non-verbose, telemetry-only run.

  Bench:
  --bench-frames <N>
      Run headless benchmark for exactly N frames and exit. Alternative
      to --bench-duration when you want frame-count-based measurement
      instead of time-based. Useful for cross-machine A/B at identical
      workloads. min 1, max 1000000000 (1e9 — the typo-guard ceiling
      mirroring the time knobs' 24h courteous-guest policy; for
      time-based runs use --bench-duration). Dispatch precedence:
      --bench-all > --benchmark > --bench-frames.
      If --bench-frames is set alongside a higher-precedence option, --bench-frames
      is ignored (warned). If --bench-frames is set with --bench-duration and
      neither --bench-all nor --benchmark is set, --bench-frames wins
      (--bench-duration ignored, warned).

Runtime controls:
  q             Quit              p          Pause / resume
  c / C         Cycle theme       s / S      Cycle charset
  x / X         Cycle scene       [ / ]      Density
  Up / Down     Speed
  r             Restart from zero (like a fresh launch)
  i             Toggle live HUD (fps / tgt / max / p99 / cpu / rss / ehs / prs /
                sped / dsty / scn / chr / clr / up / screensize / cid)
                See docs/HUD.md for what each line means, why `fps:` ≠ `--fps`,
                and diagnostic recipes for common symptoms.
  While paused, ONLY p (resume) and q (quit) respond — every other
  key (including i) is ignored, and HUD metrics freeze until resume.
  Uppercase C/S/X = reverse cycle (Shift or CapsLock produces the
  uppercase letter; kitty-protocol terminals reporting the base
  codepoint + SHIFT are normalized internally). Shift is the ONLY
  modifier accepted — Ctrl/Alt/Super/Hyper/Meta/Fn combos are always
  ignored, and every non-cycle key responds only to the bare press.

Help:
  -h, --help      Print this full reference manual.
  -V, --version    Print complete version and build information.
  --check-update   Check the latest upstream release.

Rendering philosophy:
  cosmostrix is CPU-only by design. The terminal is a text medium —
  ANSI escape sequences are the brush, glyphs are the pixels. No GPU
  context (OpenGL/Vulkan/Metal/DirectX/WebGPU) is ever created. GPU
  image-mode would change cosmostrix from \"terminal rain\" to \"image
  rain\" — a different program. See --doctor Renderer for the field-level
  declaration and docs/PHILOSOPHY.md for the full rationale.
";

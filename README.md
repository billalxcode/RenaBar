# RenaBar

Dynamic-island-style desktop bar for notifications and quick actions (music
controls and more), built in **Rust** as a cross-platform native app
(macOS, Windows, Linux).

## Architecture

A Cargo workspace of small, single-responsibility crates. Dependencies point
inward: `app -> {ui, media, notify} -> core`. Side effects sit behind traits so
the core state machine stays pure and testable.

```
crates/
  renabar-core      Domain model + pure state machine (State/Msg/Intent)
  renabar-media     MediaGateway port; macOS (osascript), Linux (playerctl),
                    Windows (SendKeys media keys) adapters
  renabar-notify    Notifier port; macOS (osascript), Linux (notify-send),
                    Windows (PowerShell balloon) adapters
  renabar-ui        Native borderless always-on-top window (tao), widget design
                    kit + live island painter (tiny-skia + cosmic-text),
                    wgpu presentation, hit testing
  renabar-app       Composition root, controller, tao event loop, CLI
```

The running island and the 12-card gallery share one widget kit:
`widgets/live.rs` paints the compact/expanded RenaBar through the same
`Canvas`/`icons`/`theme` primitives as `widgets/cards/`.

### SOLID mapping

- **Single responsibility** — each crate owns one concern; `layout` only
  builds frames/hit rects, `widgets/live` + `widgets/cards` only paint them,
  `paint` only drives the GPU.
- **Open/closed** — add a platform or a new quick action without touching the
  state machine; extend `Msg`/`Intent` and the frame layout.
- **Liskov substitution** — `MediaGateway` and `Notifier` trait objects are
  interchangeable (production shell or tests).
- **Interface segregation** — small ports (`CommandRunner`, `ShellRunner`,
  `MediaGateway`, `Notifier`, `Painter`, `WindowPort`) instead of one fat
  platform interface.
- **Dependency inversion** — the controller depends on port traits; concrete
  shell/process adapters are wired only in `wiring.rs`.

### Function size gate

Every function is kept to **at most 10 code lines** (blank and brace-only
lines ignored). Enforced by `scripts/check_fn_len.py`, which runs in
`scripts/check.sh` together with `cargo fmt --check`, clippy (`-D warnings`)
and the test suite.

## Requirements

- Rust stable (edition 2024; developed on 1.100)
- macOS: nothing extra; music control prompts for Automation permission
- Windows: nothing extra (uses built-in PowerShell)
- Linux build deps (GTK3 stack used by `tao`):

  ```sh
  # Debian/Ubuntu
  sudo apt install libgtk-3-dev libwayland-dev libxkbcommon-dev libdbus-1-dev pkg-config
  ```

  Runtime helpers for full features: `playerctl` (media) and `notify-send`
  (notifications).

## Build & run

The workspace sets `renabar-app` as the default member, so from the repo root:

```sh
cargo run
# or explicitly
cargo run -p renabar-app
# release
cargo build --release -p renabar-app && ./target/release/renabar
```

The app opens a compact top-centered floating pill (220×48). Click it to expand
into the 360×224 notification + media panel, rendered at 2× on the CPU and
presented through wgpu. The window re-centers itself when it resizes.

### Offline UI preview (no window/GPU)

Render the compact and expanded scenes to PNG:

```sh
cargo run -p renabar-app -- --preview ./out
# writes out/renabar-compact.png and out/renabar-expanded.png
```

### Reference-board widget gallery

The 12-card design board is recreated as a reusable, vector-drawn widget kit in
`renabar-ui::widgets` (black 2:1 cards, iOS accent palette, ring charts, bar
charts, pills, vector icons). Render every card plus the 3×4 contact sheet:

```sh
cargo run -p renabar-app -- --gallery gallery
# gallery/01-ride.png … 12-washer.png and gallery/renabar-gallery.png
```

The kit lives in `crates/renabar-ui/src/widgets/`:

- `theme.rs` — color/radius/size tokens from the reference board
- `canvas.rs` — scale-aware 2D canvas (rounded rects, rings/arcs, paths, text)
- `components.rs` — card surface + shadow, pills, ring stats, bar chart, avatars
- `icons.rs` — monochrome vector icon set (no emoji in the chrome)
- `cards/` — one small module per reference card, registered in `cards/mod.rs`

Each card is pure painting over the CPU `Pixmap`; the live island reuses the
identical primitives, so the running app and the gallery share one visual
language. The live frame is rasterized at 2× and uploaded as an `Rgba8Unorm`
texture to the wgpu fullscreen triangle.

## Quality gate

```sh
./scripts/check.sh
```

## Platform notes

- The panel is a borderless, transparent, always-on-top, skip-taskbar window
  (`tao`): accessory activation policy on macOS, skip-taskbar on
  Windows/Linux.
- macOS places the window just under the menu bar, centered on the active
  monitor. Overlapping the hardware notch exactly would require AppKit FFI
  (`setFrameOrigin:` on the underlying `NSWindow`).
- System notifications from *other* apps are not readable by any public
  cross-platform API; RenaBar currently shows notifications generated by its
  own actions. External feeds (local socket / SSE / D-Bus) are the intended
  next input adapter.
- macOS OS notifications require a bundled `.app` with a bundle identifier;
  the bare binary reports the failure in the panel status line instead of
  crashing.

# RenaBar Design Direction

## Identity & Purpose
RenaBar is a minimal, dark-surface floating bar for macOS that surfaces live notifications and media playback controls without cluttering the desktop.

## Dials
- **ENERGY 1 (Calm):** Quiet utility chrome that stays out of the way until needed.
- **RHYTHM 2 (Balanced):** Clear separation between the compact pill, active notification card, and media controls.
- **MOTION 1 (Focused):** Subtle state feedback without decorative loops.

## Palette
- **Base:** `BLACK` `(0, 0, 0)` for the floating surface so it blends naturally with the macOS menu bar and hardware notch.
- **Elevated Surface:** `PANEL` `(28, 28, 32)` and `PANEL_2` `(44, 44, 50)` for notification cards and secondary buttons.
- **Hairline Border:** `TRACK` `(58, 58, 66)` for subtle edge definition against dark or light wallpapers.
- **Text:** `INK` `(255, 255, 255)` for primary labels; `SUB` `(152, 152, 160)` for secondary metadata and status (~7.0:1 contrast on `BLACK`, WCAG AA compliant).
- **Accent:** `BLUE` `(10, 132, 255)` for the primary playback action; `GREEN` `(48, 209, 88)` strictly for active playback and live notification indicators.

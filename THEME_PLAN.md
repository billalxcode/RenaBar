# RenaBar Theme Plan

## Tujuan
Menjadikan tampilan RenaBar adaptif terhadap tema sistem macOS (`Dark` / `Light`) sekaligus menghadirkan aksen warna dinamis dari cover lagu (*Dynamic Artwork Accent*) tanpa mengorbankan keterbacaan (WCAG AA).

## Fase 1: Tema Adaptif macOS (`ThemePalette`)
- Memisahkan warna hardcoded menjadi `ThemePalette` (`bg`, `surface`, `surface_2`, `border`, `ink`, `sub`, `accent`, `ok`).
- **Dark Mode (`Appearance::Dark`):** Latar deep near-black `(6,6,8)` untuk menyatu dengan hardware notch dan menu bar gelap macOS, teks `INK (255,255,255)` dan `SUB (152,152,160)`.
- **Light Mode (`Appearance::Light`):** Permukaan terang `(245,245,247)`, border `(199,199,204)`, teks gelap `(28,28,30)` dan `(88,88,96)` (memenuhi kontras WCAG AA >= 4.5:1).
- Deteksi otomatis via `defaults read -g AppleInterfaceStyle` di background thread (`telemetry.rs`).

## Fase 2: Dynamic Artwork Accent
- Mengekstrak warna dominan yang vibran dari `Pixmap` album artwork (`artwork::dominant_accent`).
- Menjamin kecerahan aksen agar kontras terhadap `ThemePalette.bg` (minimal ~4.5:1).
- Menerapkan warna aksen dinamis pada:
  1. *Ambient glow* lembut di balik cover album.
  2. Nama artis / subjudul lagu.
  3. *Fill* progress bar musik.
  4. Tombol utama Play/Pause.

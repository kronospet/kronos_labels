# 2026-11-26 — Rebranding to KronosPet: Logo, ICO Window Icon, and Harmonized Color Palette

## 1. Context & Symptom
The application was forked from **Priqi** (`priqi_iced`) to be rebranded for **KronosPet**. The legacy image assets (`resources/branding.png` and `resources/icon.png`) had been replaced in `resources/` by `resources/logo.png` (`380 × 75 px`) and `resources/logo.ico` (`256 × 256 px`), leaving compile-time `include_bytes!` macros in `src/main.rs` and `src/core/icons.rs` pointing to non-existent files. In addition, the UI still displayed Priqi branding strings and the legacy neon-turquoise (`#07bc9f`) and blue-slate (`#64748b`) color scheme, which clashed with the deeper pine-teal (`#046659`), neutral slate-grey (`#7a8080`), and olive-moss (`#505a38`) tones of the KronosPet logo.

## 2. Investigation & Evidence
- **Asset & `iced 0.15.0-dev` API Audit:**
  - `src/main.rs:115` referenced `../resources/icon.png` and `src/core/icons.rs:22` (plus `scripts/gen-icons.ps1:33`) referenced `../../resources/branding.png`.
  - Per `docs/iced/iced/window/icon/index.md` and `docs/iced/iced_core/window/icon/fn.from_rgba.md`, because `iced` is configured with `image-without-codecs`, window icons must be decoded into raw RGBA bytes and passed to `iced::window::icon::from_rgba`.
  - `Cargo.lock` already resolved `image 0.25.10` with ICO support via `labelize`, so adding `"ico"` to `image` features in `Cargo.toml` (`features = ["png", "ico"]`) required zero new dependencies or lockfile changes.
- **Colorimetric Audit of `resources/logo.png`:**
  - `"Kronos"` wordmark & bottom diamond: **Deep Pine-Teal `#046659`** (`HSL 172°, 92%, 21%`, `7.15:1` contrast vs. `#ffffff`).
  - `"Pet"` wordmark & top diamond: **Neutral Slate-Grey `#7a8080`** (`HSL 180°, 2.4%, 49%`).
  - Central diamond overlap: **Olive-Moss `#505a38`** (`HSL 78°, 23%, 29%`).
  - Legacy primary `#07bc9f` (`HSL 170°, 93%, 38%`) had only `2.42:1` contrast against white button text and visually overpowered the logo.

## 3. Root Cause
1. Compile-time asset paths (`icon.png` and `branding.png`) and the `image` crate feature list (`["png"]` without `"ico"`) had not yet been updated to match the new `resources/logo.png` and `resources/logo.ico` files, and the navbar logo widget dimensions (`128 × 32`, `4:1`) did not match the wider `380 × 75` (`5.067:1`) aspect ratio of `resources/logo.png`.
2. Inline `iced::color!` literals across 29 UI files were still tuned to Priqi's bright turquoise (`#07bc9f`) and Tailwind blue-slate (`215°` hue) rather than KronosPet's pine-teal (`#007b67` / `#046659`), cool neutral grey (`175°–180°` hue), and olive-moss (`#505a38`).

## 4. Resolution & Takeaways
- **Window Icon & Navbar Logo:**
  - Enabled `features = ["png", "ico"]` on `image` in `Cargo.toml`.
  - Updated `src/main.rs` to decode `../resources/logo.ico` (with fallback to `../resources/logo.png`) into `iced::window::icon::from_rgba` and updated the window title to `"KronosPet — Impressão de Etiquetas"`.
  - Updated `src/core/icons.rs` and `scripts/gen-icons.ps1` to embed `../../resources/logo.png` via `Handle::from_rgba`, and resized the navbar branding widget in `src/core/navbar/widgets/branding.rs` to `152.0 × 30.0` (`5.067:1`).
  - Updated the Windows print spooler document name in `src/core/printer.rs` to `"KronosPet ZPL Print Job"` and updated `README.md`.
- **Harmonized KronosPet Color Palette (29 UI modules):**
  - **Primary Interactive Teal:** `#07bc9f` $\rightarrow$ **`#007b67`** (`5.35:1` WCAG AA contrast with white text), with **`#20b89d`** used on the dark code editor background (`highlighters.rs:121`).
  - **Hover & Pressed States:** `#06967f` $\rightarrow$ **`#046659`** (exact `"Kronos"` logo pigment) and `#057a67` $\rightarrow$ **`#035247`**.
  - **Soft Teal Tints & Emerald Pills:** Shifted to muted Kronos sage-pine tints (`#f0f7f5`, `#eef7f5`, `#e6f2ef`, `#e2f0ec`, `#d5eae4`, `#c4e2da`, `#aad4cb`, `#82bfb3`, `#d9efe9`, `#c2e5dc`, `#a5d8cb`, `#8ac9b9`).
  - **Neutral Surfaces, Borders & Typography:** Shifted `215°` blue-slates to `175°–180°` Kronos teal-slate neutrals (`#64748b` $\rightarrow$ **`#5f6b6b`**, `#94a3b8` $\rightarrow$ **`#8fa09f`**, `#e2e8f0` $\rightarrow$ **`#dfe6e5`**, `#f8fafc` $\rightarrow$ **`#f6f9f8`**, `#1e293b` $\rightarrow$ **`#1b2625`**) so every `[Teal Icon] + [Grey Section Title]` mirrors the `"Kronos"` + `"Pet"` logo lockup.
  - **Dark Code Editor:** Shifted editor selection highlight `#494d3e` $\rightarrow$ **`#485236`** to echo the logo's `#505a38` olive-moss diamond intersection.
- **Verification:** Confirmed zero remaining references to removed assets or old palette hex literals with `rg`, and verified zero errors/warnings via `cargo check` and `cargo clippy`.

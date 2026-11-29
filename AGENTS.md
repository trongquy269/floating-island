# Float Island — Agent Instructions

Mandatory rules for all coding and architecture sessions in this repository.

## 1. Before Making Any Changes
1. **Read persistent documentation first:**
   - `AGENTS.md` (this file)
   - `docs/ARCHITECTURE.md`
   - `docs/ROADMAP.md`
   - `docs/DECISIONS.md`
2. **Inspect the actual repository** (`Cargo.toml`, `Cargo.lock`, `config/default.toml`, and relevant `src/` files). Never assume prior reports or memory match the current code.

## 2. Architecture & Scope Discipline
- **Preserve established architectural boundaries:**
  - `core/`, `ui/`, `renderer/`, `animations/`, `blur/`, and `modules/` must remain independent of Wayland, Niri, Hyprland, GNOME, or X11.
  - Niri and Hyprland share **one** Wayland + Layer Shell backend (`src/platform/wayland/` and `src/platform/layer_shell/`). Compositor-specific code in `src/platform/compositor/{niri,hyprland}.rs` is strictly limited to genuinely compositor-specific IPC or protocol extensions.
  - Platform capabilities are detected at runtime (`src/platform/capabilities.rs`), never assumed from compositor identity.
- **Keep changes strictly scoped** to the requested task and current roadmap phase.
- **Do not implement deferred features** (GNOME, X11, WGPU, blur, music, brightness, volume, notifications) ahead of their scheduled phase.
- **Do not advance phases** until the current phase's acceptance criteria in `docs/ROADMAP.md` pass.

## 3. API & Dependency Rules
- **Do not invent APIs or dependencies.** Verify all crate versions, feature flags, and method signatures against `Cargo.toml`, `Cargo.lock`, or official crate documentation/source before writing code.
- **Keep dependencies minimal.** Do not add crates until their implementing phase begins, and avoid unused-dependency warnings.
- **Rust toolchain:** Edition 2024 (`rustc 1.100.1+`). Keep `cargo fmt --check`, `cargo check`, and `cargo test` clean.

## 4. Documentation Maintenance Rules
For every implementation task:
1. Read the persistent documentation first.
2. Make the requested code changes.
3. Run relevant checks (`cargo fmt --check`, `cargo check`, `cargo test`, and runtime checks when applicable).
4. Update `docs/ROADMAP.md` (phase status/checklists) and `docs/DECISIONS.md` (new or revised decisions) when project status or architecture changes.
5. **Do not create redundant report files** for every task. Report only a concise summary to the user.

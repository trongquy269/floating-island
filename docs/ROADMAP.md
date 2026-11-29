# Float Island — Roadmap

## Current Phase
**Phase 2A — Wayland Architecture Audit** (Complete; awaiting Phase 2B kickoff).

---

## Phase Overview

### Phase 1 — Project Scaffolding ✅ Complete
- Rust 2024 crate `float-island` (`Cargo.toml`, `src/lib.rs`, `src/main.rs`).
- Full module directory structure (`platform/`, `core/`, `renderer/`, `ui/`, `animations/`, `blur/`, `modules/`).
- Default configuration schema in `config/default.toml` (loader not yet implemented).
- Passes `cargo fmt --check`, `cargo check`, and `cargo test`.

### Phase 2A — Wayland Architecture Audit ✅ Complete (with Consolidated Corrections)
- Verified crate compatibility (`smithay-client-toolkit 0.21.1`, `wayland-client 0.31.14`, `calloop 0.14.0`, `calloop-wayland-source 0.4.0`, `wayland-protocols-wlr 0.3.1`, `thiserror 2`).
- Consolidated and corrected API details in `docs/ARCHITECTURE.md` and `docs/DECISIONS.md`:
  - SCTK `LayerSurface` configure acknowledgement lifecycle (`ack_configure` verification).
  - `wl_region` axis-aligned rectangle limitation for rounded corners.
  - Version-aware damage (`damage_buffer` for `wl_compositor >= 4`, `damage` fallback for `< 4`).
  - Output selection timing (`OutputState::info` populated after `wl_output::done`).
  - `calloop::signals::Signals` + `LoopSignal` shutdown pattern.
  - Event-driven `wl_surface::frame` pacing (no idle frame callbacks).

**Remaining Open Items Before/At Start of Phase 2B:**
1. Confirm `smithay-client-toolkit` `xkbcommon` feature choice (`default-features = false, features = ["calloop"]` vs. default features requiring `libxkbcommon-dev`).
2. Verify on both Niri and Hyprland whether `Anchor::TOP | Anchor::LEFT | Anchor::RIGHT` with `set_size(220, 36)` configures `width == 220` or stretches to monitor width.
3. Align `config/default.toml` (`layer = "overlay"`) vs. initial test surface (`Layer::Top`) when configuration loading is introduced.

### Phase 2B — Wayland & Layer Shell Surface Implementation ⏳ Next
**Scope:**
- Add Wayland/SCTK/calloop dependencies to `Cargo.toml`.
- Implement `platform::capabilities`, `platform::compositor::detection`, `platform::backend`.
- Implement `platform::wayland::{connection, surface, output, input}` and `platform::layer_shell::surface`.
- Implement minimal `core::{events, state}` to drive redraws and shutdown.
- Implement temporary `ShmRenderer` behind a Layer-Shell-agnostic `SurfaceRenderer` trait (`wl_shm` + `SlotPool`, transparent surface with centered `220x36` rounded pill, `r = 18`).
- Wire single-threaded `calloop` loop in `src/main.rs`.

**Acceptance Criteria:**
- `cargo fmt --check`, `cargo check`, and `cargo test` pass with zero warnings.
- Running under Niri and Hyprland logs `CompositorKind` and runtime `Capabilities`; missing `WAYLAND_DISPLAY` exits with a typed error (no panic).
- `niri msg layers` and `hyprctl layers` report namespace `"float-island"`, layer `top`, size `220x36`, top margin `8`, exclusive zone `-1`.
- Centered `220x36` rounded pill renders with clean transparent corners (no black box).
- No keyboard focus stealing; tiled/maximized windows are not shifted.

### Phase 2C — Runtime, Input & Performance Validation ⏳ Planned
**Scope:**
- Validate pointer enter/leave/motion/click events and `wl_surface::set_input_region` click-through outside the pill.
- Validate output hotplug (`new_output` / `output_destroyed`) and integer `scale_factor_changed` buffer resizing.
- Validate idle CPU usage (`~0%`, no continuous frame callbacks) and clean `SIGINT`/`SIGTERM` shutdown.

**Acceptance Criteria:**
- Clicks outside the pill pass through to underlying windows; clicks/hover inside log `PlatformEvent`s.
- Output scale changes resize the `wl_shm` buffer cleanly without artifacts.
- Idle process uses `~0%` CPU (`epoll_wait`); `Ctrl+C` exits cleanly with status `0`.

### Future Phases (Not Yet Implemented)
- **Phase 3 — WGPU Renderer & Fractional Scaling:** Replace `ShmRenderer` with `wgpu` + `glyphon` + `wp_fractional_scale_v1` / `wp_viewporter`.
- **Phase 4 — UI, Animations & Config Loader:** Scene graph, painter, spring animations, `serde`/`toml` config loader + hot reload.
- **Phase 5 — Blur & Feature Modules:** Compositor/GPU/Acrylic blur; brightness, music (MPRIS2), notifications, volume.
- **Future Backends:** GNOME Shell Extension + IPC (`src/platform/gnome/`), X11 (`src/platform/x11/`).

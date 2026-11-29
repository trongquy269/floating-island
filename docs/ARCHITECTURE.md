# Float Island — Architecture

## Overview

`float-island` is a Rust (Edition 2024) Dynamic Island application for Linux desktop environments.

### Platform Support Strategy
- **Primary MVP:** **Niri** and **Hyprland** (Wayland), sharing **one** generic Wayland + `wlr-layer-shell` backend.
- **Future (Deferred):**
  - **GNOME Wayland:** Dedicated GNOME Shell Extension + IPC adapter (`src/platform/gnome/`).
  - **X11:** Dedicated X11 backend (`src/platform/x11/`).

---

## Module Boundaries

```
src/
├── main.rs            # Binary entry point: logging, backend + renderer wiring, event loop
├── lib.rs             # Crate root exposing top-level modules
├── core/              # Platform-independent state, events, IPC traits, services, types
├── ui/                # Island root, scene graph, 2D painter, components, layouts
├── renderer/          # SurfaceRenderer trait; temporary wl_shm (Phase 2B), future WGPU (Phase 3)
├── animations/        # Time-based easing, spring physics, state transitions
├── blur/              # Blur abstraction (compositor-delegated, custom GPU, acrylic)
├── modules/           # Independent features (brightness, music, notifications, volume)
└── platform/
    ├── backend.rs     # PlatformBackend trait, PlatformError, backend selection
    ├── capabilities.rs# Runtime protocol capability detection (from wl_registry)
    ├── wayland/       # Shared Wayland connection, wl_surface, wl_output, wl_seat/pointer
    ├── layer_shell/   # Shared zwlr_layer_shell_v1 surface lifecycle
    ├── compositor/    # Compositor detection + Niri/Hyprland-only IPC/quirks
    ├── gnome/         # Reserved (deferred)
    └── x11/           # Reserved (deferred)
```

### Dependency Rules
- `core`, `ui`, `renderer`, `animations`, `blur`, and `modules` **must not** import `platform::wayland`, `platform::layer_shell`, or `platform::compositor::{niri,hyprland}`.
- `renderer` exposes a surface-rendering interface decoupled from `LayerSurface` so `wl_shm` (Phase 2B) can be replaced by `wgpu` (Phase 3) without modifying `platform::layer_shell`.

---

## Wayland & Layer Shell Backend Design

### Primary Crates (for Phase 2B)
- **`smithay-client-toolkit` (`0.21.1`)** — Primary Wayland abstraction (`CompositorState`, `LayerShell`, `OutputState`, `SeatState`, `Shm`, `SlotPool`). MSRV `1.86` (compatible with Edition 2024 / `rustc 1.100.1`).
- **`wayland-client` (`0.31.14`)** — Core `Connection`, `EventQueue`, `QueueHandle`, `wl_surface`, `wl_region`.
- **`wayland-protocols-wlr` (`0.3.1`, `client`)** — `zwlr_layer_shell_v1` / `zwlr_layer_surface_v1` bindings.
- **`calloop` (`0.14.0`, `signals`)** — Single-threaded epoll event loop and POSIX signal handling (`SIGINT`, `SIGTERM`).
- **`calloop-wayland-source` (`0.4.0`)** — Inserts the Wayland `EventQueue` into `calloop::EventLoop` via `WaylandSource`.
- **`thiserror` (`2`)** — Typed error enums across platform and renderer boundaries.

### Event Loop & Rendering Lifecycle
1. **Single main-thread `calloop::EventLoop`** — Blocks in `epoll_wait` (`dispatch(None, &mut state)`). Zero busy polling and zero extra threads.
2. **Event-driven redraws only** — Redraws are triggered exclusively on `configure`, scale changes, pointer state changes, or active animations. When idle, no `wl_surface::frame` callbacks are queued (`0%` idle CPU).
3. **Frame pacing** — Request `wl_surface::frame` only when committing a new frame and `frame_pending == false`. `CompositorHandler::frame` clears `frame_pending = false` and only triggers another draw if `dirty == true`.
4. **Clean shutdown** — `calloop::signals::Signals::new(&[Signal::SIGINT, Signal::SIGTERM])` (via `LoopSignal::stop()` or `running = false`) and `LayerSurfaceHandler::closed` exit the loop cleanly.

### Layer Shell Lifecycle & Initial Test Surface
- **Initial surface parameters:** `220x36` logical px, top margin `8` logical px, `Anchor::TOP | Anchor::LEFT | Anchor::RIGHT`, `Layer::Top`, `exclusive_zone(-1)`, `KeyboardInteractivity::None`, namespace `"float-island"`.
- **Configure handshake:**
  1. Create `wl_surface` and `LayerSurface`, set all properties.
  2. Perform an **initial empty `commit()`** (no buffer attached).
  3. Wait for `LayerSurfaceHandler::configure`. Note: in SCTK `0.21.x`, verify whether `LayerShell`'s `Dispatch` automatically sends `ack_configure(serial)` before invoking `LayerSurfaceHandler::configure` to avoid redundant or missing acks.
  4. Resolve configured dimensions, attach the first buffer, and commit.
- **Version-aware damage:** Call `wl_surface::damage_buffer` only when `wl_surface.version() >= 4` (`wl_compositor` v4+); otherwise fall back to `wl_surface::damage` in surface-local coordinates.

### Output, Scale & Input Strategy
- **Output enumeration & selection:** `OutputHandler` tracks `new_output`, `update_output`, and `output_destroyed`. Passing `None` to `create_layer_surface` lets the compositor choose the active output; named monitor selection (e.g. `"DP-1"`) must wait until `OutputState::info(&output)` is populated after `wl_output::done`.
- **Scale handling:** Phase 2B uses integer `wl_surface::set_buffer_scale(scale)` via `CompositorHandler::scale_factor_changed`. `wp_fractional_scale_v1` + `wp_viewporter` are detected in `Capabilities` and deferred to Phase 3 (WGPU).
- **Input & focus:** `KeyboardInteractivity::None` prevents stealing keyboard focus (`wl_keyboard` is not bound). Pointer events are handled via `SeatHandler` + `PointerHandler`.
- **Input region limitation:** `wl_region` only supports axis-aligned rectangles (`add`/`subtract`), not rounded curves. `set_input_region` restricts pointer input to the rectangular pill bounds `(0, 0, width, height)` when surface bounds exceed the pill, passing clicks outside that rectangle through to underlying windows.

### Temporary `wl_shm` Renderer (Phase 2B) -> WGPU (Phase 3)
- **Phase 2B (`wl_shm`):** Uses SCTK `Shm` + `SlotPool` with `wl_shm::Format::Argb8888` (premultiplied alpha, `[B, G, R, A]` on little-endian) to render a transparent surface with a centered anti-aliased rounded pill (`r = 18 * scale`).
- **Phase 3 (`wgpu`):** Replaces `ShmRenderer` behind the `SurfaceRenderer` trait using `raw-window-handle` (`WaylandDisplayHandle` + `WaylandWindowHandle`) and `CompositeAlphaMode::PreMultiplied`. `wgpu::Surface` must be dropped before `LayerSurface`, `wl_surface`, and `Connection`.

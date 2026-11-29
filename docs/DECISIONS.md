# Float Island — Architectural Decisions

## ADR-001: Shared Wayland + Layer Shell Backend for Niri and Hyprland
- **Status:** Accepted
- **Decision:** Niri and Hyprland share a single Wayland (`src/platform/wayland/`) and `wlr-layer-shell` (`src/platform/layer_shell/`) backend. Compositor-specific modules (`src/platform/compositor/{niri,hyprland}.rs`) are restricted to genuinely compositor-specific IPC or protocol extensions.
- **Reason:** Both compositors implement `zwlr_layer_shell_v1` and standard Wayland core/input/output protocols. Duplicating rendering or surface lifecycle per compositor increases maintenance and bug surface.
- **Alternatives Considered:** Separate Niri and Hyprland backends; rejected due to duplicated protocol boilerplate.
- **Consequences:** All surface, output, input, and rendering logic stays compositor-agnostic; compositor quirks are isolated to small adapters.

## ADR-002: `smithay-client-toolkit` 0.21.1 as Primary Wayland Abstraction
- **Status:** Accepted
- **Decision:** Use `smithay-client-toolkit` (`0.21.1`, MSRV `1.86`) over raw `wayland-client` (`0.31.14`) and `wayland-protocols-wlr` (`0.3.1`).
- **Reason:** SCTK provides tested abstractions for `LayerShell`, `OutputState`, `SeatState`, `CompositorState`, and `Shm`/`SlotPool`, matching our `rustc 1.100.1` / Edition 2024 toolchain with unified dependency versions.
- **Alternatives Considered:** Raw `wayland-client` + manual protocol dispatch; rejected due to high boilerplate and error-prone registry/seat/shm handling.
- **Consequences:** SCTK's `xkbcommon` default feature pulls `libxkbcommon-dev` unless disabled via `default-features = false, features = ["calloop"]` while `KeyboardInteractivity::None` is used (provisional detail to confirm in Phase 2B).

## ADR-003: Single-Threaded `calloop` Event Loop
- **Status:** Accepted
- **Decision:** Use `calloop` (`0.14.0`) + `calloop-wayland-source` (`0.4.0`) on the main thread with `calloop::signals::Signals` for `SIGINT`/`SIGTERM` shutdown.
- **Reason:** `epoll_wait` blocks with zero busy polling and zero extra threads, while natively integrating Wayland dispatch, POSIX signals, and future timers/IPC.
- **Alternatives Considered:** `tokio` async runtime or multi-threaded polling; rejected as unnecessary overhead for a single-surface desktop overlay.
- **Consequences:** All UI/platform state stays single-threaded; future async D-Bus/IPC services must bridge into `calloop` channels or sources.

## ADR-004: Runtime Capability Detection Independent of Compositor Identity
- **Status:** Accepted
- **Decision:** Detect protocol support (`zwlr_layer_shell_v1`, `wl_shm`, `wl_compositor` version, `wp_fractional_scale_v1`, `wp_viewporter`) at runtime from `wl_registry` (`src/platform/capabilities.rs`) rather than inferring from `CompositorKind`.
- **Reason:** Compositor versions and user configurations vary; capability checks prevent protocol errors (e.g., `wl_surface::damage_buffer` requires `wl_compositor >= 4`).
- **Alternatives Considered:** Hardcoding feature matrices per compositor name; rejected as brittle.
- **Consequences:** Startup fails fast with typed `PlatformError` if required globals are missing, and `damage_buffer` falls back cleanly to `damage` when `wl_surface.version() < 4`.

## ADR-005: Temporary `wl_shm` Renderer Behind a Backend-Agnostic Trait
- **Status:** Accepted
- **Decision:** Implement Phase 2B visual validation using `wl_shm` (`SlotPool`, premultiplied `Argb8888`) behind a `SurfaceRenderer` trait decoupled from `LayerSurface`, before introducing `wgpu` in Phase 3.
- **Reason:** Validates Wayland lifecycle, transparency, alpha premultiplication, scaling, and input regions without `wgpu`/`glyphon` complexity.
- **Alternatives Considered:** Implementing `wgpu` immediately in Phase 2B; rejected to isolate platform bugs from GPU/shader setup.
- **Consequences:** `ShmRenderer` is disposable and will be replaced by `WgpuRenderer` in Phase 3 without touching `platform::layer_shell`.

## ADR-006: Initial Layer Shell Geometry, Focus, and Input Region
- **Status:** Provisional (pending Niri/Hyprland verification in Phase 2B)
- **Decision:** Configure the initial surface with `220x36` logical px, top margin `8`, `Anchor::TOP | Anchor::LEFT | Anchor::RIGHT`, `Layer::Top`, `exclusive_zone(-1)`, and `KeyboardInteractivity::None`. Restrict pointer input via `wl_surface::set_input_region` when surface bounds exceed the pill.
- **Reason:** Prevents keyboard focus stealing and avoids shifting tiled/maximized windows. Because `wl_region` only supports axis-aligned rectangles, `set_input_region` covers the pill's rectangular bounding box rather than exact rounded corners.
- **Alternatives Considered:** `Anchor::TOP` alone (if a compositor stretches `LEFT | RIGHT` despite non-zero width); `Layer::Overlay` (as currently written in `config/default.toml`).
- **Consequences:** Phase 2B must verify `configure.new_size.0 == 220` on both Niri and Hyprland, and `config/default.toml` should be reconciled when config loading is implemented.

## ADR-007: Deferred Platform Backends (GNOME Wayland & X11)
- **Status:** Deferred
- **Decision:** Keep `src/platform/gnome/` (GNOME Shell Extension + IPC) and `src/platform/x11/` as empty architectural placeholders until the Niri/Hyprland MVP is complete.
- **Reason:** GNOME Shell does not support `zwlr_layer_shell_v1`, and X11 requires a separate windowing backend.
- **Alternatives Considered:** Building GNOME/X11 adapters in parallel; rejected to maintain MVP focus.
- **Consequences:** `PlatformBackend` trait in `src/platform/backend.rs` must remain window-system-agnostic so future adapters plug in cleanly.

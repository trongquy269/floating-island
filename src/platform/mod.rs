//! Platform abstraction layer.
//!
//! This module provides OS, compositor, and window-system integration.
//! The architecture separates concerns into:
//!
//! - [`backend`] — Platform backend trait and selection logic.
//! - [`capabilities`] — Runtime capability detection (independent of compositor identity).
//! - [`wayland`] — Shared Wayland connection and protocol handling.
//! - [`layer_shell`] — Generic wlr-layer-shell surface management (shared by all Wayland compositors).
//! - [`compositor`] — Compositor-specific integration (detection, Niri, Hyprland).
//! - [`gnome`] — Future GNOME Shell Extension integration.
//! - [`x11`] — Future X11 backend.

pub mod backend;
pub mod capabilities;
pub mod compositor;
pub mod gnome;
pub mod layer_shell;
pub mod wayland;
pub mod x11;

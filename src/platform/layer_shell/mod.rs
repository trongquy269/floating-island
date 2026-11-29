//! Generic wlr-layer-shell integration.
//!
//! This module provides a single Layer Shell backend used by all Wayland
//! compositors that support `zwlr_layer_shell_v1`. Niri and Hyprland
//! share this code — compositor-specific concerns live in
//! [`crate::platform::compositor`] instead.

pub mod surface;

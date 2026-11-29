//! Shared Wayland connection and protocol handling.
//!
//! This module owns the Wayland connection, event queue, and registry.
//! It is shared by all Wayland-based compositors (Niri, Hyprland, and
//! any future Wayland compositor) — there is exactly one Wayland backend,
//! not one per compositor.

pub mod connection;
pub mod input;
pub mod output;
pub mod surface;

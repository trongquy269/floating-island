//! Compositor-specific integration.
//!
//! This module handles functionality that genuinely differs between
//! compositors. The shared Wayland and Layer Shell code lives in sibling
//! modules; only compositor-specific IPC, configuration quirks, or
//! extended protocols belong here.

pub mod detection;
pub mod hyprland;
pub mod niri;

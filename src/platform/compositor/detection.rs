//! Compositor detection.
//!
//! Identifies the running compositor (Niri, Hyprland, or unknown) so
//! that compositor-specific adapters can be loaded. Detection uses
//! environment variables and compositor-specific IPC probes.
//!
//! **Important:** Compositor identity does not imply protocol capabilities.
//! Capabilities are detected separately in [`crate::platform::capabilities`].

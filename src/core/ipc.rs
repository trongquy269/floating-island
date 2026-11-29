//! IPC abstractions.
//!
//! Provides a compositor-agnostic interface for inter-process
//! communication. Compositor-specific transports (Niri socket,
//! Hyprland socket, D-Bus) are adapted behind this interface.

//! Compositor-delegated blur.
//!
//! Uses compositor-provided blur protocols (e.g., Hyprland's
//! blur-behind) when available, offloading the work to the
//! compositor's own rendering pipeline.

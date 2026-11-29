//! Platform backend trait and selection.
//!
//! Defines the interface that each platform backend (Wayland, future GNOME extension,
//! future X11) must implement. The application core programs against this trait
//! rather than any specific windowing system.

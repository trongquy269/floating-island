//! Application core.
//!
//! Platform-independent application state, event dispatch, IPC abstractions,
//! and service management. This module has no dependencies on any specific
//! compositor or windowing system.

pub mod events;
pub mod ipc;
pub mod services;
pub mod state;
pub mod types;

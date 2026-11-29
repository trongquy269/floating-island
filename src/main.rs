//! Float Island — a Dynamic Island for Linux desktop environments.

use tracing_subscriber::EnvFilter;

fn main() {
    // Initialize structured logging.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    tracing::info!("Float Island starting");

    // TODO(phase-2): Initialize platform backend.
    // TODO(phase-3): Initialize renderer.
    // TODO(phase-4): Enter event loop.
}

//! # Web service uptime axum
//!
//! **[documentation](https://docs.rs/web-service-uptime-axum/)**
//! •
//! **[source](https://github.com/joelparkerhenderson/web-service-uptime-axum/)**
//! •
//! **[llms.txt](https://raw.githubusercontent.com/joelparkerhenderson/web-service-uptime-axum/refs/heads/main/llms.txt)**
//! •
//! **[crate](https://crates.io/crates/web-service-uptime-axum)**
//! •
//! **[email](mailto:joel@joelparkerhenderson.com)**
//!
//! Web service that displays the program uptime by using Axum, Tokio, Rust.
//!
//! This is a very simple web service that we use for testing our systems.
//!
//! ## Steps
//!
//! Run the service using the default address 0.0.0.0:8080:
//!
//! ```sh
//! cargo run
//! ```
//!
//! Browse <https://localhost:8080/uptime>
//!
//! You should see a web page that displays the uptime in seconds.
//!
//! Wait a little bit, then use your browser to reload the web page.
//!
//! You should see the uptime increase a little bit.
//!
//! ## Options
//!
//! Run the service using an environment variable for a custom bind address:
//!
//! ```sh
//! export BIND="1.1.1.1:1111"
//! cargo run
//! ```
//!
//! Run the service using environment variables for a custom host and port:
//!
//! ```sh
//! export HOST="1.1.1.1"
//! export PORT="1111"
//! cargo run
//! ```
//!
//! ## References
//!
//! Based on Demo Rust Axum free open source software:
//! <https://github.com/joelparkerhenderson/demo-rust-axum>
//!

mod app;
mod conf;

/// Use tracing crates for application-level tracing output.
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Create the constant INSTANT so the program can track its own uptime.
pub static INSTANT: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(|| std::time::Instant::now());

/// The main function does these steps:
/// - Start tracing and emit a tracing event.
/// - Get a command line argument as our bind address.
/// - Create our application which is an axum router.
/// - Run our application as a hyper server.
#[tokio::main]
async fn main() {
    // Start tracing and emit a tracing event.
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();
    tracing::event!(tracing::Level::INFO, "main");

    // Create our application which is an axum router.
    let app = crate::app::app();

    // Run our application as a hyper server.
    let listener = tokio::net::TcpListener::bind(crate::conf::bind_string().await).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(crate::conf::shutdown_signal())
        .await
        .unwrap();
}

mod app;
mod catalog;
mod query;
mod text;
mod views;

use std::process::ExitCode;
use std::sync::Arc;

use catalog::Catalog;

#[tokio::main]
async fn main() -> ExitCode {
    let catalog = match Catalog::embedded() {
        Ok(catalog) => catalog,
        Err(e) => {
            eprintln!("spire-forge: invalid data: {e}");
            return ExitCode::FAILURE;
        }
    };
    let addr = std::env::var("SPIRE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_owned());
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("spire-forge: cannot listen on {addr}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "spire-forge: {} cards, {} relics on http://{addr}",
        catalog.cards.len(),
        catalog.relics.len()
    );
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    if let Err(e) = axum::serve(listener, app::router(Arc::new(catalog)))
        .with_graceful_shutdown(shutdown)
        .await
    {
        eprintln!("spire-forge: server error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

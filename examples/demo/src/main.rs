use axum::Router;
use static_files_axum::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bind = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let app = Router::new()
        .fallback_service(ResourceFiles::new("/", generate()).resolve_not_found_to_root());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    println!("Listening on http://{bind}");
    axum::serve(listener, app).await?;
    Ok(())
}

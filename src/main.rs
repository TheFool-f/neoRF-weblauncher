use axum::{
    Router,
    routing::get,
};

use tokio::net::TcpListener;

mod server;

mod functions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    let app: Router = Router::new()
        .route("/", get(functions::home))
        .route("/announcements/one", get(functions::announcement_one))
        .route("/announcements/two", get(functions::announcement_two))
        .route("/activateserver", get(server::activate_server));

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await?;  
    Ok(())
}
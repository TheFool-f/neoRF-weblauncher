use axum::{
    Router,
    routing::{get,post},
};

use tokio::net::TcpListener;
use std::sync::Arc;

mod server;

mod functions;



#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = server::ServerState {
        stdin_tx: Arc::new(tokio::sync::RwLock::new(None)),
    };
    let app: Router = Router::new()
        .route("/", get(functions::home))
        .route("/announcements/one", get(functions::announcement_one))
        .route("/announcements/two", get(functions::announcement_two))

        .route("/activateserver", post(server::activate_server))
        //.route("/sendcommand", post(server::send_command))
        .route("/getserverstatus", get(server::get_server_status))
        .route("/stopserver", post(server::stop_server))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await?;  
    Ok(())
}
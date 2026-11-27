use axum::{Router, routing::get };

async fn health_check()-> &'static str{
    "Ok"
}

 fn create_app() -> Router{
    Router::new()
        .route("/health", get(health_check))
}

 #[tokio::main]
 async fn main() {
    let app = create_app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
    .await
    .expect("Failed to bind tcp");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}

use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(home));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running at http://127.0.0.1:3000");
    println!("Press Ctrl+C to stop");

    axum::serve(listener, app).await.unwrap();
}

// String implements IntoResponse
async fn home() -> String {
    "Hello, Rustaceans".to_string()
}


use axum::{Router, routing::get, extract::Path };

async fn health_check()-> &'static str{
    "Ok"
}

async fn para(Path(input):Path<String>)->Result<String, String>{
    match input.parse::<u16>(){
        Ok(id) => Ok(format!("Your id is {}",id)),
        Err(_) => Err(format!("this is the error wrong data ",)),
    }
    
    
}
async fn okay(){
    println!("okayy");
}

 fn create_app() -> Router{
    Router::new()
        .route("/health", get(health_check))
        .route("/okay", get(okay))
        .route("/para/{id}", get(para))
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

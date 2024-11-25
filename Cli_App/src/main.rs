use actix_web::{web, App, HttpServer, Responder};
use std::sync::{Arc, Mutex};

struct AppState {
    counter: Arc<Mutex<u32>>,
}

async fn index(data: web::Data<AppState>) -> impl Responder {
    let mut counter = data.counter.lock().await.unwrap();
    *counter += 1;
    format!("Visit counter: {}", *counter)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state = web::Data::new(AppState {
        counter: Arc::new(Mutex::new(0)),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone()) 1 
            .route("/", web::get().to(index))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await?;

    Ok(())
}

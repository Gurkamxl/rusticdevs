use actix_web::{get, App, HttpResponse, HttpServer, Result};
use actix_files as fs;
use chrono::Local;

#[get("/time")]
async fn get_time() -> Result<HttpResponse> {
    let time = Local::now().format("%H:%M:%S").to_string();
    Ok(HttpResponse::Ok().body(time))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running at http://localhost:8080");
    HttpServer::new(|| {
        App::new()
            .service(get_time)
            .service(fs::Files::new("/", "./static").index_file("index.html"))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}


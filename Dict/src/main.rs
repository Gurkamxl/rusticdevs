use actix_web::{web, App, HttpServer}; // Removed unused Responder import
use serde::{Deserialize, Serialize};
use std::error::Error; // Import for error handling

#[derive(Debug, Serialize, Deserialize)]
struct Definition {
    word: String,
    phonetic: String,
    definitions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Response {
    word: String,
    phonetic: String,
    meanings: Vec<Definition>,
}

async fn get_definition(word: &str) -> Result<Response, Box<dyn Error>> {
    let url = format!("https://api.dictionaryapi.dev/api/v2/entries/en/{}", word);
    let response = reqwest::get(&url).await?;
    let data: Vec<Response> = response.json().await?;
    Ok(data[0])
}

async fn index(word: web::Path<(String,)>) -> Result<String, Box<dyn Error>> {
    let word = &word.0; // Borrow the string
    let definition = get_definition(word).await?;

    let html = format!(
        "<h1>{}</h1>
        <p>Phonetic: {}</p>
        <ul>
            {}
        </ul>",
        definition.word,
        definition.phonetic,
        definition.meanings.iter().map(|m| format!("<li>{}</li>", m.definitions.join(", "))).collect::<String>()
    );

    Ok(html)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/{word}", web::get().to(index))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await?;

    Ok(())
}

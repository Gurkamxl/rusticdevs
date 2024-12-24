use actix::{Actor, StreamHandler, Message, AsyncContext, Handler, Addr};
use actix_web::{web, App, HttpServer, HttpResponse, Error, HttpRequest};
use actix_web_actors::ws;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Message, Clone)]
#[rtype(result = "()")]
struct ChatMessage {
    name: String,
    content: String,
}

struct ChatServer {
    clients: Mutex<HashMap<String, (String, Addr<WsConnection>)>>,
}

#[derive(Clone)]
struct WsConnection {
    id: String,
    name: Option<String>,
    server: Arc<ChatServer>,
}

#[derive(Serialize, Deserialize)]
struct WebMessage {
    message_type: String,
    content: String,
}

impl Actor for WsConnection {
    type Context = ws::WebsocketContext<Self>;
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsConnection {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                let msg: WebMessage = serde_json::from_str(&text).unwrap();
                
                match msg.message_type.as_str() {
                    "name" => {
                        self.name = Some(msg.content.clone());
                        let mut clients = self.server.clients.lock().unwrap();
                        let name = msg.content.clone();
                        clients.insert(self.id.clone(), (name.clone(), ctx.address()));
                        ctx.text(format!("Welcome {}!", name));
                    }
                    "chat" => {
                        if let Some(name) = &self.name {
                            let clients = self.server.clients.lock().unwrap();
                            for (_, (_, addr)) in clients.iter() {
                                addr.do_send(ChatMessage {
                                    name: name.clone(),
                                    content: msg.content.clone(),
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

impl Handler<ChatMessage> for WsConnection {
    type Result = ();
    
    fn handle(&mut self, msg: ChatMessage, ctx: &mut Self::Context) {
        ctx.text(format!("{}: {}", msg.name, msg.content));
    }
}

async fn chat_ws(_: web::Data<Arc<ChatServer>>) -> Result<HttpResponse, Error> {
    let resp = HttpResponse::Ok()
        .content_type("text/html")
        .body(include_str!("../static/index.html"));
    Ok(resp)
}

async fn ws_route(
    req: HttpRequest,
    stream: web::Payload,
    server: web::Data<Arc<ChatServer>>,
) -> Result<HttpResponse, Error> {
    let id = uuid::Uuid::new_v4().to_string();
    let conn = WsConnection {
        id: id.clone(),
        name: None,
        server: server.get_ref().clone(),
    };
    ws::start(conn, &req, stream)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let chat_server = Arc::new(ChatServer {
        clients: Mutex::new(HashMap::new()),
    });

    println!("Server running on 0.0.0.0:8080");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(chat_server.clone()))
            .route("/", web::get().to(chat_ws))
            .route("/ws", web::get().to(ws_route))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}

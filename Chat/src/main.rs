use actix::prelude::*;
use actix_web::{web, App, HttpResponse, HttpServer, Responder, HttpRequest};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, Message)]
#[rtype(result = "()")]
struct ChatMessage {
    username: String,
    content: String,
    timestamp: String,
}

struct ChatState {
    messages: Mutex<Vec<ChatMessage>>,
    clients: Mutex<HashMap<Uuid, Addr<ChatWebSocket>>>,
}

struct ChatWebSocket {
    chat_state: Arc<ChatState>,
    session_id: Uuid,
}

impl ChatWebSocket {
    fn new(chat_state: Arc<ChatState>) -> Self {
        Self {
            chat_state,
            session_id: Uuid::new_v4(),
        }
    }
}

impl Actor for ChatWebSocket {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        let mut clients = self.chat_state.clients.lock().unwrap();
        clients.insert(self.session_id, ctx.address());
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        let mut clients = self.chat_state.clients.lock().unwrap();
        clients.remove(&self.session_id);
    }
}

impl Handler<ChatMessage> for ChatWebSocket {
    type Result = ();

    fn handle(&mut self, msg: ChatMessage, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.text(serde_json::to_string(&msg).unwrap());
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatWebSocket {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                // Parse incoming message
                match serde_json::from_str::<ChatMessage>(&text) {
                    Ok(chat_msg) => {
                        let chat_state = self.chat_state.clone();
                        chat_state.messages.lock().unwrap().push(chat_msg.clone());
                        
                        // Broadcast to all connected clients
                        let clients = chat_state.clients.lock().unwrap();
                        for (_, client) in clients.iter() {
                            // Use tell method instead of do_send
                            client.try_send(chat_msg.clone()).ok();
                        }
                    }
                    Err(_) => {
                        println!("Invalid message format");
                    }
                }
            }
            _ => (),
        }
    }
}

async fn websocket(
    req: HttpRequest,
    stream: web::Payload,
    chat_state: web::Data<Arc<ChatState>>,
) -> Result<HttpResponse, actix_web::Error> {
    ws::start(
        ChatWebSocket::new(chat_state.get_ref().clone()),
        &req,
        stream,
    )
}

async fn get_messages(chat_state: web::Data<Arc<ChatState>>) -> impl Responder {
    let messages = chat_state.messages.lock().unwrap().clone();
    HttpResponse::Ok().json(messages)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let chat_state = Arc::new(ChatState {
        messages: Mutex::new(Vec::new()),
        clients: Mutex::new(HashMap::new()),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(chat_state.clone()))
            .route("/ws", web::get().to(websocket))
            .route("/messages", web::get().to(get_messages))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}

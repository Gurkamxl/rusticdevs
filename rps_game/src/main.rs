use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use warp::ws::{Message, WebSocket};
use warp::Filter;
use serde::{Deserialize, Serialize};
use futures::{StreamExt, SinkExt};
use uuid::Uuid;

type Players = Arc<RwLock<HashMap<String, Player>>>;
type Games = Arc<RwLock<HashMap<String, Game>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Player {
    id: String,
    game_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Game {
    id: String,
    player1: String,
    player2: Option<String>,
    moves: HashMap<String, String>,
    result: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GameMove {
    game_id: String,
    player_id: String,
    choice: String,
}

async fn handle_ws_client(ws: WebSocket, players: Players, games: Games) {
    let player_id = Uuid::new_v4().to_string();
    let player = Player {
        id: player_id.clone(),
        game_id: None,
    };

    players.write().await.insert(player_id.clone(), player);

    let (mut ws_tx, mut ws_rx) = ws.split();

    while let Some(result) = ws_rx.next().await {
        let msg = match result {
            Ok(msg) => msg,
            Err(_) => break,
        };

        if let Ok(text) = msg.to_str() {
            let game_move: GameMove = match serde_json::from_str(text) {
                Ok(move_data) => move_data,
                Err(_) => continue,
            };

            let mut games = games.write().await;
            if let Some(game) = games.get_mut(&game_move.game_id) {
                game.moves.insert(game_move.player_id.clone(), game_move.choice);
                
                if game.moves.len() == 2 {
                    game.result = Some(determine_winner(&game.moves));
                    let game_state = serde_json::to_string(&game).unwrap();
                    if let Err(_) = ws_tx.send(Message::text(game_state)).await {
                        break;
                    }
                }
            }
        }
    }

    players.write().await.remove(&player_id);
}

fn determine_winner(moves: &HashMap<String, String>) -> String {
    let moves: Vec<_> = moves.values().collect();
    match (moves[0].as_str(), moves[1].as_str()) {
        ("rock", "scissors") | ("paper", "rock") | ("scissors", "paper") => "Player 1 wins!".to_string(),
        ("rock", "paper") | ("paper", "scissors") | ("scissors", "rock") => "Player 2 wins!".to_string(),
        _ => "It's a tie!".to_string(),
    }
}

#[tokio::main]
async fn main() {
    let players = Players::default();
    let games = Games::default();

    let players = warp::any().map(move || players.clone());
    let games = warp::any().map(move || games.clone());

    let websocket = warp::path("ws")
        .and(warp::ws())
        .and(players)
        .and(games)
        .map(|ws: warp::ws::Ws, players, games| {
            ws.on_upgrade(move |socket| handle_ws_client(socket, players, games))
        });

    let static_files = warp::path::end()
        .and(warp::fs::file("static/index.html"))
        .or(warp::path("static").and(warp::fs::dir("static")));

    let routes = websocket.or(static_files);
    
    println!("Server starting at http://localhost:3030");
    warp::serve(routes).run(([0, 0, 0, 0], 3030)).await;
}

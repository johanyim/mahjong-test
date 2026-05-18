use std::thread::yield_now;

pub mod room;
use room::*;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::Method,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};

use dashmap::DashMap;
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Deserialize;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "axum_server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_origin(tower_http::cors::Any);

    let room_manager = RoomManager {
        rooms: DashMap::new(),
    };

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        //.route("/join_room", get())
        .route("/create_room", post(create_room))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(room_manager);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("WebSocket server running on ws://localhost:3000/ws");

    axum::serve(listener, app).await?;

    Ok(())
}

//pub enum GameMessage {
//
//}
//
//
//pub enum GameEvent {
//
//}

async fn create_room(State(room_manager): State<RoomManager>) {
    room_manager.create_room();
    //room_id.to_u128_le()
}

#[derive(Deserialize)]
pub struct RoomParams {
    room_id: Uuid,
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    Query(room_params): Query<RoomParams>,
    State(room_manager): State<RoomManager>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, room_manager, room_params))
}

async fn handle_socket(socket: WebSocket, room_manager: RoomManager, room_params: RoomParams) {
    println!("Client connected");

    let Some(room) = room_manager.rooms.get(&room_params.room_id) else {
        return;
    };

    // make a new input pipe for client->room transmission
    let room_tx = room.tx.clone();

    // subscribe to the room events for room->client broadcast
    let mut room_rx = room.events.subscribe();

    let (mut ws_sender, mut ws_receiver) = socket.split();

    // notify room
    // TODO: get the player's uuid from the cookies or something
    let _ = room_tx.send(RoomMessage::Join(Uuid::new_v4())).await;

    loop {
        tokio::select! {

            // frontend -> server -> room task
            msg = ws_receiver.next() => {
                match msg {
                    Some(Ok(message)) => {
                        // do something with the client message
                    }
                    _ => break
                }
            }


            // room -> server -> client (frontend)
            event = room_rx.recv() => {
                match event {
                    Ok(event) => {
                        // do something with the room event
                    },
                    _ => break,
                }
            }
        }
    }

    println!("Connection closed");
}

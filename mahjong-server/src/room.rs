use dashmap::DashMap;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct RoomHandle {
    pub tx: tokio::sync::mpsc::Sender<RoomMessage>,
    pub events: tokio::sync::broadcast::Sender<RoomEvent>,
}

/// holds all room handles (mpsc senders)
#[derive(Clone, Debug, Default)]
pub struct RoomManager {
    pub rooms: DashMap<Uuid, RoomHandle>,
}
impl RoomManager {
    pub fn create_room(&self) -> Uuid {
        let room_id = Uuid::new_v4();
        let (mut tx, mut rx) = tokio::sync::mpsc::channel(128);
        let (mut event_tx, mut event_rx) = tokio::sync::broadcast::channel(128);

        tokio::spawn(room_loop(room_id, rx));

        self.rooms.insert(
            room_id,
            RoomHandle {
                tx,
                events: event_tx,
            },
        );

        room_id
    }
}

pub enum RoomMessage {
    Chat(Uuid, String),
    Join(Uuid),
    Leave(Uuid),
}

#[derive(Clone)]
pub enum RoomEvent {
    Chat(Uuid, String),
    Join(Uuid),
    Leave(Uuid),
}

async fn room_loop(room_id: Uuid, tx: tokio::sync::mpsc::Receiver<RoomMessage>) {
    loop {
        println!("Room: {:?}", room_id);
    }
}

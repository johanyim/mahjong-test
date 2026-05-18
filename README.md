# experimental notes
- room created by server, pushed into hashmap (dashmap) 


## guest player 
- non authenticated player
- gets guest id from entering the browser
- stored in browser storage (or http)


## rooms
- each room separate thread, no locking
    - thread local storage holds player uuids, game state, scores, etc.
- clients join room (waiting [2/4]) etc. 
- upon joining, browser storage stores room id
-  
- room struct contains room info t
- room  
- 



##### TODO:

- Players joining into rooms
    - Spawn one thread for a room creation. (Actor model)
        - runs a 'room loop'
            - ```rust
            fn room_loop(mut rx: Receiver<ClientMessage>) {
                while let Some(msg) = rx.recv().await {
                    match msg {
                        _ => { etc...},
                    }
                }
                broadcast_state(&room);
            }
            ```
    - Room id stored in browser
    - broadcast message into room 

- Session manager struct / map
    - Creates sessions 
    - stores players per ongoing session



- Room manager 


- Game manager
    - Game state controller
    - state machine
    - validates moves 
    - infers the next state
    - reducer pattern



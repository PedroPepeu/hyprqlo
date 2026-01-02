use smithay_client_toolkit::reexports::calloop::{EventLoop, LoopSignal};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use wayland_client::{Connection, QueueHandle};
use wayland_client::globals::registry_queue_init;

mod state;
mod lock;
mod input;
mod render;
use state::AppState;

fn main() {
    env_logger::init();

    // 1. Connect to Wayland
    let conn = Connection::connect_to_env().expect("Failed to connect to Wayland server");
    let (globals, event_queue) = registry_queue_init(&conn).unwrap();
    let qh: QueueHandle<AppState> = event_queue.handle();

    // 2. Setup Event Loop (Calloop)
    let mut event_loop: EventLoop<AppState> = EventLoop::try_new().unwrap();
    let loop_handle = event_loop.handle();
    
    // 3. Initialize App State
    let mut state = AppState::new(&globals, &qh);

    // Request Lock
    if let Some(manager) = &state.lock_manager {
        println!("Requesting session lock...");
        let lock = manager.lock(&qh, ());
        state.lock = Some(lock);
    } else {
        eprintln!("Cannot request lock: Manager not available");
        state.running = false;
    }

    // 4. Insert Wayland Source into Loop
    WaylandSource::new(conn.clone(), event_queue)
        .insert(loop_handle)
        .unwrap();

    // 5. Run Loop
    println!("Hyprqlo started. Waiting for events...");
    
    loop {
        event_loop.dispatch(None, &mut state).unwrap();
        
        if !state.running {
            break;
        }
    }
}

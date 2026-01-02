use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};

use crate::state::AppState;
use crate::render::GlRenderer;

impl Dispatch<ExtSessionLockManagerV1, ()> for AppState {
    fn event(
        _state: &mut Self,
        _proxy: &ExtSessionLockManagerV1,
        _event: <ExtSessionLockManagerV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtSessionLockV1, ()> for AppState {
    fn event(
        state: &mut Self,
        lock: &ExtSessionLockV1,
        event: <ExtSessionLockV1 as Proxy>::Event,
        _data: &(),
        conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            ext_session_lock_v1::Event::Locked => {
                println!("Session Locked! Creating surfaces...");
                let outputs: Vec<_> = state.output_state.outputs().collect();
                for output in outputs {
                    let surface = state.compositor_state.create_surface(qh);
                    let lock_surface = lock.get_lock_surface(&surface, &output, qh, ());
                    
                    state.lock_surfaces.push((lock_surface, surface, None));
                }
            }
            ext_session_lock_v1::Event::Finished => {
                println!("Session finished/unlocked. Exiting.");
                state.running = false;
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtSessionLockSurfaceV1, ()> for AppState {
    fn event(
        state: &mut Self,
        lock_surface: &ExtSessionLockSurfaceV1,
        event: <ExtSessionLockSurfaceV1 as Proxy>::Event,
        _data: &(),
        conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            ext_session_lock_surface_v1::Event::Configure { serial, width, height } => {
                println!("Configure lock surface: {}x{} serial={}", width, height, serial);
                lock_surface.ack_configure(serial);

                for (ls, ws, renderer) in &mut state.lock_surfaces {
                    if ls == lock_surface {
                         // found it
                         // If width/height is 0 (unlikely for configure but possible in shell protocols), ignore or set min?
                         // Protocol says width and height are strictly positive.
                         
                         if let Some(r) = renderer {
                             r.resize(width, height);
                             r.draw();
                         } else {
                             // Initialize Renderer
                             let mut r = GlRenderer::new(ws, conn, width, height);
                             r.draw();
                             *renderer = Some(r);
                         }
                         break;
                    }
                }
            }
            _ => {}
        }
    }
}

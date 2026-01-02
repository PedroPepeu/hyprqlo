use smithay_client_toolkit::{
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    seat::{SeatHandler, SeatState},
    shm::{Shm, ShmHandler},
    compositor::{CompositorHandler, CompositorState},
    delegate_output, delegate_registry, delegate_seat, delegate_shm, delegate_compositor,
    delegate_pointer, delegate_keyboard,
    reexports::calloop::LoopHandle,
};
use wayland_client::{
    protocol::{wl_output, wl_seat, wl_shm, wl_compositor, wl_surface},
    Connection, QueueHandle, Proxy,
};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_v1::ExtSessionLockV1,
    ext_session_lock_surface_v1::ExtSessionLockSurfaceV1,
};
use crate::render::GlRenderer;

pub struct AppState {
    pub registry_state: RegistryState,
    pub output_state: OutputState,
    pub seat_state: SeatState,
    pub shm: Shm,
    pub compositor_state: CompositorState,
    
    // Session Lock
    pub lock_manager: Option<ExtSessionLockManagerV1>,
    pub lock: Option<ExtSessionLockV1>,
    pub lock_surfaces: Vec<(ExtSessionLockSurfaceV1, wl_surface::WlSurface, Option<GlRenderer>)>,

    pub running: bool,
}

impl AppState {
    pub fn new(globals: &wayland_client::globals::GlobalList, qh: &QueueHandle<AppState>) -> Self {
        let registry_state = RegistryState::new(globals);
        let output_state = OutputState::new(globals, qh);
        let seat_state = SeatState::new(globals, qh);
        let shm = Shm::bind(globals, qh).expect("wl_shm not available");
        let compositor_state = CompositorState::bind(globals, qh).expect("wl_compositor not available");

        // Bind Session Lock Manager if available (it might not be advertised if we are not privileged yet, 
        // but normally screen lockers are privileged. However, usually it's just a global.)
        let lock_manager = globals.bind(qh, 1..=1, ()).ok();
        if lock_manager.is_none() {
            eprintln!("ext-session-lock-v1 not advertised!");
        }

        Self {
            registry_state,
            output_state,
            seat_state,
            shm,
            compositor_state,
            lock_manager,
            lock: None,
            lock_surfaces: Vec::new(),
            running: true,
        }
    }
}

// Delegate implementations
delegate_registry!(AppState);
delegate_output!(AppState);
delegate_seat!(AppState);
delegate_shm!(AppState);
delegate_compositor!(AppState);
delegate_pointer!(AppState);
delegate_keyboard!(AppState);

impl CompositorHandler for AppState {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_factor: i32,
    ) {}
    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _time: u32,
    ) {}
    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {}
    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {}

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {}

}

impl OutputHandler for AppState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        println!("New output detected");
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        println!("Output updated");
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        println!("Output destroyed");
    }
}

impl SeatHandler for AppState {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
    ) {
         println!("New seat detected");
    }

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: smithay_client_toolkit::seat::Capability,
    ) {
        if capability == smithay_client_toolkit::seat::Capability::Keyboard {
             println!("Keyboard capability detected");
             self.seat_state.get_keyboard(qh, &seat, None).ok();
        }
        if capability == smithay_client_toolkit::seat::Capability::Pointer {
             println!("Pointer capability detected");
             self.seat_state.get_pointer(qh, &seat).ok();
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
        _capability: smithay_client_toolkit::seat::Capability,
    ) {}

    fn remove_seat(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
    ) {}
}

impl ShmHandler for AppState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for AppState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }



    fn runtime_add_global(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _name: u32,
        _interface: &str,
        _version: u32,
    ) {
    }

    fn runtime_remove_global(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _name: u32,
        _interface: &str,
    ) {
    }

}

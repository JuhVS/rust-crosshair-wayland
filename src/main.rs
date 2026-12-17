
use std::num::NonZeroU32;

use smithay_client_toolkit::{
    compositor::{
        CompositorHandler,
        CompositorState,
        Region,
    },
    delegate_registry,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        wlr_layer::{
            Anchor,
            KeyboardInteractivity,
            Layer,
            LayerShell,
            LayerShellHandler,
            LayerSurface,
            LayerSurfaceConfigure,
        },
        WaylandSurface,
    },
    shm::{
        slot::SlotPool,
        Shm,
        ShmHandler,
    },
};

use wayland_client::{
    globals::registry_queue_init,
    protocol::{
        wl_output,
        wl_shm,
        wl_surface,
    },
    Connection,
    QueueHandle,
};

const RADIUS: i32 = 3;

struct Crosshair {
    registry_state: RegistryState,
    output_state: OutputState,
    shm: Shm,

    layer: LayerSurface,
    input_region: Region,

    pool: Option<SlotPool>,

    width: u32,
    height: u32,

    configured: bool,
    exit: bool,
}

impl Crosshair {
    fn draw(&mut self) {
        let width = self.width;
        let height = self.height;

        if width == 0 || height == 0 {
            return;
        }

        let stride = (width * 4) as i32;

        let mut pool = SlotPool::new(
            (width * height * 4) as usize,
            &self.shm,
        )
        .expect("Failed to create Wayland buffer pool");

        let (buffer, canvas) = pool
            .create_buffer(
                width as i32,
                height as i32,
                stride,
                wl_shm::Format::Argb8888,
            )
            .expect("Failed to create buffer");

        let center_x = (width / 2) as i32;
        let center_y = (height / 2) as i32;

        // O buffer começa completamente transparente.
        for (index, pixel) in canvas.chunks_exact_mut(4).enumerate() {
            let x = (index % width as usize) as i32;
            let y = (index / width as usize) as i32;

            let dx = x - center_x;
            let dy = y - center_y;

            if dx * dx + dy * dy <= RADIUS * RADIUS {
                // ARGB8888: verde completamente opaco.
                let color = 0xFF00FF00u32;
                pixel.copy_from_slice(&color.to_ne_bytes());
            }
        }

        // Atualiza a superfície Wayland.
        self.layer
            .wl_surface()
            .damage_buffer(0, 0, width as i32, height as i32);

        buffer
            .attach_to(self.layer.wl_surface())
            .expect("Failed to attach buffer");

        self.layer.commit();

        self.pool = Some(pool);
    }
}

impl CompositorHandler for Crosshair {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {}

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {}

    fn frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: u32,
    ) {}

    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {}

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {}
}

impl OutputHandler for Crosshair {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_output::WlOutput,
    ) {}

    fn update_output(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_output::WlOutput,
    ) {}

    fn output_destroyed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_output::WlOutput,
    ) {}
}

impl LayerShellHandler for Crosshair {
    fn closed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
    ) {
        self.exit = true;
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        self.width = NonZeroU32::new(configure.new_size.0)
            .map_or(0, NonZeroU32::get);

        self.height = NonZeroU32::new(configure.new_size.1)
            .map_or(0, NonZeroU32::get);

        if self.width > 0 && self.height > 0 {
            self.configured = true;
            self.draw();
        }
    }
}

impl ShmHandler for Crosshair {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

delegate_registry!(Crosshair);

impl ProvidesRegistryState for Crosshair {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    registry_handlers![OutputState];
}

smithay_client_toolkit::delegate_dispatch2!(Crosshair);

fn main() {
    let connection = Connection::connect_to_env()
        .expect("Unable to connect to Wayland");

    let (globals, mut event_queue) =
        registry_queue_init(&connection)
            .expect("Unable to initialize Wayland registry");

    let qh = event_queue.handle();

    let compositor = CompositorState::bind(&globals, &qh)
        .expect("wl_compositor unavailable");

    let layer_shell = LayerShell::bind(&globals, &qh)
        .expect("zwlr_layer_shell_v1 unavailable");

    let shm = Shm::bind(&globals, &qh)
        .expect("wl_shm unavailable");

    let surface = compositor.create_surface(&qh);

    let layer = layer_shell.create_layer_surface(
        &qh,
        surface,
        Layer::Overlay,
        Some("rust-crosshair"),
        None,
    );

    // Ancoragem nas quatro extremidades:
    // a superfície ocupa toda a área do output.
    layer.set_anchor(
        Anchor::TOP
            | Anchor::BOTTOM
            | Anchor::LEFT
            | Anchor::RIGHT,
    );

    layer.set_size(0, 0);

    layer.set_exclusive_zone(-1);

    layer.set_keyboard_interactivity(
        KeyboardInteractivity::None,
    );

    // Região de entrada vazia: click-through.
    let input_region = Region::new(&compositor)
        .expect("Unable to create input region");

    layer
        .wl_surface()
        .set_input_region(Some(input_region.wl_region()));

    // Primeiro commit: aguarda o configure do compositor.
    layer.commit();

    let mut crosshair = Crosshair {
        registry_state: RegistryState::new(&globals),
        output_state: OutputState::new(&globals, &qh),
        shm,

        layer,
        input_region,

        pool: None,

        width: 0,
        height: 0,

        configured: false,
        exit: false,
    };

    println!("Rust Crosshair iniciado.");

    while !crosshair.exit {
        if let Err(error) =
            event_queue.blocking_dispatch(&mut crosshair)
        {
            eprintln!("Wayland error: {error}");
            break;
        }
    }
}

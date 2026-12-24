use std::io;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use smithay_client_toolkit::{
    background_effect::{BackgroundEffectHandler, BackgroundEffectState},
    compositor::{CompositorHandler, CompositorState},
    delegate_dispatch2, delegate_registry,
    output::{OutputHandler, OutputState},
    reexports::protocols::wp::relative_pointer::zv1::client::zwp_relative_pointer_v1::ZwpRelativePointerV1,
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        pointer::{AxisScroll, PointerEvent, PointerEventKind, PointerHandler},
        relative_pointer::{RelativeMotionEvent, RelativePointerHandler, RelativePointerState},
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            KeyboardInteractivity, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
    },
    shm::{Shm, ShmHandler},
};
use wayland_client::{
    Connection, EventQueue, QueueHandle,
    backend::WaylandError,
    globals::{GlobalList, registry_queue_init},
    protocol::{wl_output, wl_pointer, wl_seat, wl_surface},
};

use crate::config::Config;
use crate::den::{self, Den, Home, Studio};
use crate::dragon::{self, Dragon};
use crate::ipc::{self, Command, Server};
use crate::pet::{self, Mood, Pet};
use crate::season;
use crate::sense::{Readings, Senses};
use crate::state;
use crate::text::Font;

const NAMESPACE: &str = "toothless";
const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;
const BTN_MIDDLE: u32 = 0x112;
/// How far the pointer has to go with the button down before a pat becomes a carry.
const DRAG: f32 = 6.0;
/// Scrolling this far, in 120ths of a wheel click, changes dragon.
const SCROLL_STEP: f64 = 120.0;
/// A touchpad scrolls in pixels; about this many of them to a wheel click.
const SCROLL_PIXELS: f64 = 15.0;
/// How far apart several dragons start out, in design units.
const SPACING: f32 = 150.0;
/// Degrees Celsius that no dragon could live through, nor any computer.
const LUDICROUS: f32 = 1000.0;

/// The left button, held down on a dragon.
struct Grab {
    den: usize,
    /// Where on the surface it went down.
    at: (f64, f64),
    /// How far the pointer has gone since.
    moved: (f32, f32),
    carrying: bool,
}

pub struct App {
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,
    shm: Shm,
    compositor: CompositorState,
    layer_shell: LayerShell,
    background_effect: BackgroundEffectState,
    relative_pointer_state: RelativePointerState,

    config: Config,
    blur: bool,
    dragons: Vec<Box<dyn Dragon>>,
    /// None when no font could be found, and he can't say anything.
    font: Option<Font>,
    dens: Vec<Den>,
    senses: Senses,
    readings: Readings,
    server: Option<Server>,

    pointer: Option<wl_pointer::WlPointer>,
    relative_pointer: Option<ZwpRelativePointerV1>,
    grab: Option<Grab>,
    scrolled: f64,
    next_sample: Instant,
    /// Whether it has been cooler than `LUDICROUS` since starting. Whatever restarts him
    /// after a meltdown would otherwise have him at it for ever over a broken sensor.
    cooled: bool,
    /// When a meltdown ends, and everything with it.
    ends: Option<Instant>,
}

impl App {
    pub fn new(globals: &GlobalList, qh: &QueueHandle<Self>, config: Config) -> Result<Self> {
        let compositor = CompositorState::bind(globals, qh).context("wl_compositor unavailable")?;
        let shm = Shm::bind(globals, qh).context("wl_shm unavailable")?;
        let layer_shell = LayerShell::bind(globals, qh)
            .context("wlr-layer-shell unavailable, this compositor cannot host toothless")?;
        let background_effect = BackgroundEffectState::new(globals, qh);
        let blur = config.blur && background_effect.ext_background_effect_manager_v1().is_ok();

        let font = Font::find(&config.font)
            .inspect_err(|err| log::error!("no speech bubbles: {err:#}"))
            .ok();
        let server = Server::bind()
            .inspect_err(|err| log::warn!("toothless msg won't reach this one: {err:#}"))
            .ok();

        let dragons = dragon::all()?;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |t| t.subsec_nanos());
        let dens = state::load(&config.dragons)
            .unwrap_or_else(|| config.dragons.clone())
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let kind = dragons.iter().position(|d| d.name() == name).unwrap_or(0);
                let seed = seed.wrapping_add((i as u32 + 1).wrapping_mul(0x9e37_79b9));
                Den::new(kind, Pet::new(config.thresholds(), config.roam, seed))
            })
            .collect();

        Ok(Self {
            registry_state: RegistryState::new(globals),
            seat_state: SeatState::new(globals, qh),
            output_state: OutputState::new(globals, qh),
            relative_pointer_state: RelativePointerState::bind(globals, qh),
            shm,
            compositor,
            layer_shell,
            background_effect,
            config,
            blur,
            dragons,
            font,
            dens,
            senses: Senses::new(),
            readings: Readings::default(),
            server,
            pointer: None,
            relative_pointer: None,
            grab: None,
            scrolled: 0.0,
            next_sample: Instant::now(),
            cooled: false,
            ends: None,
        })
    }

    fn output_name(&self, output: &wl_output::WlOutput) -> Option<String> {
        self.output_state.info(output).and_then(|info| info.name)
    }

    /// How far a dragon can go on `output`, along the edge and away from it.
    fn room(&self, output: &wl_output::WlOutput) -> (f32, f32) {
        let Some((width, height)) = self
            .output_state
            .info(output)
            .and_then(|info| info.logical_size)
        else {
            // no telling how big it is, so he'd better stay in his corner
            return (0.0, 0.0);
        };
        let (w, h) = den::size(&self.config);
        (
            (width - w as i32 - self.config.horizontal_margin() * 2) as f32,
            (height - h as i32 - self.config.vertical_margin() * 2) as f32,
        )
    }

    /// Gives every dragon without a home one on `output`, if it's the right output.
    fn settle(&mut self, qh: &QueueHandle<Self>, output: wl_output::WlOutput) {
        let name = self.output_name(&output);
        if let Some(wanted) = &self.config.output
            && name.as_ref() != Some(wanted)
        {
            return;
        }
        let room = self.room(&output);
        let unit = den::unit(&self.config);
        for i in 0..self.dens.len() {
            if self.dens[i].home.is_some() {
                continue;
            }
            let layer = self.layer_shell.create_layer_surface(
                qh,
                self.compositor.create_surface(qh),
                self.config.layer,
                Some(NAMESPACE),
                Some(&output),
            );
            let (width, height) = den::size(&self.config);
            layer.set_anchor(self.config.corner.anchor());
            layer.set_size(width, height);
            layer.set_keyboard_interactivity(KeyboardInteractivity::None);

            let blur = self.blur.then(|| {
                self.background_effect
                    .get_background_effect(layer.wl_surface(), qh)
            });
            let blur = blur.transpose().unwrap_or_else(|err| {
                log::error!("failed to request blur: {err}");
                None
            });

            // the first in the corner, the rest in a line from it
            let along = i as f32 * SPACING * unit;
            let x = if self.config.corner.is_right() {
                room.0 - along
            } else {
                along
            };
            let den = &mut self.dens[i];
            den.pet.set_room(room.0, room.1);
            den.pet.place(x, self.config.mirrored());

            layer.commit();
            log::info!(
                "{} is settling on output {}",
                self.dragons[den.kind].name(),
                name.as_deref().unwrap_or("<unnamed>")
            );
            den.home = Some(Home::new(output.clone(), layer, blur));
        }
    }

    fn den_of(&self, surface: &wl_surface::WlSurface) -> Option<usize> {
        self.dens.iter().position(|den| den.owns(surface))
    }

    /// Swaps the dragon in `den` for the one `by` places on, and remembers it.
    fn change(&mut self, den: usize, by: isize) {
        let count = self.dragons.len() as isize;
        let kind = (self.dens[den].kind as isize + by).rem_euclid(count) as usize;
        self.become_dragon(den, kind);
    }

    fn become_dragon(&mut self, den: usize, kind: usize) {
        if self.dens[den].kind != kind {
            self.dens[den].kind = kind;
            let out: Vec<String> = self
                .dens
                .iter()
                .map(|den| self.dragons[den.kind].name().to_owned())
                .collect();
            if let Err(err) = state::save(&self.config.dragons, &out) {
                log::warn!("won't remember which dragon this was: {err:#}");
            }
        }
        self.dens[den].pet.poke();
        self.dens[den].nudge();
    }

    /// Does what `toothless msg` asked. The first dragon answers for things only one can do.
    fn obey(&mut self, command: Command) -> String {
        match command {
            Command::Status => return self.status(),
            Command::Next => self.change(0, 1),
            Command::Previous => self.change(0, -1),
            Command::Dragon(name) => {
                if let Some(kind) = self.dragons.iter().position(|d| d.name() == name) {
                    self.become_dragon(0, kind);
                }
            }
            Command::Say(text) => self.dens[0].say(text),
            Command::Go(place) => self.dens[0].pet.go(place),
            Command::Trick => self.dens.iter_mut().for_each(|den| den.pet.trick()),
            Command::Feed => self.dens.iter_mut().for_each(|den| den.pet.feed()),
            Command::Sleep => self.dens.iter_mut().for_each(|den| den.pet.sleep()),
            Command::Wake => self.dens.iter_mut().for_each(|den| den.pet.wake()),
            Command::Moonwalk => self.dens.iter_mut().for_each(|den| den.pet.moonwalk()),
            Command::MeltDown => self.melt_down(LUDICROUS),
        }
        self.dens.iter_mut().for_each(Den::nudge);
        String::new()
    }

    /// Far too hot to go on: every dragon goes up in smoke, and then the process ends.
    fn melt_down(&mut self, degrees: f32) {
        if self.ends.is_some() {
            return;
        }
        log::warn!("{degrees:.0}° is too hot for any dragon, goodbye");
        self.ends = Some(Instant::now() + Duration::from_secs_f32(pet::MELTDOWN));
        for den in &mut self.dens {
            den.pet.melt_down();
            den.nudge();
        }
        self.dens[0].say(format!("{degrees:.0}°?! I think I'm going to—"));
    }

    fn status(&self) -> String {
        let number = |value: Option<f32>| value.map_or("null".to_owned(), |v| format!("{v:.1}"));
        let dragons: Vec<String> = self
            .dens
            .iter()
            .map(|den| {
                let (x, y) = den.pet.position();
                let mood = if den.pet.asleep() {
                    Mood::Asleep
                } else {
                    den.pet.mood()
                };
                let output = den
                    .home
                    .as_ref()
                    .and_then(|home| self.output_name(&home.output));
                format!(
                    r#"{{"dragon":{},"mood":{},"x":{x:.0},"y":{y:.0},"output":{}}}"#,
                    ipc::quote(self.dragons[den.kind].name()),
                    ipc::quote(mood.name()),
                    output.map_or("null".to_owned(), |name| ipc::quote(&name)),
                )
            })
            .collect();
        let battery = self.readings.battery;
        format!(
            r#"{{"dragons":[{}],"cpu":{},"memory":{},"temperature":{},"battery":{},"plugged":{}}}"#,
            dragons.join(","),
            number(self.readings.cpu),
            number(self.readings.memory),
            number(self.readings.temperature),
            number(battery.map(|b| b.level)),
            battery.map_or("null".to_owned(), |b| b.plugged.to_string()),
        )
    }

    fn serve(&mut self) {
        // out of the way while it borrows the rest of the app
        if let Some(server) = self.server.take() {
            server.serve(|command| self.obey(command));
            self.server = Some(server);
        }
    }

    /// Runs whatever is due and returns when to wake up next.
    fn tick(&mut self, qh: &QueueHandle<Self>) -> Instant {
        let now = Instant::now();
        if now >= self.next_sample {
            let mut readings = self.senses.read();
            // there's no telling how busy the CPU is until the second look
            readings.cpu = readings.cpu.or(self.readings.cpu);
            self.readings = readings;
            match readings.temperature {
                Some(degrees) if degrees < LUDICROUS => self.cooled = true,
                Some(degrees) if self.cooled => self.melt_down(degrees),
                _ => {}
            }
            let festive = season::snoggletog();
            for den in &mut self.dens {
                den.pet.celebrate(festive);
                let before = den.pet.mood();
                den.pet.feel(readings);
                if den.pet.mood() != before {
                    log::debug!("{readings:?}, now {:?}", den.pet.mood());
                    den.nudge();
                }
            }
            self.next_sample = now + Duration::from_millis(self.config.sample_interval);
        }

        let studio = Studio {
            config: &self.config,
            compositor: &self.compositor,
            shm: &self.shm,
            font: self.font.as_ref(),
            dragons: &self.dragons,
            readings: &self.readings,
        };
        self.dens
            .iter_mut()
            .filter_map(|den| den.tick(now, &studio, qh))
            .chain(self.ends)
            .fold(self.next_sample, Instant::min)
    }

    fn drag(&mut self, dx: f32, dy: f32) {
        let Some(grab) = &mut self.grab else { return };
        grab.moved = (grab.moved.0 + dx, grab.moved.1 + dy);
        let pet = &mut self.dens[grab.den].pet;
        let away = if self.config.corner.is_top() {
            1.0
        } else {
            -1.0
        };
        if grab.carrying {
            pet.carry(dx, dy * away);
        } else if grab.moved.0.hypot(grab.moved.1) >= DRAG {
            grab.carrying = true;
            pet.pick_up();
            pet.carry(grab.moved.0, grab.moved.1 * away);
        }
        self.dens[grab.den].nudge();
    }

    fn let_go(&mut self) {
        let Some(grab) = self.grab.take() else { return };
        let den = &mut self.dens[grab.den];
        // the pointer may have ended up elsewhere; if not, its next move says so
        den.pet.watch(None);
        if grab.carrying {
            den.pet.put_down();
        } else {
            den.pet.poke();
        }
        den.nudge();
    }

    fn scroll(&mut self, den: usize, scroll: &AxisScroll) {
        self.scrolled += if scroll.value120 != 0 {
            scroll.value120 as f64
        } else if scroll.discrete != 0 {
            scroll.discrete as f64 * SCROLL_STEP
        } else {
            scroll.absolute / SCROLL_PIXELS * SCROLL_STEP
        };
        if scroll.stop {
            self.scrolled = 0.0;
        }
        // one at a time, however hard the flick
        if self.scrolled.abs() >= SCROLL_STEP {
            self.change(den, self.scrolled.signum() as isize);
            self.scrolled = 0.0;
        }
    }
}

impl CompositorHandler for App {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        if let Some(den) = self.den_of(surface) {
            self.dens[den].set_buffer_scale(new_factor);
        }
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
        if let Some(den) = self.den_of(surface) {
            self.dens[den].frame_shown();
        }
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.settle(qh, output);
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        // turned round, or a new resolution
        let room = self.room(&output);
        for den in &mut self.dens {
            if den.home.as_ref().is_some_and(|home| home.output == output) && den.pet.room() != room
            {
                den.pet.set_room(room.0, room.1);
                den.nudge();
            }
        }
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        let mut homeless = false;
        for den in &mut self.dens {
            if den.home.as_ref().is_some_and(|home| home.output == output) {
                den.home = None;
                homeless = true;
            }
        }
        if homeless {
            log::info!("the output went away, looking for another");
            self.grab = None;
            let others: Vec<_> = self
                .output_state
                .outputs()
                .filter(|o| *o != output)
                .collect();
            for other in others {
                self.settle(qh, other);
            }
        }
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, layer: &LayerSurface) {
        if let Some(den) = self.den_of(layer.wl_surface()) {
            log::info!("the compositor closed a dragon's surface");
            self.dens[den].home = None;
            self.grab = None;
        }
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        layer: &LayerSurface,
        _configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        if let Some(den) = self.den_of(layer.wl_surface()) {
            self.dens[den].configured();
        }
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.pointer.is_none() {
            match self.seat_state.get_pointer(qh, &seat) {
                Ok(pointer) => {
                    self.relative_pointer = self
                        .relative_pointer_state
                        .get_relative_pointer(&pointer, qh)
                        .inspect_err(|_| log::info!("no relative pointer, carrying may wobble"))
                        .ok();
                    self.pointer = Some(pointer);
                }
                Err(err) => log::error!("failed to acquire pointer: {err}"),
            }
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer
            && let Some(pointer) = self.pointer.take()
        {
            if let Some(relative) = self.relative_pointer.take() {
                relative.destroy();
            }
            pointer.release();
            self.let_go();
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for App {
    fn pointer_frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            // while he's held, everything is about him, wherever the pointer gets to
            if self.grab.is_some() {
                match event.kind {
                    PointerEventKind::Release {
                        button: BTN_LEFT, ..
                    } => self.let_go(),
                    // his surface moves with the pointer, so where it is on it is how far
                    // he has yet to go
                    PointerEventKind::Motion { .. } if self.relative_pointer.is_none() => {
                        if let Some(grab) = &self.grab {
                            let (at, done) = (
                                grab.at,
                                if grab.carrying {
                                    (0.0, 0.0)
                                } else {
                                    grab.moved
                                },
                            );
                            self.drag(
                                (event.position.0 - at.0) as f32 - done.0,
                                (event.position.1 - at.1) as f32 - done.1,
                            );
                        }
                    }
                    _ => {}
                }
                continue;
            }

            let Some(i) = self.den_of(&event.surface) else {
                continue;
            };
            match &event.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                    let den = &self.dens[i];
                    let pointer =
                        den.from_head(event.position, &*self.dragons[den.kind], &self.config);
                    self.dens[i].pet.watch(Some(pointer));
                }
                PointerEventKind::Leave { .. } => {
                    self.dens[i].pet.watch(None);
                    self.scrolled = 0.0;
                }
                PointerEventKind::Press { button, .. } => match *button {
                    BTN_LEFT => {
                        self.grab = Some(Grab {
                            den: i,
                            at: event.position,
                            moved: (0.0, 0.0),
                            carrying: false,
                        });
                    }
                    BTN_RIGHT => self.dens[i].toggle_meters(),
                    BTN_MIDDLE => self.dens[i].pet.feed(),
                    _ => {}
                },
                PointerEventKind::Release { .. } => {}
                PointerEventKind::Axis { vertical, .. } => self.scroll(i, vertical),
            }
            self.dens[i].nudge();
        }
    }
}

impl RelativePointerHandler for App {
    fn relative_pointer_motion(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _relative_pointer: &ZwpRelativePointerV1,
        _pointer: &wl_pointer::WlPointer,
        event: RelativeMotionEvent,
    ) {
        self.drag(event.delta.0 as f32, event.delta.1 as f32);
    }
}

impl BackgroundEffectHandler for App {
    fn background_effect_state(&mut self) -> &mut BackgroundEffectState {
        &mut self.background_effect
    }

    fn update_capabilities(&mut self) {}
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

delegate_registry!(App);
delegate_dispatch2!(App);

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    registry_handlers![OutputState, SeatState];
}

/// Waits for wayland events or a `toothless msg` until `deadline`, then deals with
/// whatever arrived.
fn wait(event_queue: &mut EventQueue<App>, app: &mut App, deadline: Instant) -> Result<()> {
    event_queue.flush().context("wayland flush failed")?;

    if let Some(guard) = event_queue.prepare_read() {
        let timeout = deadline.saturating_duration_since(Instant::now());
        // round up, so a deadline less than a millisecond away doesn't spin
        let millis = timeout.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32;
        let listen = |fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let mut fds = [
            listen(guard.connection_fd().as_raw_fd()),
            // poll skips a negative fd
            listen(app.server.as_ref().map_or(-1, |s| s.listener().as_raw_fd())),
        ];
        // SAFETY: an array of valid pollfds, with the guard and the server keeping theirs open
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, millis) };
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.kind() != io::ErrorKind::Interrupted {
                return Err(err).context("poll failed");
            }
        } else if fds[0].revents != 0 {
            match guard.read() {
                Ok(_) => {}
                Err(WaylandError::Io(err)) if err.kind() == io::ErrorKind::WouldBlock => {}
                Err(err) => return Err(err).context("reading wayland events failed"),
            }
        }
    }

    event_queue
        .dispatch_pending(app)
        .context("wayland dispatch failed")?;
    app.serve();
    Ok(())
}

pub fn run(config: Config) -> Result<()> {
    let conn = Connection::connect_to_env()
        .context("could not connect to a wayland compositor, is WAYLAND_DISPLAY set?")?;

    let (globals, mut event_queue) =
        registry_queue_init(&conn).context("failed to enumerate wayland globals")?;
    let qh = event_queue.handle();

    let mut app = App::new(&globals, &qh, config)?;

    event_queue
        .roundtrip(&mut app)
        .context("initial roundtrip failed")?;

    if app.dens.iter().all(|den| den.home.is_none()) {
        match &app.config.output {
            Some(name) => log::info!("waiting for output {name}"),
            None => log::warn!("no outputs yet, waiting for one to appear"),
        }
    }

    loop {
        if app.ends.is_some_and(|ends| Instant::now() >= ends) {
            return Ok(());
        }
        let deadline = app.tick(&qh);
        wait(&mut event_queue, &mut app, deadline)?;
    }
}

use std::time::{Duration, Instant};

use smithay_client_toolkit::{
    compositor::{CompositorState, FrameCallbackData, Region},
    reexports::protocols::ext::background_effect::v1::client::ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1,
    shell::{WaylandSurface, wlr_layer::LayerSurface},
    shm::{
        Shm,
        slot::{Buffer, SlotPool},
    },
};
use tiny_skia::Pixmap;
use wayland_client::{
    QueueHandle,
    protocol::{wl_output, wl_shm, wl_surface},
};

use crate::app::App;
use crate::bubble::{self, Words};
use crate::config::Config;
use crate::dragon::{self, Dragon};
use crate::paint::{self, Painter};
use crate::pet::Pet;
use crate::sense::Readings;
use crate::sprite::BYTES_PER_PIXEL;
use crate::text::Font;

/// How long the meters stay up.
const METERS_TIME: Duration = Duration::from_secs(5);
/// How long something said stays up, and how much longer for each letter of it.
const SAID_TIME: Duration = Duration::from_secs(4);
const READING_TIME: Duration = Duration::from_millis(60);

/// What drawing needs from the rest of the app.
pub struct Studio<'a> {
    pub config: &'a Config,
    pub compositor: &'a CompositorState,
    pub shm: &'a Shm,
    pub font: Option<&'a Font>,
    pub dragons: &'a [Box<dyn Dragon>],
    pub readings: &'a Readings,
}

enum Speech {
    Meters,
    Said(String),
}

/// A dragon, and the layer surface it lives on while there's an output for it.
pub struct Den {
    /// Which of the dragons it is.
    pub kind: usize,
    pub pet: Pet,
    pub home: Option<Home>,
    speech: Option<(Speech, Instant)>,
    stepped: Instant,
    next_draw: Instant,
}

pub struct Home {
    pub output: wl_output::WlOutput,
    pub layer: LayerSurface,
    blur: Option<ExtBackgroundEffectSurfaceV1>,
    configured: bool,
    buffer_scale: i32,
    /// Waiting for the compositor to want another frame. It stops asking for them while
    /// he's out of sight, and he stops moving.
    frame_pending: bool,
    pool: Option<SlotPool>,
    buffer: Option<Buffer>,
    blurred: Option<bubble::Area>,
    /// The margins last asked for, along the edge and away from it.
    margins: Option<(i32, i32)>,
    curled: Option<bool>,
}

/// Design units to a logical pixel; the old sprite was 4 units to a cell.
pub fn unit(config: &Config) -> f32 {
    config.scale as f32 / 4.0
}

/// The size of a dragon's surface in logical pixels.
pub fn size(config: &Config) -> (u32, u32) {
    let unit = unit(config);
    (
        (paint::WIDTH * unit) as u32,
        ((paint::HEIGHT + bubble::HEIGHT) * unit) as u32,
    )
}

impl Home {
    pub fn new(
        output: wl_output::WlOutput,
        layer: LayerSurface,
        blur: Option<ExtBackgroundEffectSurfaceV1>,
    ) -> Self {
        Self {
            output,
            layer,
            blur,
            configured: false,
            buffer_scale: 1,
            frame_pending: false,
            pool: None,
            buffer: None,
            blurred: None,
            margins: None,
            curled: None,
        }
    }

    /// Moves the surface to where he is. Takes effect with the next commit.
    fn follow(&mut self, pet: &Pet, config: &Config) {
        let (x, y) = pet.position();
        let along = if config.corner.is_right() {
            pet.room().0 - x
        } else {
            x
        };
        let margins = (
            config.horizontal_margin() + along.round() as i32,
            config.vertical_margin() + y.round() as i32,
        );
        if self.margins == Some(margins) {
            return;
        }
        self.margins = Some(margins);
        let (along, away) = margins;
        let (top, bottom) = if config.corner.is_top() {
            (away, 0)
        } else {
            (0, away)
        };
        let (left, right) = if config.corner.is_right() {
            (0, along)
        } else {
            (along, 0)
        };
        self.layer.set_margin(top, right, bottom, left);
    }

    /// Takes clicks only where he is, so the rest of the desktop keeps its own.
    fn take_clicks(&mut self, curled: bool, compositor: &CompositorState, config: &Config) {
        if self.curled == Some(curled) {
            return;
        }
        let region = match Region::new(compositor) {
            Ok(region) => region,
            Err(err) => {
                log::error!("failed to create an input region: {err}");
                return;
            }
        };
        let unit = unit(config);
        let frame_top = if config.corner.is_top() {
            0.0
        } else {
            bubble::HEIGHT
        };
        // asleep he only takes up the bottom of his frame
        let headroom = if curled { 60.0 } else { 6.0 };
        let px = |v: f32| (v * unit) as i32;
        region.add(
            px(8.0),
            px(frame_top + headroom),
            px(paint::WIDTH - 16.0),
            px(paint::HEIGHT - headroom),
        );
        self.layer
            .wl_surface()
            .set_input_region(Some(region.wl_region()));
        self.curled = Some(curled);
    }

    fn set_blur(
        &mut self,
        area: Option<bubble::Area>,
        compositor: &CompositorState,
        config: &Config,
    ) {
        let Some(effect) = &self.blur else { return };
        if self.blurred == area {
            return;
        }
        match area {
            None => effect.set_blur_region(None),
            Some((x, y, width, height)) => {
                let region = match Region::new(compositor) {
                    Ok(region) => region,
                    Err(err) => {
                        log::error!("failed to create a blur region: {err}");
                        return;
                    }
                };
                let unit = unit(config);
                let strip_top = if config.corner.is_top() {
                    paint::HEIGHT
                } else {
                    0.0
                };
                let px = |v: f32| (v * unit).round() as i32;
                region.add(px(x), px(strip_top + y), px(width), px(height));
                effect.set_blur_region(Some(region.wl_region()));
            }
        }
        self.blurred = area;
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        if let Some(effect) = &self.blur {
            effect.destroy();
        }
    }
}

impl Den {
    pub fn new(kind: usize, pet: Pet) -> Self {
        let now = Instant::now();
        Self {
            kind,
            pet,
            home: None,
            speech: None,
            stepped: now,
            next_draw: now,
        }
    }

    pub fn owns(&self, surface: &wl_surface::WlSurface) -> bool {
        self.home
            .as_ref()
            .is_some_and(|home| home.layer.wl_surface() == surface)
    }

    /// Draws at the next chance, because something changed.
    pub fn nudge(&mut self) {
        self.next_draw = Instant::now();
    }

    /// The compositor is ready for him. Some say so again to every surface each time any
    /// of them moves, and his size never changes, so only the first is worth drawing for.
    pub fn configured(&mut self) {
        if let Some(home) = &mut self.home
            && !home.configured
        {
            home.configured = true;
            self.nudge();
        }
    }

    pub fn frame_shown(&mut self) {
        if let Some(home) = &mut self.home {
            home.frame_pending = false;
        }
    }

    pub fn set_buffer_scale(&mut self, scale: i32) {
        if let Some(home) = &mut self.home {
            home.buffer_scale = scale.max(1);
        }
        self.nudge();
    }

    pub fn say(&mut self, text: String) {
        let time = SAID_TIME + READING_TIME * text.chars().count().min(200) as u32;
        self.speech = Some((Speech::Said(text), Instant::now() + time));
        self.nudge();
    }

    /// Shows the meters, or puts away whatever is up.
    pub fn toggle_meters(&mut self) {
        self.speech = match self.speech {
            Some(_) => None,
            None => Some((Speech::Meters, Instant::now() + METERS_TIME)),
        };
        self.nudge();
    }

    /// Where the pointer is from his head in design units, given where it is on his surface.
    pub fn from_head(
        &self,
        position: (f64, f64),
        dragon: &dyn Dragon,
        config: &Config,
    ) -> (f32, f32) {
        let unit = unit(config);
        let frame_top = if config.corner.is_top() {
            0.0
        } else {
            bubble::HEIGHT
        };
        let (x, y) = (
            position.0 as f32 / unit,
            position.1 as f32 / unit - frame_top,
        );
        let head = dragon.head(&self.pet.pose());
        if self.pet.faces_left() {
            (paint::WIDTH - x - head.0, y - head.1)
        } else {
            (x - head.0, y - head.1)
        }
    }

    /// Moves and redraws him if it's time to. Returns when to look again, or None when
    /// there's nothing to wake up for until the compositor has something to say.
    pub fn tick(
        &mut self,
        now: Instant,
        studio: &Studio,
        qh: &QueueHandle<App>,
    ) -> Option<Instant> {
        if self.speech.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.speech = None;
            self.next_draw = now;
        }
        let home = self.home.as_ref()?;
        if !home.configured || home.frame_pending {
            return None;
        }
        if now >= self.next_draw {
            self.pet.step((now - self.stepped).as_secs_f32());
            self.stepped = now;
            self.draw(studio, qh);
            self.next_draw = now + self.pet.hold();
        }
        let next = self.next_draw;
        Some(match &self.speech {
            Some((_, until)) => next.min(*until),
            None => next,
        })
    }

    fn draw(&mut self, studio: &Studio, qh: &QueueHandle<App>) {
        let config = studio.config;
        let Some(home) = &mut self.home else { return };

        let pixels = unit(config) * home.buffer_scale as f32;
        let (width, height) = size(config);
        let scale = home.buffer_scale as u32;
        let (width, height) = (width * scale, height * scale);
        let stride = width as usize * BYTES_PER_PIXEL;
        let frame_height = (paint::HEIGHT * pixels) as u32;
        let strip_height = height - frame_height;

        let pool = match &mut home.pool {
            Some(pool) => pool,
            None => match SlotPool::new(stride * height as usize * 2, studio.shm) {
                Ok(pool) => home.pool.insert(pool),
                Err(err) => {
                    log::error!("failed to create an shm pool: {err}");
                    return;
                }
            },
        };
        // reuse the last buffer once the compositor has let go of it and it is still the right size
        let reusable = home
            .buffer
            .take()
            .filter(|b| b.height() == height as i32 && b.stride() == stride as i32)
            .filter(|b| pool.canvas(b).is_some());
        let buffer = match reusable {
            Some(buffer) => buffer,
            None => match pool.create_buffer(
                width as i32,
                height as i32,
                stride as i32,
                wl_shm::Format::Argb8888,
            ) {
                Ok((buffer, _)) => buffer,
                Err(err) => {
                    log::error!("failed to create a buffer: {err}");
                    return;
                }
            },
        };
        let Some(canvas) = pool.canvas(&buffer) else {
            return;
        };

        let below = config.corner.is_top();
        let rows_above = if below { frame_height } else { strip_height };
        let (above, beneath) = canvas.split_at_mut(rows_above as usize * stride);
        let (frame, strip) = if below {
            (above, beneath)
        } else {
            (beneath, above)
        };

        let pose = self.pet.pose();
        let mirrored = self.pet.faces_left();
        let Some(mut pixmap) = Pixmap::new(width, frame_height) else {
            return;
        };
        dragon::draw(
            &*studio.dragons[self.kind],
            &mut Painter::new(&mut pixmap, pixels, mirrored),
            &pose,
            &config.colors,
        );
        paint::to_argb8888(pixmap.data(), frame);

        let words = self.speech.as_ref().map(|(speech, _)| match speech {
            Speech::Said(text) => Words::Said(text.clone()),
            Speech::Meters => bubble::meters(studio.readings, &config.limits()),
        });
        let panel = match (words, studio.font, Pixmap::new(width, strip_height)) {
            (Some(words), Some(font), Some(mut pixmap)) => {
                bubble::draw(
                    &mut Painter::new(&mut pixmap, pixels, false),
                    &words,
                    font,
                    &config.colors,
                    config.opacity,
                    below,
                    mirrored,
                );
                paint::to_argb8888(pixmap.data(), strip);
                Some(bubble::panel(&words, font, below))
            }
            _ => {
                strip.fill(0);
                None
            }
        };

        home.set_blur(panel, studio.compositor, config);
        home.take_clicks(pose.curl > 0.9, studio.compositor, config);
        home.follow(&self.pet, config);

        let surface = home.layer.wl_surface();
        surface.set_buffer_scale(home.buffer_scale);
        surface.damage_buffer(0, 0, width as i32, height as i32);
        if let Err(err) = buffer.attach_to(surface) {
            log::error!("failed to attach buffer: {err}");
            return;
        }
        surface.frame(qh, FrameCallbackData(surface.clone()));
        home.frame_pending = true;
        home.layer.commit();
        home.buffer = Some(buffer);
    }
}

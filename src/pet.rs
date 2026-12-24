use std::time::Duration;

use crate::rig::Pose;
use crate::sense::Readings;
use crate::spring::Spring;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Asleep,
    Awake,
    Excited,
    Charging,
    /// Memory is running out.
    Stuffed,
    /// The battery is running out.
    Drained,
    Hot,
}

impl Mood {
    pub fn name(self) -> &'static str {
        match self {
            Mood::Asleep => "asleep",
            Mood::Awake => "awake",
            Mood::Excited => "excited",
            Mood::Charging => "charging",
            Mood::Stuffed => "stuffed",
            Mood::Drained => "drained",
            Mood::Hot => "hot",
        }
    }
}

/// Where each mood starts.
#[derive(Debug, Clone, Copy)]
pub struct Thresholds {
    /// CPU percentages at which he wakes up, gets excited and starts his heavy-load display.
    pub awake: f32,
    pub excited: f32,
    pub charging: f32,
    /// Degrees Celsius.
    pub hot: f32,
    /// Percent left, on battery power.
    pub battery_low: f32,
    /// Percent of memory in use.
    pub memory_high: f32,
}

/// Percent of the time something is stuck waiting on memory, past which it is short
/// however much claims to be free.
const PRESSURE_HIGH: f32 = 10.0;
/// How far back past its threshold a reading has to go before its mood lifts, so that
/// one hovering on the line doesn't flicker.
const RELIEF: f32 = 4.0;

impl Thresholds {
    /// The CPU's mood on its own.
    fn effort(&self, cpu: f32, now: Mood) -> Mood {
        // as with the other readings, it takes less to stay in a mood than to get there
        let past = |limit: f32, at_least: &[Mood]| {
            let relief = if at_least.contains(&now) {
                RELIEF.min(limit * 0.4)
            } else {
                0.0
            };
            cpu >= limit - relief
        };
        if past(self.charging, &[Mood::Charging]) {
            Mood::Charging
        } else if past(self.excited, &[Mood::Excited, Mood::Charging]) {
            Mood::Excited
        } else if past(self.awake, &[Mood::Awake, Mood::Excited, Mood::Charging]) {
            Mood::Awake
        } else {
            Mood::Asleep
        }
    }

    /// Heat outranks a low battery, which outranks memory, which outranks the CPU.
    pub fn mood(&self, readings: &Readings, now: Mood) -> Mood {
        let relief = |mood: Mood| if now == mood { RELIEF } else { 0.0 };
        let hot = readings
            .temperature
            .is_some_and(|t| t >= self.hot - relief(Mood::Hot));
        let drained = readings
            .battery
            .is_some_and(|b| !b.plugged && b.level <= self.battery_low + relief(Mood::Drained));
        let stuffed = readings
            .memory
            .is_some_and(|m| m >= self.memory_high - relief(Mood::Stuffed))
            || readings
                .pressure
                .is_some_and(|p| p >= PRESSURE_HIGH - relief(Mood::Stuffed));
        if hot {
            Mood::Hot
        } else if drained {
            Mood::Drained
        } else if stuffed {
            Mood::Stuffed
        } else {
            self.effort(readings.cpu.unwrap_or(0.0), now)
        }
    }
}

/// Somewhere along the edge of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Left,
    Centre,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Doing {
    Resting,
    Walking {
        to: f32,
        /// Backwards, with style.
        moonwalk: bool,
    },
    Flying {
        from: f32,
        to: f32,
        peak: f32,
        t: f32,
    },
    Carried,
    /// Let go of in mid-air, gliding down.
    Gliding,
}

const WALK: f32 = 46.0;
const TRUDGE: f32 = 20.0;
const MOONWALK: f32 = 38.0;
/// How many of his wanders turn out to be a moonwalk: with one every half a minute or
/// so, about two an hour if he's up the whole time.
const MOONWALK_ODDS: f32 = 1.0 / 60.0;
const FLY: f32 = 210.0;
const GLIDE: f32 = 190.0;
/// Trips shorter than this aren't worth taking off for.
const SHORT: f32 = 260.0;
const JOY: f32 = 2.2;
const TWIRL: f32 = 0.9;
const SNACK: f32 = 0.7;
const DIZZY: f32 = 4.5;
/// Pats he can take in quick succession; he gets over one a second.
const PATIENCE: f32 = 6.0;
/// Seconds from getting ludicrously hot to being a heap of ash.
pub const MELTDOWN: f32 = 6.0;
/// How long he stays up after being told to wake, or to go somewhere.
const ROUSED: f32 = 60.0;
/// How long he stays up once the CPU has woken him, so a blip doesn't have him
/// bobbing up and down.
const STIRRED: f32 = 12.0;

// flapping speeds up from the slow end at the excited threshold to the fast end at
// the charging one, in beats a second
const FLAP_SLOW: f32 = 1.6;
const FLAP_FAST: f32 = 4.2;

/// Everything about a pose that eases rather than snapping.
struct Muscles {
    curl: Spring,
    wings: Spring,
    flight: Spring,
    mouth: Spring,
    joy: Spring,
    droop: Spring,
    heat: Spring,
    puff: Spring,
    power: Spring,
    lids: Spring,
    look_x: Spring,
    look_y: Spring,
    stride: Spring,
    hop: Spring,
    moonwalk: Spring,
    dizzy: Spring,
}

impl Muscles {
    fn new() -> Self {
        // the desktop's own spring is damping 0.92, stiffness 900; a body is softer
        let soft = |value| Spring::new(value, 0.92, 60.0);
        Self {
            curl: soft(1.0),
            wings: Spring::new(0.0, 0.8, 420.0),
            flight: soft(0.0),
            mouth: Spring::new(0.0, 0.92, 900.0),
            joy: Spring::new(0.0, 0.92, 200.0),
            droop: soft(0.0),
            heat: soft(0.0),
            puff: Spring::new(0.0, 0.6, 60.0),
            power: soft(0.0),
            lids: Spring::new(0.0, 1.0, 2400.0),
            look_x: Spring::new(0.0, 0.92, 220.0),
            look_y: Spring::new(0.0, 0.92, 220.0),
            stride: Spring::new(0.0, 0.92, 200.0),
            hop: Spring::new(0.0, 0.42, 260.0),
            moonwalk: Spring::new(0.0, 0.92, 200.0),
            dizzy: soft(0.0),
        }
    }

    fn all(&mut self) -> [&mut Spring; 16] {
        [
            &mut self.curl,
            &mut self.wings,
            &mut self.flight,
            &mut self.mouth,
            &mut self.joy,
            &mut self.droop,
            &mut self.heat,
            &mut self.puff,
            &mut self.power,
            &mut self.lids,
            &mut self.look_x,
            &mut self.look_y,
            &mut self.stride,
            &mut self.hop,
            &mut self.moonwalk,
            &mut self.dizzy,
        ]
    }
}

pub struct Pet {
    thresholds: Thresholds,
    roams: bool,
    readings: Readings,
    mood: Mood,
    doing: Doing,
    muscles: Muscles,

    /// Pixels from the left end of his stretch of the edge, and off the edge.
    x: f32,
    y: f32,
    /// How far he can go along the edge and away from it.
    room: (f32, f32),
    faces_left: bool,

    time: f32,
    gait: f32,
    beat: f32,
    /// Counting down, in seconds.
    joy: f32,
    twirl: f32,
    snack: f32,
    chew: f32,
    roused: f32,
    dizzy: f32,
    /// Pats he hasn't got over yet.
    fuss: f32,
    /// How long he's been melting down, if he is.
    melting: Option<f32>,
    festive: bool,
    blink_in: f32,
    glance_in: f32,
    wander_in: f32,
    /// Told to sleep, until something wakes him.
    put_to_bed: bool,
    /// Where the pointer is from his head, while it's over him.
    watching: Option<(f32, f32)>,
    glance: (f32, f32),
    seed: u32,
}

impl Pet {
    pub fn new(thresholds: Thresholds, roams: bool, seed: u32) -> Self {
        let mut pet = Self {
            thresholds,
            roams,
            readings: Readings::default(),
            mood: Mood::Asleep,
            doing: Doing::Resting,
            muscles: Muscles::new(),
            x: 0.0,
            y: 0.0,
            room: (0.0, 0.0),
            faces_left: false,
            time: 0.0,
            gait: 0.0,
            beat: 0.0,
            joy: 0.0,
            twirl: 0.0,
            snack: 0.0,
            chew: 0.0,
            roused: 0.0,
            dizzy: 0.0,
            fuss: 0.0,
            melting: None,
            festive: false,
            blink_in: 3.0,
            glance_in: 2.0,
            wander_in: 0.0,
            put_to_bed: false,
            watching: None,
            glance: (0.0, 0.0),
            seed: seed | 1,
        };
        pet.wander_in = pet.between(8.0, 25.0);
        pet
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// Pixels along the edge from its left end, and off it.
    pub fn position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    /// How far he can go along the edge and away from it.
    pub fn room(&self) -> (f32, f32) {
        self.room
    }

    pub fn faces_left(&self) -> bool {
        self.faces_left
    }

    /// Puts him down somewhere, facing the way he should.
    pub fn place(&mut self, x: f32, faces_left: bool) {
        self.x = x.clamp(0.0, self.room.0);
        self.faces_left = faces_left;
    }

    /// How far he can go along the edge and away from it.
    pub fn set_room(&mut self, along: f32, away: f32) {
        self.room = (along.max(0.0), away.max(0.0));
        self.x = self.x.min(self.room.0);
        self.y = self.y.min(self.room.1);
        // wherever he was off to may not exist any more
        if matches!(self.doing, Doing::Walking { .. } | Doing::Flying { .. }) {
            self.doing = Doing::Gliding;
        }
    }

    pub fn feel(&mut self, readings: Readings) {
        let plugged = |r: &Readings| r.battery.map(|b| b.plugged);
        if plugged(&self.readings) == Some(false) && plugged(&readings) == Some(true) {
            self.cheer();
        }
        self.readings = readings;
        let mood = self.thresholds.mood(&readings, self.mood);
        if self.mood == Mood::Asleep && mood != Mood::Asleep {
            self.roused = self.roused.max(STIRRED);
        }
        self.mood = mood;
    }

    /// Whether it's Snoggletog.
    pub fn celebrate(&mut self, festive: bool) {
        self.festive = festive;
    }

    /// A pat: he hops and beams for a couple of seconds, whatever his mood. Too many at
    /// once make his head spin.
    pub fn poke(&mut self) {
        self.put_to_bed = false;
        self.fuss += 1.0;
        if self.fuss > PATIENCE {
            self.fuss = 0.0;
            self.dizzy = DIZZY;
            self.joy = 0.0;
            self.roused = self.roused.max(DIZZY + 1.0);
        }
        if self.dizzy > 0.0 {
            self.muscles.hop.kick(60.0);
        } else {
            self.cheer();
        }
    }

    /// Slides off backwards towards wherever there's more room, and finishes with a twirl.
    pub fn moonwalk(&mut self) {
        if self.melting.is_some() {
            return;
        }
        self.wake();
        // he can't do it in mid-air
        if !matches!(self.doing, Doing::Resting | Doing::Walking { .. }) {
            return;
        }
        let distance = self.between(140.0, 240.0);
        let right = self.x < self.room.0 / 2.0;
        let to = if right {
            self.x + distance
        } else {
            self.x - distance
        }
        .clamp(0.0, self.room.0);
        self.faces_left = right;
        self.doing = Doing::Walking { to, moonwalk: true };
    }

    /// Far too hot: he shakes, glows and goes up in smoke over the next `MELTDOWN` seconds.
    pub fn melt_down(&mut self) {
        if self.melting.is_some() {
            return;
        }
        self.wake();
        self.melting = Some(0.0);
        (self.joy, self.twirl, self.dizzy) = (0.0, 0.0, 0.0);
        self.doing = match self.doing {
            Doing::Walking { .. } => Doing::Resting,
            Doing::Flying { .. } => Doing::Gliding,
            other => other,
        };
    }

    fn cheer(&mut self) {
        self.joy = JOY;
        self.muscles.hop.kick(120.0);
    }

    pub fn trick(&mut self) {
        self.poke();
        self.twirl = TWIRL;
        self.muscles.hop.kick(90.0);
    }

    pub fn feed(&mut self) {
        self.put_to_bed = false;
        self.roused = self.roused.max(4.0);
        self.snack = SNACK;
    }

    pub fn sleep(&mut self) {
        self.put_to_bed = true;
        self.roused = 0.0;
        self.joy = 0.0;
        if self.doing != Doing::Carried {
            self.doing = Doing::Gliding;
        }
    }

    pub fn wake(&mut self) {
        self.put_to_bed = false;
        self.roused = ROUSED;
    }

    pub fn go(&mut self, place: Place) {
        self.wake();
        let to = match place {
            Place::Left => 0.0,
            Place::Centre => self.room.0 / 2.0,
            Place::Right => self.room.0,
        };
        self.set_off(to);
    }

    /// Where the pointer is from his head in design units, x positive ahead of him, or
    /// None once it has left.
    pub fn watch(&mut self, pointer: Option<(f32, f32)>) {
        self.watching = pointer;
    }

    pub fn pick_up(&mut self) {
        self.put_to_bed = false;
        self.doing = Doing::Carried;
    }

    /// Moves him by hand, `dy` positive away from the edge.
    pub fn carry(&mut self, dx: f32, dy: f32) {
        if self.doing == Doing::Carried {
            self.x = (self.x + dx).clamp(0.0, self.room.0);
            self.y = (self.y + dy).clamp(0.0, self.room.1);
            if dx.abs() > 1.5 {
                self.faces_left = dx < 0.0;
            }
        }
    }

    pub fn put_down(&mut self) {
        if self.doing == Doing::Carried {
            self.doing = Doing::Gliding;
        }
    }

    fn sleepy(&self) -> bool {
        self.melting.is_none()
            && (self.put_to_bed || (self.mood == Mood::Asleep && self.roused <= 0.0))
    }

    /// Whether he's asleep, which being told to can do whatever his mood.
    pub fn asleep(&self) -> bool {
        self.sleepy() && self.joy <= 0.0 && self.doing == Doing::Resting
    }

    /// Whether he's moving enough to need a smooth frame rate, rather than a few a second.
    pub fn lively(&self) -> bool {
        self.doing != Doing::Resting
            || self.joy > 0.0
            || self.twirl > 0.0
            || self.snack > 0.0
            || self.chew > 0.0
            || self.dizzy > 0.0
            || self.melting.is_some()
            || matches!(self.mood, Mood::Excited | Mood::Charging | Mood::Hot) && !self.asleep()
            || !self.muscles.curl.settled()
            || !self.muscles.hop.settled()
            || !self.muscles.look_x.settled()
            || !self.muscles.look_y.settled()
            || !self.muscles.lids.settled()
    }

    /// How long the frame he's on can stay up. Drawing is nearly all he costs, so he
    /// only gets every frame while he's quick; a walk is under two pixels to a slow one.
    pub fn hold(&self) -> Duration {
        let airborne = !matches!(self.doing, Doing::Resting | Doing::Walking { .. });
        let quick = airborne || self.twirl > 0.0 || self.snack > 0.0 || self.melting.is_some();
        Duration::from_millis(if quick {
            16
        } else if self.lively() {
            33
        } else if self.asleep() {
            250
        } else {
            125
        })
    }

    fn set_off(&mut self, to: f32) {
        let to = to.clamp(0.0, self.room.0);
        let distance = (to - self.x).abs();
        if distance < 4.0 || self.melting.is_some() {
            return;
        }
        self.faces_left = to < self.x;
        let grounded = matches!(self.mood, Mood::Drained | Mood::Stuffed | Mood::Hot);
        self.doing = if distance < SHORT || grounded || self.room.1 < 40.0 {
            Doing::Walking {
                to,
                moonwalk: false,
            }
        } else {
            let peak = (distance * 0.22).clamp(50.0, 220.0).min(self.room.1);
            Doing::Flying {
                from: self.x,
                to,
                peak,
                t: 0.0,
            }
        };
    }

    fn wander(&mut self, seconds: f32) {
        self.wander_in -= seconds;
        if self.wander_in > 0.0 || self.doing != Doing::Resting {
            return;
        }
        self.wander_in = self.between(14.0, 50.0);
        // not while he's asleep, being fussed over, or busy with a mood
        let up_to_it = matches!(self.mood, Mood::Awake | Mood::Excited | Mood::Drained);
        if !self.roams || !up_to_it || self.sleepy() || self.joy > 0.0 || self.watching.is_some() {
            return;
        }
        if self.mood != Mood::Drained && self.between(0.0, 1.0) < MOONWALK_ODDS {
            self.moonwalk();
            return;
        }
        let far = self.between(0.0, 1.0) < 0.35 && self.mood != Mood::Drained;
        let to = if far {
            self.between(0.0, self.room.0)
        } else {
            let step = self.between(60.0, 220.0);
            // turn round rather than walk into the end
            let left = self.between(0.0, 1.0) < 0.5;
            let blocked = if left {
                self.x < step
            } else {
                self.x + step > self.room.0
            };
            if left != blocked {
                self.x - step
            } else {
                self.x + step
            }
        };
        self.set_off(to);
    }

    fn travel(&mut self, seconds: f32) {
        match self.doing {
            Doing::Resting | Doing::Carried => {}
            Doing::Walking { to, moonwalk } => {
                let slow = matches!(self.mood, Mood::Drained | Mood::Stuffed);
                let speed = match moonwalk {
                    true => MOONWALK,
                    false if slow => TRUDGE,
                    false => WALK,
                };
                self.gait += seconds * speed / 34.0;
                let step = speed * seconds;
                if (to - self.x).abs() <= step {
                    self.x = to;
                    self.doing = Doing::Resting;
                    if moonwalk {
                        self.twirl = TWIRL;
                        self.cheer();
                    }
                } else {
                    self.x += step.copysign(to - self.x);
                }
            }
            Doing::Flying { from, to, peak, t } => {
                let t = t + seconds * FLY / (to - from).abs().max(SHORT);
                if t >= 1.0 {
                    (self.x, self.y) = (to, 0.0);
                    self.land();
                } else {
                    let eased = t * t * (3.0 - 2.0 * t);
                    self.x = from + (to - from) * eased;
                    self.y = (peak * (t * std::f32::consts::PI).sin()).min(self.room.1);
                    self.doing = Doing::Flying { from, to, peak, t };
                }
            }
            Doing::Gliding => {
                self.y -= GLIDE * seconds;
                if self.y <= 0.0 {
                    self.land();
                }
            }
        }
    }

    fn land(&mut self) {
        self.y = 0.0;
        self.doing = Doing::Resting;
        self.muscles.hop.kick(40.0);
        self.wander_in = self.wander_in.max(6.0);
    }

    fn look_about(&mut self, seconds: f32) {
        self.glance_in -= seconds;
        if self.glance_in <= 0.0 {
            self.glance_in = self.between(1.5, 6.0);
            // mostly straight ahead, sometimes at something
            self.glance = if self.between(0.0, 1.0) < 0.45 {
                (0.0, 0.0)
            } else {
                (self.between(-0.6, 1.0), self.between(-0.9, 0.5))
            };
        }
        let look = match self.watching {
            _ if self.sleepy() => (0.0, 0.0),
            _ if self.dizzy > 0.0 => {
                let (sin, cos) = (self.time * 8.0).sin_cos();
                (cos, sin)
            }
            Some((x, y)) => (x / 45.0, y / 45.0),
            None => self.glance,
        };
        self.muscles.look_x.target = look.0.clamp(-1.0, 1.0);
        self.muscles.look_y.target = look.1.clamp(-1.0, 1.0);

        self.blink_in -= seconds;
        if self.blink_in < -0.12 {
            self.blink_in = self.between(2.5, 6.0);
        }
        self.muscles.lids.target = if self.blink_in < 0.0 { 1.0 } else { 0.0 };
    }

    fn flap(&mut self, seconds: f32) {
        let airborne = matches!(
            self.doing,
            Doing::Flying { .. } | Doing::Carried | Doing::Gliding
        );
        let resting = self.sleepy() && self.joy <= 0.0;
        let (rate, reach) = match self.doing {
            // held out to glide
            Doing::Gliding => (0.0, 0.45),
            Doing::Flying { .. } | Doing::Carried => (3.2, 1.0),
            _ if resting => (0.0, 0.0),
            _ => match self.mood {
                Mood::Excited => (self.flap_rate(), 0.75),
                Mood::Charging => (1.2, 0.25),
                // fanning itself
                Mood::Hot => (2.4, 0.4),
                _ if self.joy > 0.0 => (3.0, 0.5),
                _ => (0.0, 0.0),
            },
        };
        self.beat = (self.beat + seconds * rate).fract();
        let wave = (self.beat * std::f32::consts::TAU).sin();
        self.muscles.wings.target = if airborne && rate == 0.0 {
            reach
        } else if airborne {
            wave * reach
        } else if self.mood == Mood::Charging && reach > 0.0 {
            0.7 + wave * reach
        } else {
            (0.5 + wave * 0.5) * reach
        };
        self.muscles.flight.target = if airborne { 1.0 } else { 0.0 };
    }

    fn flap_rate(&self) -> f32 {
        let span = (self.thresholds.charging - self.thresholds.excited).max(1.0);
        let over = self.readings.cpu.unwrap_or(0.0) - self.thresholds.excited;
        FLAP_SLOW + (over / span).clamp(0.0, 1.0) * (FLAP_FAST - FLAP_SLOW)
    }

    pub fn step(&mut self, seconds: f32) {
        // a long gap, asleep behind a window, shouldn't be played back at once
        let seconds = seconds.clamp(0.0, 0.25);
        self.time += seconds;
        for timer in [
            &mut self.joy,
            &mut self.twirl,
            &mut self.chew,
            &mut self.roused,
            &mut self.dizzy,
            &mut self.fuss,
        ] {
            *timer = (*timer - seconds).max(0.0);
        }
        if let Some(melting) = &mut self.melting {
            *melting += seconds;
        }
        if self.snack > 0.0 {
            self.snack -= seconds;
            if self.snack <= 0.0 {
                self.snack = 0.0;
                self.chew = 1.0;
                self.joy = JOY;
            }
        }

        self.wander(seconds);
        self.travel(seconds);
        self.look_about(seconds);
        self.flap(seconds);

        let on = |yes: bool| if yes { 1.0 } else { 0.0 };
        let up = !self.sleepy() || self.joy > 0.0;
        let asleep = self.asleep();
        let excited = self.mood == Mood::Excited && up && self.doing == Doing::Resting;
        if excited && self.muscles.hop.settled() {
            self.muscles.hop.kick(55.0);
        }
        let chewing = 0.5 + 0.5 * (self.chew * 26.0).sin();
        let muscles = &mut self.muscles;
        muscles.curl.target = on(asleep);
        muscles.joy.target = on(self.joy > 0.0);
        muscles.droop.target = on(up && self.mood == Mood::Drained && self.joy <= 0.0);
        muscles.heat.target = on(self.melting.is_some() || up && self.mood == Mood::Hot);
        muscles.puff.target = on(self.mood == Mood::Stuffed);
        muscles.power.target = on(up && self.mood == Mood::Charging && self.joy <= 0.0);
        muscles.stride.target = on(matches!(self.doing, Doing::Walking { .. }));
        muscles.moonwalk.target = on(matches!(self.doing, Doing::Walking { moonwalk: true, .. }));
        muscles.dizzy.target = on(self.dizzy > 0.0);
        muscles.mouth.target = if self.snack > 0.0 {
            0.9
        } else if self.chew > 0.0 {
            chewing * 0.4
        } else if muscles.power.target > 0.0 {
            0.6
        } else {
            0.0
        };
        for muscle in muscles.all() {
            muscle.step(seconds);
        }
    }

    pub fn pose(&self) -> Pose {
        let m = &self.muscles;
        let unit = |spring: &Spring| spring.value.clamp(0.0, 1.0);
        let pace = if self.asleep() { 0.22 } else { 0.32 };
        Pose {
            time: self.time,
            breath: 0.5 - 0.5 * (self.time * pace * std::f32::consts::TAU).cos(),
            gaze: (m.look_x.value, m.look_y.value),
            lids: unit(&m.lids),
            curl: unit(&m.curl),
            wings: m.wings.value.clamp(-1.0, 1.0),
            flight: unit(&m.flight),
            gait: self.gait.fract(),
            stride: unit(&m.stride),
            hop: m.hop.value.clamp(0.0, 14.0),
            mouth: unit(&m.mouth),
            joy: unit(&m.joy),
            droop: unit(&m.droop),
            heat: unit(&m.heat),
            puff: m.puff.value.clamp(0.0, 1.2),
            power: unit(&m.power),
            twirl: if self.twirl > 0.0 {
                1.0 - self.twirl / TWIRL
            } else {
                0.0
            },
            snack: if self.snack > 0.0 {
                1.0 - self.snack / SNACK
            } else {
                0.0
            },
            moonwalk: unit(&m.moonwalk),
            dizzy: unit(&m.dizzy),
            meltdown: self.melting.map_or(0.0, |t| (t / MELTDOWN).min(1.0)),
            festive: self.festive,
        }
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        // xorshift32
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        low + (self.seed % 10_000) as f32 / 10_000.0 * (high - low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sense::Battery;

    const T: Thresholds = Thresholds {
        awake: 10.0,
        excited: 50.0,
        charging: 85.0,
        hot: 90.0,
        battery_low: 20.0,
        memory_high: 90.0,
    };

    fn cpu(percent: f32) -> Readings {
        Readings {
            cpu: Some(percent),
            ..Readings::default()
        }
    }

    fn pet(roams: bool, percent: f32) -> Pet {
        let mut pet = Pet::new(T, roams, 7);
        pet.set_room(1500.0, 700.0);
        pet.feel(cpu(percent));
        pet
    }

    fn run(pet: &mut Pet, seconds: f32) {
        for _ in 0..(seconds * 60.0) as u32 {
            pet.step(1.0 / 60.0);
        }
    }

    #[test]
    fn the_cpu_sets_the_mood() {
        let mood = |percent| T.mood(&cpu(percent), Mood::Asleep);
        assert_eq!(Mood::Asleep, mood(0.0));
        assert_eq!(Mood::Asleep, mood(9.9));
        assert_eq!(Mood::Awake, mood(10.0));
        assert_eq!(Mood::Excited, mood(60.0));
        assert_eq!(Mood::Charging, mood(85.0));
        assert_eq!(Mood::Charging, mood(100.0));
        assert_eq!(Mood::Asleep, T.mood(&Readings::default(), Mood::Asleep));
    }

    #[test]
    fn worse_troubles_come_first() {
        let battery = |level, plugged| Some(Battery { level, plugged });
        let mut readings = cpu(100.0);
        readings.memory = Some(95.0);
        assert_eq!(Mood::Stuffed, T.mood(&readings, Mood::Awake));
        readings.battery = battery(10.0, false);
        assert_eq!(Mood::Drained, T.mood(&readings, Mood::Awake));
        readings.temperature = Some(95.0);
        assert_eq!(Mood::Hot, T.mood(&readings, Mood::Awake));
        // a low battery is no trouble while it's charging
        readings = cpu(30.0);
        readings.battery = battery(10.0, true);
        assert_eq!(Mood::Awake, T.mood(&readings, Mood::Awake));
        // memory can be short before it looks full
        readings.pressure = Some(20.0);
        assert_eq!(Mood::Stuffed, T.mood(&readings, Mood::Awake));
    }

    #[test]
    fn a_reading_on_the_line_does_not_flicker() {
        let at = |temperature| Readings {
            temperature: Some(temperature),
            ..cpu(30.0)
        };
        assert_eq!(Mood::Awake, T.mood(&at(88.0), Mood::Awake));
        assert_eq!(Mood::Hot, T.mood(&at(88.0), Mood::Hot));
        assert_eq!(Mood::Awake, T.mood(&at(85.0), Mood::Hot));
    }

    #[test]
    fn a_cpu_on_the_line_does_not_have_him_up_and_down() {
        let mut pet = pet(false, 0.0);
        let mut changes = 0;
        for i in 0..20 {
            let before = pet.asleep();
            pet.feel(cpu(if i % 2 == 0 { 10.1 } else { 9.7 }));
            run(&mut pet, 2.0);
            changes += (pet.asleep() != before) as u32;
        }
        assert_eq!(1, changes);
        // a single blip gets him up once, and then he settles again
        pet.feel(cpu(1.0));
        run(&mut pet, 20.0);
        assert!(pet.asleep());
    }

    #[test]
    fn draws_less_often_the_less_he_does() {
        let mut pet = pet(false, 0.0);
        run(&mut pet, 3.0);
        let asleep = pet.hold();
        pet.go(Place::Right);
        run(&mut pet, 1.0);
        assert!(pet.hold() * 10 < asleep);
    }

    #[test]
    fn sleeps_until_the_cpu_wakes_him() {
        let mut pet = pet(false, 0.0);
        run(&mut pet, 2.0);
        assert_eq!(1.0, pet.pose().curl);
        assert!(!pet.lively());
        pet.feel(cpu(30.0));
        run(&mut pet, 2.0);
        assert_eq!(0.0, pet.pose().curl);
        pet.feel(cpu(95.0));
        run(&mut pet, 2.0);
        assert!(pet.pose().power > 0.9);
    }

    #[test]
    fn a_poke_overrides_the_mood_then_wears_off() {
        let mut pet = pet(false, 0.0);
        pet.poke();
        run(&mut pet, 1.0);
        assert!(pet.pose().joy > 0.9 && pet.pose().curl < 0.1);
        run(&mut pet, 5.0);
        assert!(pet.pose().joy < 0.1 && pet.pose().curl > 0.9);
    }

    #[test]
    fn plugging_in_perks_him_up() {
        let mut pet = pet(false, 30.0);
        let battery = |plugged| Readings {
            battery: Some(Battery {
                level: 10.0,
                plugged,
            }),
            ..cpu(30.0)
        };
        pet.feel(battery(false));
        run(&mut pet, 2.0);
        assert!(pet.pose().droop > 0.9);
        pet.feel(battery(true));
        run(&mut pet, 1.0);
        assert!(pet.pose().joy > 0.9);
    }

    #[test]
    fn blinks_now_and_then() {
        let mut pet = pet(false, 30.0);
        let mut blinks = 0;
        let mut shut = false;
        for _ in 0..60 * 60 {
            pet.step(1.0 / 60.0);
            let now = pet.pose().lids > 0.6;
            blinks += (now && !shut) as u32;
            shut = now;
        }
        assert!((8..=26).contains(&blinks), "{blinks} blinks in a minute");
    }

    #[test]
    fn roams_but_never_off_the_screen() {
        for seed in 1..6 {
            let mut pet = Pet::new(T, true, seed * 7919);
            pet.set_room(1500.0, 700.0);
            pet.feel(cpu(30.0));
            let mut reached = (f32::MAX, f32::MIN);
            for _ in 0..60 * 60 * 20 {
                pet.step(1.0 / 60.0);
                let (x, y) = pet.position();
                assert!(
                    (0.0..=1500.0).contains(&x) && (0.0..=700.0).contains(&y),
                    "{x},{y}"
                );
                reached = (reached.0.min(x), reached.1.max(x));
            }
            assert!(
                reached.1 - reached.0 > 200.0,
                "seed {seed} hardly moved: {reached:?}"
            );
        }
    }

    #[test]
    fn stays_in_his_corner_when_told_not_to_roam() {
        let mut pet = pet(false, 30.0);
        run(&mut pet, 600.0);
        assert_eq!((0.0, 0.0), pet.position());
    }

    #[test]
    fn stays_put_asleep() {
        let mut pet = pet(true, 0.0);
        run(&mut pet, 600.0);
        assert_eq!((0.0, 0.0), pet.position());
    }

    #[test]
    fn goes_where_he_is_sent_even_from_sleep() {
        let mut pet = pet(false, 0.0);
        for (place, x) in [
            (Place::Right, 1500.0),
            (Place::Centre, 750.0),
            (Place::Left, 0.0),
        ] {
            pet.go(place);
            run(&mut pet, 12.0);
            assert_eq!((x, 0.0), pet.position());
        }
    }

    #[test]
    fn dropped_he_glides_back_to_the_edge() {
        let mut pet = pet(false, 30.0);
        pet.pick_up();
        pet.carry(300.0, 9000.0);
        assert_eq!((300.0, 700.0), pet.position());
        run(&mut pet, 1.0);
        assert_eq!((300.0, 700.0), pet.position());
        pet.put_down();
        run(&mut pet, 5.0);
        assert_eq!((300.0, 0.0), pet.position());
    }

    #[test]
    fn sleeps_when_told_until_woken() {
        let mut pet = pet(false, 30.0);
        pet.sleep();
        run(&mut pet, 3.0);
        assert!(pet.pose().curl > 0.9);
        pet.wake();
        run(&mut pet, 3.0);
        assert!(pet.pose().curl < 0.1);
    }

    #[test]
    fn walks_the_way_he_faces_but_moonwalks_backwards() {
        // from the left he can only go right, and from the right only left
        for x in [0.0, 1500.0] {
            let mut pet = pet(false, 30.0);
            pet.place(x, false);
            pet.set_off(if x == 0.0 { 200.0 } else { 1300.0 });
            run(&mut pet, 1.0);
            assert_eq!(pet.position().0 < x, pet.faces_left());
            assert_eq!(0.0, pet.pose().moonwalk);

            pet.place(x, false);
            pet.moonwalk();
            run(&mut pet, 1.0);
            assert_eq!(pet.position().0 > x, pet.faces_left());
            assert!(pet.pose().moonwalk > 0.9);
            run(&mut pet, 8.0);
            assert!(pet.pose().moonwalk < 0.1);
        }
    }

    #[test]
    fn hardly_ever_moonwalks() {
        let (mut moonwalks, mut before) = (0, false);
        let mut pet = pet(true, 30.0);
        for _ in 0..60 * 60 * 60 * 10 {
            pet.step(1.0 / 60.0);
            let now = matches!(pet.doing, Doing::Walking { moonwalk: true, .. });
            moonwalks += (now && !before) as u32;
            before = now;
        }
        assert!((5..=50).contains(&moonwalks), "{moonwalks} in ten hours");
    }

    #[test]
    fn too_many_pats_make_him_dizzy() {
        let mut pet = pet(false, 0.0);
        for _ in 0..5 {
            pet.poke();
            run(&mut pet, 0.3);
        }
        assert_eq!(0.0, pet.pose().dizzy);
        for _ in 0..5 {
            pet.poke();
            run(&mut pet, 0.3);
        }
        run(&mut pet, 1.0);
        assert!(pet.pose().dizzy > 0.8 && pet.pose().joy < 0.2);
        run(&mut pet, 10.0);
        assert!(pet.pose().dizzy < 0.05);
        // now and then is fine
        for _ in 0..20 {
            pet.poke();
            run(&mut pet, 1.5);
            assert!(pet.pose().dizzy < 0.05);
        }
    }

    #[test]
    fn a_meltdown_cannot_be_slept_off() {
        let mut pet = pet(true, 0.0);
        pet.melt_down();
        pet.sleep();
        pet.go(Place::Right);
        run(&mut pet, MELTDOWN / 2.0);
        assert!((0.4..0.6).contains(&pet.pose().meltdown));
        assert!(!pet.asleep() && pet.pose().heat > 0.9);
        run(&mut pet, MELTDOWN);
        assert_eq!(1.0, pet.pose().meltdown);
        assert_eq!((0.0, 0.0), pet.position());
    }

    #[test]
    fn a_snack_is_caught_and_enjoyed() {
        let mut pet = pet(false, 30.0);
        pet.feed();
        run(&mut pet, 0.4);
        assert!(pet.pose().snack > 0.3 && pet.pose().mouth > 0.5);
        run(&mut pet, 1.0);
        assert!(pet.pose().snack == 0.0 && pet.pose().joy > 0.5);
    }
}

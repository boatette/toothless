//! What the computer is going through, for him to react to.

mod battery;
mod cpu;
mod memory;
mod temperature;

pub use battery::Battery;

/// The latest of everything. A reading is None when this computer doesn't have it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Readings {
    /// Percent busy.
    pub cpu: Option<f32>,
    /// Percent of memory in use.
    pub memory: Option<f32>,
    /// Percent of the last ten seconds that something was stuck waiting on memory.
    pub pressure: Option<f32>,
    /// Degrees Celsius.
    pub temperature: Option<f32>,
    pub battery: Option<Battery>,
}

pub struct Senses {
    cpu: cpu::Cpu,
    thermometer: Option<temperature::Thermometer>,
    battery: Option<battery::Gauge>,
}

impl Senses {
    pub fn new() -> Self {
        let senses = Self {
            cpu: cpu::Cpu::default(),
            thermometer: temperature::Thermometer::find(),
            battery: battery::Gauge::find(),
        };
        log::debug!(
            "temperature sensor {}, battery {}",
            if senses.thermometer.is_some() {
                "found"
            } else {
                "missing"
            },
            if senses.battery.is_some() {
                "found"
            } else {
                "missing"
            },
        );
        senses
    }

    pub fn read(&mut self) -> Readings {
        Readings {
            cpu: self.cpu.sample(),
            memory: memory::used(),
            pressure: memory::pressure(),
            temperature: self.thermometer.as_ref().and_then(|t| t.read()),
            battery: self.battery.as_ref().and_then(|b| b.read()),
        }
    }
}

impl Default for Senses {
    fn default() -> Self {
        Self::new()
    }
}

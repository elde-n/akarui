use std::path::{Path, PathBuf};

use crate::Error;
use crate::config::{self, Config};

pub(crate) const DEFAULT_LED_DEVICES_PATH: &str = "/sys/class/leds/";
pub(crate) const DEFAULT_BACKLIGHT_DEVICES_PATH: &str = "/sys/class/backlight/";

#[derive(Clone, Debug)]
pub struct Device {
    pub name: String,
    pub path: PathBuf,
}

impl Device {
    pub(crate) fn new(path: &Path) -> Result<Self, Error> {
        let name = path.file_name().ok_or(Error::InvalidPath)?;
        Ok(Self {
            name: name.to_string_lossy().to_string(),
            path: path.to_path_buf(),
        })
    }

    /// Set the brightness value as percentagee
    pub fn set_brightness(&self, value: u8) -> Result<(), Error> {
        let result = std::fs::read_to_string(self.path.join("max_brightness"))?;
        let max_brightness = result.trim().parse::<f32>()?;

        let percentage = value.clamp(0, 100);
        let value = ((percentage as f32 / 100.0) * max_brightness).round() as u32;
        std::fs::write(self.path.join("brightness"), value.to_string())?;

        let mut config: Config = confy::load(env!("CARGO_PKG_NAME"), Some("config"))?;
        let device = config.devices.iter_mut().rfind(|x| x.name == self.name);

        if let Some(device) = device {
            device.brightness = percentage
        } else {
            config.devices.push(config::Device {
                name: self.name.clone(),
                brightness: percentage,
            })
        }

        confy::store(env!("CARGO_PKG_NAME"), Some("config"), config)?;

        Ok(())
    }

    /// Returns the brightness value as percentage
    pub fn brightness(&self) -> Result<u8, Error> {
        let brightness = std::fs::read_to_string(self.path.join("brightness"))?
            .trim()
            .parse::<f32>()?;

        let max_brightness = std::fs::read_to_string(self.path.join("max_brightness"))?
            .trim()
            .parse::<f32>()?;
        Ok(((brightness / max_brightness) * 100.0).round() as u8)
    }
}

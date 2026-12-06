use std::{
    ffi::OsStr,
    num::ParseFloatError,
    path::{Path, PathBuf},
};

use confy::ConfyError;

pub mod config;
pub mod device;

pub type Config = config::Config;
pub type Device = device::Device;

#[derive(Debug)]
pub enum Error {
    IO(std::io::Error),
    Confy(ConfyError),
    ParseFloat(ParseFloatError),
    NoDevice,
    InvalidPath,
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::IO(value)
    }
}

impl From<ParseFloatError> for Error {
    fn from(value: ParseFloatError) -> Self {
        Error::ParseFloat(value)
    }
}

impl From<ConfyError> for Error {
    fn from(value: ConfyError) -> Self {
        Error::Confy(value)
    }
}

type Result<T> = std::result::Result<T, Error>;

pub struct Backlight {
    pub devices_path: PathBuf,
    kind: LightKind,
}

pub enum LightKind {
    Backlight,
    KeyboardBacklight,
}

fn list_devices(path: &Path, include: impl Fn(&OsStr) -> bool) -> Result<Vec<Device>> {
    std::fs::read_dir(path)?
        .filter_map(|entry| match entry {
            Ok(entry) if include(&entry.file_name()) => Some(Ok(entry)),
            Ok(_) => None,
            Err(error) => Some(Err(error)),
        })
        .map(|entry| Device::new(&entry?.path()))
        .collect()
}

impl Backlight {
    pub fn new(kind: LightKind) -> Self {
        let devices_path = match kind {
            LightKind::Backlight => device::DEFAULT_BACKLIGHT_DEVICES_PATH,
            LightKind::KeyboardBacklight => device::DEFAULT_LED_DEVICES_PATH,
        }
        .into();

        Self { devices_path, kind }
    }

    pub fn set_devices_path(&mut self, path: &Path) {
        self.devices_path = path.to_owned();
    }

    pub fn device_from_name(&self, name: &str) -> Result<Device> {
        self.devices()?
            .into_iter()
            .find(|x| x.name.as_str() == name)
            .ok_or(Error::NoDevice)
    }

    pub fn devices(&self) -> Result<Vec<Device>> {
        match self.kind {
            LightKind::Backlight => list_devices(&self.devices_path, |_| true),
            LightKind::KeyboardBacklight => list_devices(&self.devices_path, |name| {
                name.to_string_lossy().ends_with("kbd_backlight")
            }),
        }
    }
}

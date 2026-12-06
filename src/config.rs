use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    pub brightness: u8,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    pub devices: Vec<Device>,
}

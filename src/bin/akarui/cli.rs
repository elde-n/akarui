use akarui::{Backlight, Config, Device, Error, LightKind};

use clap::Parser;

use crate::command::{Command, Commands};

fn find_device(backlight: &Backlight, name: Option<&str>) -> Result<Device, Error> {
    if let Some(name) = name {
        backlight.device_from_name(name)
    } else {
        backlight.devices()?.first().ok_or(Error::NoDevice).cloned()
    }
}

pub(crate) fn run() -> Result<(), Error> {
    let lights = [
        &Backlight::new(LightKind::Backlight),
        &Backlight::new(LightKind::KeyboardBacklight),
    ];

    let cli = Command::parse();
    match &cli.command {
        Commands::List => {
            for light in lights {
                for device in light.devices()? {
                    println!("[{}] = {}%", device.name, device.brightness()?);
                }
            }
        }

        Commands::Get { device } => {
            for light in lights {
                if let Ok(device) = find_device(&light, device.as_deref()) {
                    println!("{}", device.brightness()?);
                }
            }
        }

        Commands::Set { value, device } => {
            for light in lights {
                if let Ok(device) = find_device(&light, device.as_deref()) {
                    device.set_brightness(*value)?;
                }
            }
        }

        Commands::Increase { value, device } => {
            for light in lights {
                if let Ok(device) = find_device(&light, device.as_deref()) {
                    let brightness = device.brightness()?;
                    device.set_brightness(brightness + value)?;
                }
            }
        }

        Commands::Decrease { value, device } => {
            for light in lights {
                if let Ok(device) = find_device(&light, device.as_deref()) {
                    let brightness = device.brightness()?;
                    device.set_brightness(brightness - value)?;
                }
            }
        }

        Commands::Load => {
            let cfg: Config = confy::load(env!("CARGO_PKG_NAME"), Some("config"))?;
            for light in lights {
                for device in light.devices()? {
                    for config in cfg
                        .devices
                        .iter()
                        .filter(|config| config.name == device.name)
                    {
                        device.set_brightness(config.brightness)?;
                    }
                }
            }
        }
    }

    Ok(())
}

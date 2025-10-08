<div align="center">
<h1>akarui</h1>

A lightweight `/sys/class/backlight/*` wrapper, to control the backlight of screens on linux systems.
</div>


## Usage
```sh
# the default device is the first device found
akarui get --device="intel_backlight" # returns the backlight percentage of the default/selected device
akarui set 100 # sets the backlight percentage of a device to 100
akarui list # lists all the available devices
akarui load # loads all the screen backlight levels from the config file

akarui increase 5 # increases the backlight level by 5%
```

## Installation
```sh
cargo install akarui
```

Write access in: `/sys/class/backlight/*` is required.
You have two options to get write access as a user.
- Install the `contrib/90-backlight.rules` to `/etc/udev/rules.d` - the file can be renamed if necessary.
- Write an init-system script that gives write permissions to your user on boot.

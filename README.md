# OpenDeck HaloBattery

Show the battery level of your mouse, keyboard, headset or controller on an [OpenDeck](https://github.com/nekename/OpenDeck) button, using the readings from [HaloBattery](https://github.com/HeyOkay/HaloBattery). Keep HaloBattery's icons out of your system tray and glance at your deck instead.

![Example buttons: levels, low battery, charging, full, asleep, and the setup reminder](docs/preview.png)

![Example looks: a color gradient, a gauge, filled to the edges, filled to the center, filled both ways behind the name, colors in steps, and a light background](docs/looks.png)

## Features

- **One device or many**: pick any device HaloBattery reports and the button shows its level as a ring and a percentage. Or put several on one button: it can take turns, switch when you press it, or show the device with the lowest percentage or the least time left.
- **Your colors**: one color, or as many as you like that change with the battery level, blended or in steps. Make the ring flash when the battery is low, and give each device its own colors. Choose a preset or save your own.
- **Your layout**: a ring, a gauge or a half circle, starting and ending where you like, or filled out to the edges, in to the center, or both. Show the percentage with or without the %, or the estimated time left.
- **Your names**: rename devices on the button and choose the text size. Long names shrink to fit.
- **Warnings at a glance**: unless you choose other colors, amber when the battery is getting low, red at HaloBattery's low-battery alert level, green with a bolt while charging.
- **Asleep and offline states**: a sleeping device is dimmed with a "z" and keeps its last level; an offline one shows `--`.
- **Live updates**: the button changes within a second of HaloBattery taking a new reading. Press it to re-read straight away.
- **HaloBattery does the work**: every device HaloBattery supports works here, including ones added in future HaloBattery updates, with nothing to update in this plugin.
- **Portable HaloBattery** is supported too.

## Requirements

- OpenDeck
- Windows 10 or newer (64-bit). Nothing else to install: the plugin is a single small program.
- [HaloBattery](https://github.com/HeyOkay/HaloBattery) running, with its **status file** turned on (see below)

## Install

Download `com.github.timsandtoms.opendeck-halobattery.sdPlugin.zip` from the [latest release](https://github.com/timsandtoms/opendeck-halobattery/releases/latest) and install it from OpenDeck's Plugins tab (**Install from file**).

## Getting started

1. In HaloBattery, open **Settings → Advanced** and turn on the **status file**. HaloBattery then saves its readings where this plugin can read them.
2. Drag **HaloBattery → Device Battery** onto a key.
3. Pick the device in the key's panel, or choose **Several devices** to put more than one on the same key. Text, colors and the ring have their own sections below that.

## Tidying the system tray

To keep HaloBattery running but out of sight, move its icon to the hidden-icons area: on Windows 11, open **Settings → Personalization → Taskbar → Other system tray icons** and turn HaloBattery off; on Windows 10, open **Settings → Personalization → Taskbar → Select which icons appear on the taskbar**.

Don't use HaloBattery's own **Hide** option for a device you want on your deck: hidden devices are left out of the status file too.

## Privacy

The plugin only reads HaloBattery's status file on your computer. It never goes online and never talks to your devices itself.

## Troubleshooting

- **The key says "Status file is off"**: turn on the status file in HaloBattery (**Settings → Advanced**). If you use the portable version of HaloBattery, enter its folder under **Advanced** in the key's panel.
- **The key says "HaloBattery not running"**: start HaloBattery.
- **The key shows `--` and a device name**: HaloBattery isn't reporting that device right now. It's switched off, disconnected, or hidden in HaloBattery.
- **A device is missing from the list**: make sure HaloBattery shows it, then press **Refresh list** in the key's panel.
- **The key is dimmed**: the device is asleep, or HaloBattery hasn't taken a new reading for over 30 minutes.

Full details on every control are in the [plugin guide](https://github.com/timsandtoms/opendeck-halobattery/blob/main/com.github.timsandtoms.opendeck-halobattery.sdPlugin/README.md).

## License

[MIT](https://github.com/timsandtoms/opendeck-halobattery/blob/main/LICENSE)

Not affiliated with or endorsed by the HaloBattery project. This plugin contains none of HaloBattery's code or artwork; it only reads the status file HaloBattery publishes.

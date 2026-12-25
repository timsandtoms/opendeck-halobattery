# OpenDeck HaloBattery

Show the battery level of your mouse, keyboard, headset or controller on an [OpenDeck](https://github.com/nekename/OpenDeck) button, using the readings from [HaloBattery](https://github.com/HeyOkay/HaloBattery). Keep HaloBattery's icons out of your system tray and glance at your deck instead.

![Example buttons: levels, low battery, charging, full, asleep, and the setup reminder](docs/preview.png)

![Example looks: a color gradient, a gauge, filled to the edges, filled to the center, filled both ways behind the name, colors in steps, and a light background](docs/looks.png)

![Example icons: a mouse and headphones in the center, a mouse without the percentage, a keyboard and a phone in place of the name, a charging mouse, and a filled controller](docs/icons.png)

## Features

- **One device or many**: pick any device HaloBattery reports and the button shows its level as a ring and a percentage. Or put several on one button: it can take turns, switch when you press it, or show the device with the lowest percentage or the least time left.
- **Your colors**: one color, or as many as you like that change with the battery level, blended or in steps. Make the ring flash when the battery is low, and give each device its own colors. Choose from 18 presets, from traffic lights to thermal camera palettes, or save your own.
- **Your layout**: a ring, a gauge or a half circle, starting and ending where you like, or filled out to the edges, in to the center, or both. Show the percentage with or without the %, or the estimated time left.
- **Your names**: rename devices on the button, put the name above, below or inside the ring, and choose the text size. Long names shrink to fit.
- **Device icons**: show a mouse, keyboard, headphones, controller or other icon in the center or in place of the name. It follows the pictogram and the outline or filled style you chose in HaloBattery, and can show an icon from its online icon search.
- **Warnings at a glance**: unless you choose other colors, amber when the battery is getting low, red at HaloBattery's low-battery alert level, green with a bolt while charging.
- **Asleep and offline states**: a sleeping device is dimmed with a "z" and keeps its last level; an offline one shows `--`.
- **Live updates**: the button changes within a second of HaloBattery taking a new reading. Press it to re-read straight away.
- **HaloBattery does the work**: every device HaloBattery supports works here, including ones added in future HaloBattery updates, with nothing to update in this plugin.
- **Portable HaloBattery** is supported too.

## Requirements

- [OpenDeck](https://github.com/nekename/OpenDeck)
- Windows 10 or newer (64-bit). Nothing else to install: the plugin is a single small program.
- [HaloBattery](https://github.com/HeyOkay/HaloBattery) 2.0 or newer, running, with its **status file** turned on (see below)

## Install

Download `com.github.timsandtoms.opendeck-halobattery.sdPlugin.zip` from the [latest release](https://github.com/timsandtoms/opendeck-halobattery/releases/latest) and install it from OpenDeck's Plugins tab (**Install from file**). Installing a newer version the same way keeps your buttons and their settings.

The program in the zip isn't code-signed, so Windows or your antivirus may ask about it. GitHub builds it from the code in this repository, and each build is listed on the [Actions page](https://github.com/timsandtoms/opendeck-halobattery/actions).

## Getting started

1. In HaloBattery, open **Settings → Advanced** and turn on **Status file for other apps**. HaloBattery then saves its readings where this plugin can read them.
2. Drag **HaloBattery → Device Battery** onto a button.
3. Pick the device in the button's panel, or choose **Several devices** to put more than one on the same button. Text, the icon, colors and the ring have their own sections below that.

## Tidying the system tray

To keep HaloBattery running but out of sight, move its icon to the hidden-icons area: on Windows 11, open **Settings → Personalization → Taskbar → Other system tray icons** and turn HaloBattery off; on Windows 10, open **Settings → Personalization → Taskbar → Select which icons appear on the taskbar**.

Don't use HaloBattery's own **Hide** option for a device you want on your deck: hidden devices are left out of the status file too.

## Privacy

The plugin only reads HaloBattery's files on your computer: its status file and, for buttons with a device icon, your icon settings in HaloBattery and the pictures of icons you picked there. It never goes online and never talks to your devices itself.

## Troubleshooting

- **The button says "Status file is off"**: turn on the status file in HaloBattery (**Settings → Advanced**). If you use the portable version of HaloBattery, enter its folder under **Advanced** in the button's panel.
- **The button says "HaloBattery not running"**: start HaloBattery.
- **The button shows `--` and a device name**: HaloBattery isn't reporting that device right now. It's switched off, disconnected, or hidden in HaloBattery.
- **A device is missing from the list**: make sure HaloBattery shows it, then press **Refresh list** in the button's panel.
- **The button is dimmed**: the device is asleep, or HaloBattery hasn't taken a new reading for over 30 minutes.

Full details on every control are in the [plugin guide](https://github.com/timsandtoms/opendeck-halobattery/blob/main/com.github.timsandtoms.opendeck-halobattery.sdPlugin/README.md).

## Questions and problems

Open an [issue](https://github.com/timsandtoms/opendeck-halobattery/issues). For a problem, include your OpenDeck, HaloBattery and plugin versions, a screenshot of the button's panel, and the plugin's log from `%appdata%\opendeck\logs\plugins\`. If HaloBattery itself doesn't show a device or shows the wrong level, report that to [HaloBattery](https://github.com/HeyOkay/HaloBattery/issues) instead.

## License

[MIT](https://github.com/timsandtoms/opendeck-halobattery/blob/main/LICENSE)

Not affiliated with or endorsed by the HaloBattery project. This plugin contains none of HaloBattery's code or artwork; it only reads the files HaloBattery saves on your computer. The device icons are from [Lucide](https://lucide.dev). The licenses of Lucide and of the open-source Rust libraries in the program are in [THIRD-PARTY-LICENSES.txt](https://github.com/timsandtoms/opendeck-halobattery/blob/main/com.github.timsandtoms.opendeck-halobattery.sdPlugin/THIRD-PARTY-LICENSES.txt).

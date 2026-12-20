# OpenDeck HaloBattery

One action, **Device Battery**. Pick a device that [HaloBattery](https://github.com/HeyOkay/HaloBattery) reports and the button shows its battery level. Pressing the button re-reads HaloBattery's readings at once.

## Requirements

* OpenDeck on Windows 10 or newer (64-bit). Nothing else to install.
* HaloBattery running, with **Settings → Advanced → status file** turned on

## Install

Copy the `com.github.timsandtoms.opendeck-halobattery.sdPlugin` folder from a release zip (it includes the `bin` folder with the program) into OpenDeck's `plugins` folder (`%appdata%\opendeck\plugins\`) and restart OpenDeck,
or use the plugin install-from-file option in OpenDeck with the supplied `.zip`.

## Using it

1. In HaloBattery, turn on **Settings → Advanced → status file**.
2. Drag **OpenDeck HaloBattery → Device Battery** onto a key.
3. Pick the device in the key's panel.

| Control | What it does |
| --- | --- |
| **Device** | Which device the key shows. The list shows every device HaloBattery reports right now, with its level. **First device (automatic)** shows whichever device HaloBattery lists first. A device you picked that isn't reported right now stays selected, marked *(not connected)*, and the key shows it again when it comes back. |
| **Refresh list** | Reads HaloBattery's status file again and refreshes the list. |
| **Show the device's name on the button** | Draws the name under the ring. Off, the ring fills the key. A title typed into OpenDeck is drawn on top either way. |
| **Advanced → HaloBattery folder** | Only for the portable version of HaloBattery, which keeps its status file beside `HaloBattery.exe`: enter that folder. Leave it empty for a normal install, which uses `%APPDATA%\HaloBattery`. The line below shows which file is being read. |

## What the key shows

| Key | Meaning |
| --- | --- |
| White ring and percentage | The battery level |
| Amber ring | Within 10% of the device's low-battery alert level (set in HaloBattery) |
| Red ring | At or below the low-battery alert level |
| Green ring with a bolt | Charging. A bolt with no number means charging, level unknown. |
| Full green ring | Fully charged |
| Dimmed, with a "z" | The device is asleep. HaloBattery keeps its last level for a while. |
| Grey `--` | The device is offline, or isn't being reported right now |
| Dimmed | HaloBattery's last reading is more than 30 minutes old |
| ? | HaloBattery reports the device but not a level |
| **Status file is off** | HaloBattery's status file wasn't found: turn it on in HaloBattery, or set the folder under Advanced |
| **HaloBattery not running** | HaloBattery has closed. Start it again. |
| **Can't read status file** | The file exists but couldn't be read. Check the plugin log. |

## How it works

When its status file option is on, HaloBattery writes `status.json` (in `%APPDATA%\HaloBattery`, or beside `HaloBattery.exe` in portable mode) after every reading, with each device's name, level, charging and sleep state, and low-battery alert level. HaloBattery documents this file for tools like Rainmeter and Stream Deck.

The plugin checks the file's modification time once a second while a Device Battery key is on screen, reads it when it changes, and redraws a key only when its picture changes. The key pictures are drawn by the plugin as SVG images; none of HaloBattery's artwork is used.

The plugin never goes online and never talks to your devices. Plugin log: `%appdata%\opendeck\logs\plugins\`.

## Troubleshooting

* **"Status file is off"** even though it's on: HaloBattery writes the file after its next reading, so give it a moment, or choose **Refresh now** from HaloBattery's tray menu. For portable HaloBattery, set its folder under Advanced.
* **A device is missing**: devices hidden in HaloBattery (**This device → Hide**, or the Devices page) are left out of the status file. Show it again in HaloBattery.
* **The level is slow to change**: HaloBattery decides how often to read each device; with its *Quiet while gaming* option on, that can be every 5 minutes during full-screen games.

# OpenDeck HaloBattery

One action, **Device Battery**. Pick a device that [HaloBattery](https://github.com/HeyOkay/HaloBattery) reports and the button shows its battery level. One button can also hold several devices. Pressing the button re-reads HaloBattery's readings at once.

## Requirements

* OpenDeck on Windows 10 or newer (64-bit). Nothing else to install.
* HaloBattery 2.0 or newer, running, with **Settings → Advanced → Status file for other apps** turned on

## Install

In OpenDeck, open **Plugins**, choose **Install from file** and pick the release zip. Installing a newer version the same way keeps your buttons and their settings.

To install it by hand instead, unzip the `com.github.timsandtoms.opendeck-halobattery.sdPlugin` folder into `%appdata%\opendeck\plugins\` and restart OpenDeck.

## Using it

1. In HaloBattery, turn on **Settings → Advanced → Status file for other apps**.
2. Drag **HaloBattery → Device Battery** onto a button.
3. Pick the device, or several, in the button's panel.

### Devices

| Control | What it does |
| --- | --- |
| **Show** | **One device**, **Several devices** that you tick in a list, or **All devices** HaloBattery reports, including ones you add later. |
| Device list | Every device HaloBattery reports right now, with its level. **First device (automatic)** shows whichever device HaloBattery lists first. A device you picked that isn't reported right now stays selected, marked *(not connected)*. With several devices, **↑** changes their order. |
| Name boxes | Type a name to show on this button instead of the device's own. Leave a box empty to use the device's own name. To rename a device everywhere, rename it in HaloBattery. |
| **Refresh list** | Reads HaloBattery's status file again and refreshes the list. |

With several or all devices, you also choose:

| Control | What it does |
| --- | --- |
| **Which device to show** | **Each one in turn**, **The lowest percentage**, **The least time left**, or **The same one until I press the button**. |
| **When I press the button** | **Go to the next device**, **Go to the lowest percentage**, **Go to the least time left**, or **Only refresh**. Every press also re-reads HaloBattery's status file. |
| **Seconds...** | How long each device is shown when they take turns. With the lowest percentage or the least time left, how long a device you pressed for stays before the button goes back. |
| **Skip devices that are switched off** | Leaves out devices that are off or not reported, unless they all are. |

The time left is HaloBattery's own estimate. It appears once HaloBattery has watched a device for a while, and never while the device is charging. Devices without an estimate are left out of **the least time left**. If none has one, the button uses the lowest percentage.

### Text

| Control | What it does |
| --- | --- |
| **In the center** | The percentage with or without **%**, the estimated time left (*3d*, *5h* or *45m*; the percentage while there is no estimate), or nothing. |
| **Show the device's name** | Draws the name **above**, **below** or **inside** the ring. Without a name above or below it, the ring is bigger. A title typed into OpenDeck is drawn on top either way. |
| **Behind the name** | For a name above or below the ring, in the styles that fill out to the edges: keep that part clear, or fill it too and draw the name on top. |
| **Center size**, **Name size** | **Automatic** picks a size that fits, and makes long names smaller before cutting them off. Untick it to choose a size yourself. |

### Icon

| Control | What it does |
| --- | --- |
| **Device icon** | **None**, **In the center, above the text**, or **In place of the name**. For only an icon in the center, set **In the center** to **Nothing** under Text. An icon in place of the name goes where **Name position** says. |
| **Icon size** | **Automatic** picks a size that fits. Untick it to choose a size yourself. |

The icon follows HaloBattery: the pictogram it shows for the device, or the one you chose there, as an outline or filled like HaloBattery's icon style. Bluetooth and tracker icons have no filled version. If you picked an icon with HaloBattery's **Custom icon (Iconify)**, the button shows that one. If it can't be read, the button shows the icon for the kind of device instead. Controllers have one icon for every brand, also if you chose a console logo for one in HaloBattery.

Icons in one color use the center text's color in the center, and the name's color in place of the name. With an icon inside the ring, the charging bolt can move to a corner. A device that isn't being reported has no icon, so its name is shown instead.

### Colors

| Control | What it does |
| --- | --- |
| **Colors for** | With several or all devices: pick a device and tick **Use different colors for this device** to give it its own set of the colors below, on this button. Untick it to go back to the button's colors. |
| **Presets** | Each one shows its ring colors from 100% to 0%, on its background. Clicking one fills in all the colors below. You can still change them afterwards. |
| **Ring color** | **White, with warnings when low** is described under [What the button shows](#what-the-button-shows). **One color** always uses the same color, with the amber and red warnings if you want them. **Changes with the battery level** uses the list of levels described below. |
| **Match the ring's current color** | Draws the center text, the device name, or both in the color for the current level. |
| **Other colors** | The text, the empty part of the ring, and the background. |
| **Save these colors as a preset** | Adds the colors to the presets on every button. Saving under the same name again replaces the preset. Keys keep their colors when you change or delete a preset. |

With **Changes with the battery level**, you make a list of 2 to 12 levels, each with a color and a percentage:

| Control | What it does |
| --- | --- |
| Color bar | Shows the colors from 100% to 0%. Click anywhere on it to add a level there, which starts with the color the blend has at that point. Drag a marker to move a level, also past other levels, or select it and use the arrow buttons. Moving one switches **Percentages** to **Choose them myself**. |
| Level list | The color, percentage and **Flash** setting of each level. **+** adds a level between that one and the next, and **×** removes it. |
| **Between levels** | **Blend from one color to the next**, or **Keep each color until the next level**: with green at 100% and yellow at 20%, the ring is green down to 21% and yellow from 20%. |
| **Percentages** | **Evenly spaced** works them out for you: four levels are at 100, 67, 33 and 0% when blending. When keeping each color, each gets an equal share: 100, 75, 50 and 25%. **Choose them myself** lets you type them. |
| **Flash** | Makes the ring flash from that level's percentage down to the next lower level. A device that is charging, asleep or switched off doesn't flash. |
| **Seconds per flash** | How long one flash takes, on and off together: 0.5 to 5 seconds. |
| **Flash the whole ring** | Off, only the filled part flashes, which is small when the battery is low. On, the whole ring lights up and goes back to normal. |
| **Show the colors along the ring** | Colors each part of the ring for the level it stands for. Off, the whole ring has the color for the current level. |

### Ring

| Control | What it does |
| --- | --- |
| **Style** | A **ring**, or one that fills **out to the edges of the button**, **in to the center**, or **both ways**. For a filled button without text, set **In the center** to **Nothing** and turn off the name. |
| **Thickness** | How thick the ring is. When it fills out to the edges, this makes the circle in the middle smaller or bigger. |
| **Shape** | Ready-made start and end points: full circles, a gauge and half circles. |
| **Start**, **End** | Where the ring is empty and where it is full, in degrees: 0 is the top, 90 the right, 180 the bottom and 270 the left. The same start and end make a full circle. |
| **Go counterclockwise from start to end** | Fills the ring in the other direction. |

### Advanced

**HaloBattery folder** is only for the portable version of HaloBattery, which keeps its status file beside `HaloBattery.exe`: enter that folder. Leave it empty for a normal install, which uses `%APPDATA%\HaloBattery`. The line below it shows which file is being read.

## What the button shows

With the default colors:

| Button | Meaning |
| --- | --- |
| White ring and percentage | The battery level |
| Amber ring | Within 10% of the device's low-battery alert level (set in HaloBattery) |
| Red ring | At or below the low-battery alert level |
| Green ring with a bolt | Charging. A bolt with no number means charging, level unknown. |
| Full green ring | Fully charged |
| Dimmed, with a "z" in a corner | The device is asleep. HaloBattery keeps its last level for a while. |
| Gray `--` | The device is offline, or isn't being reported right now |
| Dimmed | HaloBattery's last reading is more than 30 minutes old |
| ? | HaloBattery reports the device but not a level |
| **Status file is off** | HaloBattery's status file wasn't found: turn it on in HaloBattery, or set the folder under Advanced |
| **No devices chosen** | The button is set to several devices, but none is ticked |
| **HaloBattery not running** | HaloBattery has closed. Start it again. |
| **Can't read status file** | The file exists but couldn't be read. Check the plugin log. |

## How it works

When its status file option is on, HaloBattery writes `status.json` (in `%APPDATA%\HaloBattery`, or beside `HaloBattery.exe` in portable mode) after every reading, with each device's name, level, charging and sleep state, estimated time left, and low-battery alert level. HaloBattery documents this file for tools like Rainmeter and Stream Deck.

For buttons with a device icon, the plugin also reads `config.json` in the same folder, to see its icon style and which custom icons you picked, and their pictures in its `iconify` folder. HaloBattery doesn't document those for other apps, so a future version could change them. Your buttons would then show the outline icon for the kind of device.

The plugin checks the file's modification time once a second while a Device Battery button is on screen, reads it when it changes, and redraws a button only when its picture changes. The button pictures are drawn by the plugin as SVG images, with device icons from [Lucide](https://lucide.dev).

The plugin never goes online and never talks to your devices. Plugin log: `%appdata%\opendeck\logs\plugins\`.

## Troubleshooting

* **"Status file is off"** even though it's on: HaloBattery writes the file after its next reading, so give it a moment, or choose **Refresh now** from HaloBattery's tray menu. For portable HaloBattery, set its folder under Advanced.
* **A device is missing**: devices hidden in HaloBattery (**This device → Hide**, or the Devices page) are left out of the status file. Show it again in HaloBattery.
* **The level is slow to change**: HaloBattery decides how often to read each device; with its *Quiet while gaming* option on, that can be every 5 minutes during full-screen games.

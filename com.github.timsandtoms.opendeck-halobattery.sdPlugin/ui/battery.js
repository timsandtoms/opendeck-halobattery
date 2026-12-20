'use strict';
/*
 * Settings panel for the Device Battery action.
 *
 * The plugin program reads HaloBattery's status file and sends the device list here
 * ({ event: "status", state, path, devices }). This page only stores the button's settings:
 *   device      HaloBattery's key for the device ("" = the first device)
 *   deviceName  the device's name when it was picked, used if its key ever changes
 *   showName    draw the name under the ring
 *   statusPath  folder (or status.json) of a portable HaloBattery ("" = the default)
 */

let websocket = null;
let context = null;
let settings = {};
let devices = [];

const deviceSelect = document.getElementById('device');
const showName = document.getElementById('show-name');
const statusPath = document.getElementById('status-path');
const message = document.getElementById('message');
const tip = document.getElementById('tip');

function send(event, payload) {
  if (websocket && websocket.readyState === WebSocket.OPEN) websocket.send(JSON.stringify({ event, context, payload }));
}

function save() {
  const selected = devices.find((d) => d.key === deviceSelect.value);
  settings.device = deviceSelect.value;
  // Keep the remembered name when the chosen device isn't reported right now.
  if (selected) settings.deviceName = selected.name;
  else if (!deviceSelect.value) settings.deviceName = '';
  settings.showName = showName.checked;
  settings.statusPath = statusPath.value.trim();
  send('setSettings', settings);
}

function option(value, text) {
  const o = document.createElement('option');
  o.value = value;
  o.textContent = text;
  return o;
}

function fillDevices() {
  deviceSelect.replaceChildren(option('', 'First device (automatic)'));
  for (const d of devices) {
    const level = d.level === null || d.level === undefined ? '' : ' (' + d.level + '%)';
    deviceSelect.appendChild(option(d.key, (d.name || d.key) + level));
  }
  const saved = settings.device || '';
  if (saved && !devices.some((d) => d.key === saved)) {
    deviceSelect.appendChild(option(saved, (settings.deviceName || saved) + ' (not connected)'));
  }
  deviceSelect.value = saved;
}

function showMessage(lines) {
  message.replaceChildren(...lines.map((html) => {
    const p = document.createElement('p');
    p.innerHTML = html;
    return p;
  }));
  message.hidden = false;
  tip.hidden = true;
}

function showStatus(status) {
  devices = status.devices || [];
  fillDevices();
  document.getElementById('path').textContent = status.path || '';
  message.hidden = true;
  tip.hidden = false;
  if (status.state === 'missing') {
    showMessage([
      '<strong>HaloBattery&#8217;s status file was not found.</strong>',
      'In HaloBattery, open <strong>Settings &#8594; Advanced</strong> and turn on the <strong>status file</strong>. '
        + 'If you use the portable version, set its folder under Advanced below.',
    ]);
  } else if (status.state === 'unreadable') {
    showMessage(['<strong>The status file could not be read.</strong>', 'Check the plugin log, or press Refresh list to try again.']);
  } else if (status.state === 'not_running') {
    showMessage(['<strong>HaloBattery is not running.</strong>', 'Start it to see battery levels.']);
  } else if (devices.length === 0) {
    showMessage(['HaloBattery is running but reports no devices yet.']);
  }
}

// Called by OpenDeck when the panel opens.
// eslint-disable-next-line no-unused-vars
function connectElgatoStreamDeckSocket(inPort, inUUID, inRegisterEvent, inInfo, inActionInfo) {
  const actionInfo = JSON.parse(inActionInfo);
  context = actionInfo.context;
  settings = actionInfo.payload.settings || {};
  showName.checked = settings.showName !== false;
  statusPath.value = settings.statusPath || '';
  if (settings.statusPath) document.getElementById('advanced').open = true;
  fillDevices();

  websocket = new WebSocket('ws://127.0.0.1:' + inPort);
  websocket.onopen = () => {
    websocket.send(JSON.stringify({ event: inRegisterEvent, uuid: inUUID }));
    send('sendToPlugin', { event: 'refresh' });
  };
  websocket.onmessage = (event) => {
    const data = JSON.parse(event.data);
    if (data.event === 'sendToPropertyInspector' && data.payload && data.payload.event === 'status') showStatus(data.payload);
  };
}

deviceSelect.addEventListener('change', save);
showName.addEventListener('change', save);
// Saving makes the plugin re-read the file and send the device list again.
statusPath.addEventListener('change', save);
document.getElementById('refresh').addEventListener('click', () => send('sendToPlugin', { event: 'refresh' }));

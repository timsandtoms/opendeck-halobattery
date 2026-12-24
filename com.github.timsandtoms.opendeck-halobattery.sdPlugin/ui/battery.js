'use strict';
/*
 * Settings panel for the Device Battery action.
 *
 * The plugin program reads HaloBattery's status file and sends the device list here
 * ({ event: "status", state, path, devices }). This page only stores the button's settings, and
 * leaves out the ones that were never changed. DEFAULTS must match the defaults in the Rust program
 * (rust/src/main.rs and look.rs), which also describe each setting.
 *
 * Color presets the user saves are shared by all buttons, so they are in OpenDeck's settings for the
 * whole plugin: { presets: [{ name, colors }] }.
 */

const DEFAULTS = {
  deviceMode: 'one',
  device: '',         // HaloBattery's key for the device ("" = the first device)
  deviceName: '',     // the device's name when it was picked, used if its key ever changes
  devices: [],        // [{ key, name }] for "several"
  names: [],          // [{ key, name, text }]: the text to show instead of the device's own name
  show: 'cycle',
  press: 'next',
  seconds: 10,
  skipOffline: true,
  showName: true,
  statusPath: '',     // folder (or status.json) of a portable HaloBattery ("" = the default)

  colorMode: 'status',
  color: '#0a84ff',
  warnLow: false,
  colorEmpty: '#ff3b30',
  colorHalf: '#ffd60a',
  colorFull: '#34c759',
  gradient: true,
  colorNumber: false,
  colorName: false,
  numberColor: '#f4f4f5',
  nameColor: '#d1d1d6',
  trackColor: '#2c2c2e',
  backgroundColor: '#000000',

  ringStyle: 'ring',
  ringWidth: 11,
  startAngle: 0,
  endAngle: 0,
  counterclockwise: false,
  centerText: 'percent',
  numberSize: 0,      // 0 = automatic
  nameSize: 0,
  namePosition: 'below',
};

// What a saved preset holds.
const COLOR_KEYS = ['colorMode', 'color', 'warnLow', 'colorEmpty', 'colorHalf', 'colorFull', 'gradient', 'colorNumber',
  'colorName', 'numberColor', 'nameColor', 'trackColor', 'backgroundColor'];

let websocket = null;
let context = null;
let settings = {};
let devices = [];
let globalSettings = {};
let saveTimer = null;
let listChanged = false; // new devices arrived while a name was being typed

const $ = (id) => document.getElementById(id);
const controls = [...document.querySelectorAll('[data-setting]')];
const deviceSelect = $('device');
const deviceList = $('device-list');
const statusPath = $('status-path');
const message = $('message');
const presetSelect = $('preset');
const shapeSelect = $('ring-shape');

const get = (name) => (settings[name] === undefined ? DEFAULTS[name] : settings[name]);

function send(event, payload) {
  if (websocket && websocket.readyState === WebSocket.OPEN) websocket.send(JSON.stringify({ event, context, payload }));
}

// Dragging a slider makes many changes, so wait a moment and save them together.
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => send('setSettings', settings), 100);
}

function set(changes) {
  Object.assign(settings, changes);
  save();
  showSettings();
}

function option(value, text) {
  const o = document.createElement('option');
  o.value = value;
  o.textContent = text;
  return o;
}

function group(label, options) {
  const g = document.createElement('optgroup');
  g.label = label;
  g.append(...options);
  return g;
}

// ---- Showing the settings ----

function showSettings() {
  for (const control of controls) {
    const value = get(control.dataset.setting);
    if (control.type === 'checkbox') control.checked = value;
    // Don't rewrite a number while it is being typed.
    else if (control !== document.activeElement || control.type !== 'number') control.value = value || control.dataset.start || value;
  }
  for (const auto of document.querySelectorAll('[data-auto]')) {
    const automatic = !get(auto.dataset.auto);
    auto.checked = automatic;
    controls.find((c) => c.dataset.setting === auto.dataset.auto).hidden = automatic;
  }
  for (const output of document.querySelectorAll('output')) output.textContent = get(output.dataset.for) || '';

  const mode = get('deviceMode');
  const show = get('show');
  const press = get('press');
  deviceSelect.hidden = mode !== 'one';
  $('multi').hidden = mode === 'one';
  // The wait matters when cycling, or when a press shows another device for a while.
  const follows = show === 'lowest' || show === 'soonest';
  $('seconds-row').hidden = !(show === 'cycle' || (follows && press !== 'refresh'));
  $('seconds-label').textContent = follows ? 'Seconds before going back after a press' : 'Seconds for each device';
  $('time-hint').hidden = show !== 'soonest' && press !== 'soonest';
  $('name-options').hidden = !get('showName');
  for (const part of document.querySelectorAll('[data-mode]')) part.hidden = part.dataset.mode !== get('colorMode');
  $('ring-width-row').hidden = get('ringStyle') === 'inward';

  showPresets();
  const shape = get('counterclockwise') ? -1
    : RING_SHAPES.findIndex((s) => s.startAngle === get('startAngle') % 360 && s.endAngle === get('endAngle') % 360);
  shapeSelect.value = String(shape);
}

// ---- Devices ----

const same = (key) => (entry) => entry.key === key;

function customName(device) {
  const names = get('names');
  const reported = (key) => devices.some(same(key));
  return names.find(same(device.key)) || names.find((n) => device.name && n.name === device.name && !reported(n.key));
}

function rename(device, text) {
  const old = customName(device);
  const names = get('names').filter((n) => n !== old);
  if (text.trim()) names.push({ key: device.key, name: device.name, text: text.trim() });
  set({ names });
}

function describe(device) {
  if (!devices.some(same(device.key))) return (device.name || device.key) + ' (not connected)';
  const level = device.level === null || device.level === undefined ? '' : ' (' + device.level + '%)';
  return (device.name || device.key) + level;
}

function nameInput(device) {
  const input = document.createElement('input');
  input.type = 'text';
  input.maxLength = 60;
  input.spellcheck = false;
  input.placeholder = device.name || device.key;
  input.value = (customName(device) || {}).text || '';
  input.setAttribute('aria-label', 'Name to show for ' + (device.name || device.key));
  input.addEventListener('input', () => rename(device, input.value));
  return input;
}

function pickRow(device, index) {
  const picked = get('devices');
  const row = document.createElement('div');
  row.className = 'device-row';

  const label = document.createElement('label');
  label.className = 'check';
  const box = document.createElement('input');
  box.type = 'checkbox';
  box.checked = index >= 0;
  const text = document.createElement('span');
  text.textContent = describe(device);
  label.append(box, ' ', text);
  box.addEventListener('change', () => {
    const others = picked.filter((p) => p.key !== device.key);
    set({ devices: box.checked ? [...others, { key: device.key, name: device.name }] : others });
    fillDevices();
  });
  row.append(label);

  if (index > 0) {
    const up = document.createElement('button');
    up.type = 'button';
    up.className = 'link';
    up.textContent = '↑';
    up.title = 'Move up';
    up.setAttribute('aria-label', 'Move ' + (device.name || device.key) + ' up');
    up.addEventListener('click', () => {
      const moved = [...picked];
      [moved[index - 1], moved[index]] = [moved[index], moved[index - 1]];
      set({ devices: moved });
      fillDevices();
    });
    row.append(up);
  }
  if (index >= 0) row.append(nameInput(device));
  return row;
}

function fillDevices() {
  listChanged = false;
  const mode = get('deviceMode');
  const saved = get('device');
  deviceSelect.replaceChildren(option('', 'First device (automatic)'), ...devices.map((d) => option(d.key, describe(d))));
  if (saved && !devices.some(same(saved))) deviceSelect.append(option(saved, describe({ key: saved, name: get('deviceName') })));
  deviceSelect.value = saved;

  if (mode === 'one') {
    const device = saved ? devices.find(same(saved)) || { key: saved, name: get('deviceName') } : devices[0];
    deviceList.replaceChildren(...(device ? [nameInput(device)] : []));
  } else if (mode === 'all') {
    deviceList.replaceChildren(...devices.map((device) => {
      const row = document.createElement('div');
      row.className = 'device-row';
      const label = document.createElement('span');
      label.textContent = describe(device);
      row.append(label, nameInput(device));
      return row;
    }));
  } else {
    const picked = get('devices');
    const rows = picked.map((p, index) => pickRow(devices.find(same(p.key)) || p, index));
    const rest = devices.filter((d) => !picked.some(same(d.key))).map((d) => pickRow(d, -1));
    deviceList.replaceChildren(...rows, ...rest);
  }
}

// ---- Presets ----

const savedPresets = () => (Array.isArray(globalSettings.presets) ? globalSettings.presets : []);

function presetColors(value) {
  const preset = value.startsWith('mine:') ? savedPresets().find((p) => p.name === value.slice(5)) : COLOR_PRESETS[Number(value)];
  return preset && preset.colors;
}

function matches(value) {
  const colors = presetColors(value);
  return Boolean(colors) && Object.keys(colors).every((key) => colors[key] === get(key));
}

function showPresets() {
  const before = presetSelect.value;
  presetSelect.replaceChildren(
    option('', 'Custom'),
    group('Built in', COLOR_PRESETS.map((p, i) => option(String(i), p.name))),
  );
  if (savedPresets().length) presetSelect.append(group('Mine', savedPresets().map((p) => option('mine:' + p.name, p.name))));
  // Saved presets are more specific than built-in ones, so prefer them.
  const values = [...presetSelect.options].map((o) => o.value).filter(Boolean).reverse();
  presetSelect.value = before && matches(before) ? before : values.find(matches) || '';

  const mine = presetSelect.value.startsWith('mine:');
  $('preset-delete').hidden = !mine;
  $('preset-delete').textContent = mine ? 'Delete the preset “' + presetSelect.value.slice(5) + '”' : '';
}

function storePresets(presets) {
  globalSettings = { ...globalSettings, presets };
  send('setGlobalSettings', globalSettings);
  // OpenDeck answers this to the panels of all buttons, so they get the new list too.
  send('getGlobalSettings');
  showPresets();
}

function savePreset() {
  const input = $('preset-name');
  const name = input.value.trim();
  if (!name) {
    input.focus();
    return;
  }
  const colors = Object.fromEntries(COLOR_KEYS.map((key) => [key, get(key)]));
  const others = savedPresets().filter((p) => p.name !== name);
  input.value = '';
  storePresets([...others, { name, colors }]);
  presetSelect.value = 'mine:' + name;
  showPresets();
}

// ---- Status from the plugin ----

function showMessage(lines) {
  message.replaceChildren(...lines.map((html) => {
    const p = document.createElement('p');
    p.innerHTML = html;
    return p;
  }));
  message.hidden = false;
}

function showStatus(status) {
  // This also arrives after every change, so leave the list alone while it is the same or being typed in.
  const list = status.devices || [];
  if (JSON.stringify(list) !== JSON.stringify(devices)) {
    devices = list;
    if (deviceList.contains(document.activeElement)) listChanged = true;
    else fillDevices();
  }
  $('path').textContent = status.path || '';
  message.hidden = true;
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
  statusPath.value = get('statusPath');
  if (statusPath.value) $('advanced').open = true;
  showSettings();
  fillDevices();

  websocket = new WebSocket('ws://127.0.0.1:' + inPort);
  websocket.onopen = () => {
    websocket.send(JSON.stringify({ event: inRegisterEvent, uuid: inUUID }));
    send('getGlobalSettings');
    send('sendToPlugin', { event: 'refresh' });
  };
  websocket.onmessage = (event) => {
    const data = JSON.parse(event.data);
    if (data.event === 'sendToPropertyInspector' && data.payload && data.payload.event === 'status') showStatus(data.payload);
    if (data.event === 'didReceiveGlobalSettings') {
      globalSettings = (data.payload && data.payload.settings) || {};
      showPresets();
    }
  };
}

// ---- Changes ----

for (const control of controls) {
  control.addEventListener('input', () => {
    let value = control.value;
    if (control.type === 'checkbox') value = control.checked;
    if (control.type === 'range' || control.type === 'number') {
      value = Number(control.value);
      // Skip half-typed numbers.
      if (control.value === '' || !control.validity.valid) return;
    }
    const changes = { [control.dataset.setting]: value };
    if (control.id === 'device-mode' && value === 'several' && !get('devices').length) {
      // Start the list with the device the button already shows.
      const device = devices.find(same(get('device'))) || (get('device') ? { key: get('device'), name: get('deviceName') } : devices[0]);
      if (device) changes.devices = [{ key: device.key, name: device.name }];
    }
    set(changes);
    if (control.id === 'device-mode') fillDevices();
  });
  // Put back the saved number if what was typed isn't one the button can use.
  if (control.type === 'number') control.addEventListener('blur', () => showSettings());
}
for (const auto of document.querySelectorAll('[data-auto]')) {
  const start = Number(controls.find((c) => c.dataset.setting === auto.dataset.auto).dataset.start);
  auto.addEventListener('change', () => set({ [auto.dataset.auto]: auto.checked ? 0 : start }));
}
deviceSelect.addEventListener('change', () => {
  const selected = devices.find(same(deviceSelect.value));
  // Keep the remembered name when the chosen device isn't reported right now.
  const changes = { device: deviceSelect.value };
  if (selected) changes.deviceName = selected.name;
  else if (!deviceSelect.value) changes.deviceName = '';
  set(changes);
  fillDevices();
});
// Saving makes the plugin re-read the file and send the device list again.
statusPath.addEventListener('change', () => set({ statusPath: statusPath.value.trim() }));
// Show the devices that arrived while a name was being typed.
deviceList.addEventListener('focusout', () => setTimeout(() => {
  if (listChanged && !deviceList.contains(document.activeElement)) fillDevices();
}, 200));
$('refresh').addEventListener('click', () => send('sendToPlugin', { event: 'refresh' }));

shapeSelect.replaceChildren(option('-1', 'Custom'), ...RING_SHAPES.map((s, i) => option(String(i), s.name)));
shapeSelect.addEventListener('change', () => {
  const shape = RING_SHAPES[Number(shapeSelect.value)];
  if (shape) set({ startAngle: shape.startAngle, endAngle: shape.endAngle, counterclockwise: false });
});

presetSelect.addEventListener('change', () => {
  const colors = presetColors(presetSelect.value);
  if (colors) set({ ...colors });
});
$('preset-save').addEventListener('click', savePreset);
$('preset-name').addEventListener('keydown', (event) => { if (event.key === 'Enter') savePreset(); });
$('preset-delete').addEventListener('click', () => {
  const name = presetSelect.value.slice(5);
  storePresets(savedPresets().filter((p) => p.name !== name));
});

showSettings();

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
  deviceColors: [],   // [{ key, name, colors }]: colors for one device, on a button with more than one
  show: 'cycle',
  press: 'next',
  seconds: 10,
  skipOffline: true,
  showName: true,
  statusPath: '',     // folder (or status.json) of a portable HaloBattery ("" = the default)

  colorMode: 'status',
  color: '#0a84ff',
  warnLow: false,
  colorLevels: [],    // [{ at, color, flash }], from high to low
  colorEmpty: '#ff3b30', // the three colors from before colorLevels, used while that is empty
  colorHalf: '#ffd60a',
  colorFull: '#34c759',
  levelSpacing: 'even', // only used by this page, which keeps the percentages evenly spaced
  levelSteps: false,
  gradient: true,
  flashSeconds: 1,
  flashWhole: false,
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
  nameOverlap: false,
};

// What a saved preset, and a device with its own colors, holds.
const COLOR_KEYS = ['colorMode', 'color', 'warnLow', 'colorLevels', 'levelSpacing', 'levelSteps', 'gradient', 'flashSeconds',
  'flashWhole', 'colorNumber', 'colorName', 'numberColor', 'nameColor', 'trackColor', 'backgroundColor'];

let websocket = null;
let context = null;
let settings = {};
let devices = [];
let globalSettings = {};
let saveTimer = null;
let colorTarget = null; // the device whose colors are being changed, or null for the button's own
let levelsShown = ''; // the levels the list was built for
let listChanged = false; // new devices arrived while a name was being typed

const $ = (id) => document.getElementById(id);
const controls = [...document.querySelectorAll('[data-setting]')];
const deviceSelect = $('device');
const deviceList = $('device-list');
const statusPath = $('status-path');
const message = $('message');
const presetSelect = $('preset');
const shapeSelect = $('ring-shape');

const same = (key) => (entry) => entry.key === key;
const reported = (key) => devices.some(same(key));

// The entry saved for a device: by key, or by name if the entry's own key is no longer reported.
function savedFor(entries, device) {
  return entries.find(same(device.key)) || entries.find((e) => device.name && e.name === device.name && !reported(e.key));
}

// Reads a setting from the button's settings or a set of colors, with the default if it isn't there.
function read(from, name) {
  if (name === 'colorLevels' && !(from.colorLevels || []).length) {
    return [['colorFull', 100], ['colorHalf', 50], ['colorEmpty', 0]].map(([key, at]) => ({ at, color: read(from, key), flash: false }));
  }
  return from[name] === undefined ? DEFAULTS[name] : from[name];
}

const allColors = (from) => Object.fromEntries(COLOR_KEYS.map((key) => [key, read(from, key)]));
const ownColors = () => (colorTarget ? savedFor(read(settings, 'deviceColors'), colorTarget) : undefined);

// Color settings come from the device picked under "Colors for", if it has its own.
function get(name) {
  const own = COLOR_KEYS.includes(name) && ownColors();
  return read(own ? own.colors : settings, name);
}

function send(event, payload) {
  if (websocket && websocket.readyState === WebSocket.OPEN) websocket.send(JSON.stringify({ event, context, payload }));
}

// Dragging a slider makes many changes, so wait a moment and save them together.
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => send('setSettings', settings), 100);
}

function set(changes) {
  const own = ownColors();
  const isOwn = (key) => own && COLOR_KEYS.includes(key);
  const pick = (test) => Object.fromEntries(Object.entries(changes).filter(([key]) => test(key)));
  Object.assign(settings, pick((key) => !isOwn(key)));
  if (own) Object.assign(own.colors, pick(isOwn));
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
  $('device-field').hidden = mode !== 'one';
  $('multi').hidden = mode === 'one';
  // The wait matters when cycling, or when a press shows another device for a while.
  const follows = show === 'lowest' || show === 'soonest';
  $('seconds-row').hidden = !(show === 'cycle' || (follows && press !== 'refresh'));
  $('seconds-label').textContent = follows ? 'Seconds before going back after a press' : 'Seconds for each device';
  $('time-hint').hidden = show !== 'soonest' && press !== 'soonest';
  $('name-options').hidden = !get('showName');
  for (const part of document.querySelectorAll('[data-mode]')) part.hidden = part.dataset.mode !== get('colorMode');
  const style = get('ringStyle');
  const toEdges = style === 'outward' || style === 'both';
  $('ring-width-row').hidden = style === 'inward' || style === 'both';
  $('name-overlap').hidden = !toEdges || get('namePosition') !== 'below';
  $('name-behind').value = get('nameOverlap') ? 'fill' : 'keep';
  document.querySelector('[data-center]').hidden = get('centerText') === 'none';

  showColorTarget();
  showLevels();
  showPresets();
  const shape = get('counterclockwise') ? -1
    : RING_SHAPES.findIndex((s) => s.startAngle === get('startAngle') % 360 && s.endAngle === get('endAngle') % 360);
  shapeSelect.value = String(shape);
}

// ---- Devices ----

function customName(device) {
  return savedFor(get('names'), device);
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

  if (index >= 0) {
    const up = document.createElement('button');
    up.type = 'button';
    up.className = 'link move';
    // Keeps its space, so the name boxes line up.
    if (index === 0) up.style.visibility = 'hidden';
    up.textContent = '↑';
    up.title = 'Move up';
    up.setAttribute('aria-label', 'Move ' + (device.name || device.key) + ' up');
    up.addEventListener('click', () => {
      const moved = [...picked];
      [moved[index - 1], moved[index]] = [moved[index], moved[index - 1]];
      set({ devices: moved });
      fillDevices();
    });
    row.append(up, nameInput(device));
  }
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

// ---- Colors for one device ----

function showColorTarget() {
  const mode = get('deviceMode');
  if (mode === 'one') colorTarget = null;
  const list = mode === 'all' ? [...devices] : get('devices').map((p) => devices.find(same(p.key)) || p);
  if (mode === 'all') list.push(...get('deviceColors').filter((c) => !list.some((d) => savedFor([c], d))));
  if (colorTarget && !list.some(same(colorTarget.key))) colorTarget = null;

  const own = (device) => savedFor(get('deviceColors'), device);
  $('color-target').replaceChildren(
    option('', list.some(own) ? 'All other devices' : 'All devices'),
    ...list.map((d) => option('device:' + d.key, (d.name || d.key) + (own(d) ? ' (own colors)' : ''))),
  );
  $('color-target').value = colorTarget ? 'device:' + colorTarget.key : '';
  $('color-target-field').hidden = mode === 'one';
  $('own-colors-field').hidden = !colorTarget;
  $('own-colors').checked = Boolean(ownColors());
  $('color-options').hidden = Boolean(colorTarget) && !ownColors();
}

$('color-target').addEventListener('change', (event) => {
  const key = event.target.value.slice('device:'.length);
  colorTarget = event.target.value
    ? devices.find(same(key)) || [...get('devices'), ...get('deviceColors')].find(same(key)) : null;
  showSettings();
});
$('own-colors').addEventListener('change', (event) => {
  const others = get('deviceColors').filter((c) => c !== ownColors());
  if (event.target.checked) {
    // Start from the button's colors.
    const colors = structuredClone(allColors(settings));
    others.push({ key: colorTarget.key, name: colorTarget.name, colors });
  }
  set({ deviceColors: others });
});

// ---- Color levels ----

const MOST_LEVELS = 12;

// Even spacing. When blending, the lowest color is at 0%. In steps, each color gets an equal share.
function spaced(levels, steps) {
  const parts = steps ? levels.length : levels.length - 1;
  return levels.map((l, i) => ({ ...l, at: Math.round(100 - (100 * i) / parts) }));
}

function setLevels(levels, other = {}) {
  const now = { levelSpacing: get('levelSpacing'), levelSteps: get('levelSteps'), ...other };
  const sorted = [...levels].sort((a, b) => b.at - a.at);
  set({ ...other, colorLevels: now.levelSpacing === 'even' ? spaced(levels, now.levelSteps) : sorted });
}

function levelRow(level, index, count) {
  const row = document.createElement('div');
  row.className = 'level';
  // Changes that leave the list as it is don't rebuild it, or the color picker would close.
  const change = (changes) => {
    const levels = get('colorLevels').map((l, i) => (i === index ? { ...l, ...changes } : l));
    levelsShown = levelState(levels);
    set({ colorLevels: levels });
  };
  const input = (type, label) => {
    const i = document.createElement('input');
    i.type = type;
    i.setAttribute('aria-label', label + ', level ' + (index + 1));
    return i;
  };

  const color = input('color', 'Color');
  color.value = level.color;
  color.addEventListener('input', () => change({ color: color.value }));

  const at = input('number', 'Percentage');
  Object.assign(at, { min: 0, max: 100, value: level.at, disabled: get('levelSpacing') === 'even' });
  at.addEventListener('input', () => { if (at.value !== '' && at.validity.valid) change({ at: Number(at.value) }); });
  // Sort when done typing.
  at.addEventListener('change', () => {
    levelsShown = '';
    setLevels(get('colorLevels'));
  });

  const flashLabel = document.createElement('label');
  flashLabel.className = 'check';
  const flash = input('checkbox', 'Flash');
  flash.checked = level.flash;
  flash.addEventListener('input', () => change({ flash: flash.checked }));
  flashLabel.append(flash, ' Flash');

  const remove = document.createElement('button');
  remove.type = 'button';
  remove.className = 'link';
  remove.textContent = '×';
  remove.title = 'Remove';
  remove.setAttribute('aria-label', 'Remove level ' + (index + 1));
  remove.hidden = count <= 2;
  remove.addEventListener('click', () => setLevels(get('colorLevels').filter((_, i) => i !== index)));

  row.append(color, at, '%', flashLabel, remove);
  return row;
}

// What the list has to be rebuilt for.
const levelState = (levels) => JSON.stringify([levels, get('levelSpacing'), colorTarget && colorTarget.key]);

function showLevels() {
  const levels = get('colorLevels');
  const steps = get('levelSteps');
  $('level-steps').value = steps ? 'steps' : 'blend';
  $('level-add').disabled = levels.length >= MOST_LEVELS;
  $('flash-options').hidden = !levels.some((l) => l.flash);
  $('level-hint').textContent = (steps
    ? 'Each color starts at its percentage and stays until the next lower one.'
    : 'The colors blend from each percentage to the next.')
    + ' Flash starts at a level’s percentage and lasts until the next lower level.';
  if (levelsShown === levelState(levels)) return;
  levelsShown = levelState(levels);
  $('levels').replaceChildren(...levels.map((l, i) => levelRow(l, i, levels.length)));
}

$('level-steps').addEventListener('change', (event) => setLevels(get('colorLevels'), { levelSteps: event.target.value === 'steps' }));
$('level-spacing').addEventListener('change', () => setLevels(get('colorLevels')));
$('level-add').addEventListener('click', () => {
  const levels = get('colorLevels');
  const last = levels[levels.length - 1];
  // Split the widest gap, so the new level has room.
  let gap = 0;
  for (let i = 1; i < levels.length - 1; i++) {
    if (levels[i].at - levels[i + 1].at > levels[gap].at - levels[gap + 1].at) gap = i;
  }
  const between = Math.round((levels[gap].at + levels[gap + 1].at) / 2);
  if (get('levelSpacing') === 'even') setLevels([...levels, { ...last }]);
  else setLevels([...levels.slice(0, gap + 1), { ...levels[gap + 1], at: between, flash: false }, ...levels.slice(gap + 1)]);
});

// ---- Presets ----

const savedPresets = () => (Array.isArray(globalSettings.presets) ? globalSettings.presets : []);

function presetColors(value) {
  const preset = value.startsWith('mine:') ? savedPresets().find((p) => p.name === value.slice(5)) : COLOR_PRESETS[Number(value)];
  if (!preset) return undefined;
  // Presets saved by an earlier version don't have every setting.
  return value.startsWith('mine:') ? allColors(preset.colors) : preset.colors;
}

function matches(value) {
  const colors = presetColors(value);
  return Boolean(colors) && Object.keys(colors).every((key) => JSON.stringify(colors[key]) === JSON.stringify(get(key)));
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
  const own = ownColors();
  const colors = allColors(own ? own.colors : settings);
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
    showColorTarget();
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
$('name-behind').addEventListener('change', (event) => set({ nameOverlap: event.target.value === 'fill' }));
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
  if (colors) set(structuredClone(colors));
});
$('preset-save').addEventListener('click', savePreset);
$('preset-name').addEventListener('keydown', (event) => { if (event.key === 'Enter') savePreset(); });
$('preset-delete').addEventListener('click', () => {
  const name = presetSelect.value.slice(5);
  storePresets(savedPresets().filter((p) => p.name !== name));
});

showSettings();

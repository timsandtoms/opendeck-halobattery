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
  icon: 'none',
  iconSize: 0,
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
const presetList = $('presets');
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

const currentColors = () => {
  const own = ownColors();
  return allColors(own ? own.colors : settings);
};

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
  // There is less room in place of the name.
  $('icon-size').max = get('icon') === 'name' ? 50 : 80;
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
  const icon = get('icon');
  $('icon-size-row').hidden = icon === 'none';
  $('icon-center-hint').hidden = icon !== 'center';
  $('icon-name-hint').hidden = icon !== 'name';
  // An icon in place of the name uses the name's position.
  $('show-name').hidden = icon === 'name';
  $('name-options').hidden = !get('showName') && icon !== 'name';
  for (const part of document.querySelectorAll('[data-name-size]')) part.hidden = icon === 'name';
  for (const part of document.querySelectorAll('[data-mode]')) part.hidden = part.dataset.mode !== get('colorMode');
  const style = get('ringStyle');
  const toEdges = style === 'outward' || style === 'both';
  $('ring-width-row').hidden = style === 'inward' || style === 'both';
  $('name-overlap').hidden = !toEdges || get('namePosition') === 'inside';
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

// The ring's colors from 100% on the left to 0% on the right.
function gradient(colors) {
  // Without levels: the ring's color, then the warnings. HaloBattery sets where those start for each
  // device; this shows them for an alert at 15%.
  const main = colors.colorMode === 'single' ? colors.color : '#f4f4f5';
  const warns = colors.colorMode === 'status' || colors.warnLow;
  const plain = [{ at: 100, color: main }, ...(warns ? [{ at: 25, color: '#ffb340' }, { at: 15, color: '#ff453a' }] : [])];
  const levels = colors.colorMode === 'level' ? colors.colorLevels : plain;
  const steps = colors.colorMode !== 'level' || colors.levelSteps;

  // Levels can be out of order while one is being dragged past another.
  const sorted = [...levels].sort((x, y) => y.at - x.at);
  const stops = sorted.map((l, i) => {
    const start = i === 0 ? 0 : 100 - l.at;
    const end = i === sorted.length - 1 ? 100 : 100 - sorted[i + 1].at;
    return steps ? `${l.color} ${start}% ${end}%` : `${l.color} ${100 - l.at}%`;
  });
  return `linear-gradient(to right, ${stops.join(', ')})`;
}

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

// The color between two others: t = 0 is the first, 1 the second.
function mix(a, b, t) {
  const part = (color, i) => parseInt(color.slice(1 + 2 * i, 3 + 2 * i), 16);
  return '#' + [0, 1, 2].map((i) => Math.round(part(a, i) + (part(b, i) - part(a, i)) * t).toString(16).padStart(2, '0')).join('');
}

// Adds a level at a percentage, in the color the blend has there.
function addLevel(at) {
  const levels = get('colorLevels');
  if (levels.length >= MOST_LEVELS) return;
  const next = levels.findIndex((l) => l.at < at);
  const index = next < 0 ? levels.length : next;
  const lower = levels[index];
  const upper = levels[index - 1];
  const color = upper && lower ? mix(lower.color, upper.color, (at - lower.at) / (upper.at - lower.at)) : (upper || lower).color;
  insertLevel(index, { at, color, flash: (upper || lower).flash });
}

function insertLevel(index, level) {
  const levels = get('colorLevels');
  setLevels([...levels.slice(0, index), level, ...levels.slice(index)]);
  levelParts[index].color.focus();
}

// The percentage for a new level after this one, or null if there is no room.
function roomAfter(index) {
  const levels = get('colorLevels');
  if (levels.length >= MOST_LEVELS) return null;
  const { at } = levels[index];
  const below = levels[index + 1];
  if (get('levelSpacing') === 'even') return below ? (at + below.at) / 2 : at;
  if (!below) return at > 0 ? Math.floor(at / 2) : null;
  return at - below.at > 1 ? Math.round((at + below.at) / 2) : null;
}

let levelParts = []; // for each level: { row, marker, color, at, add }

// Changes one level without rebuilding the list, or the color picker would close and a drag would stop.
function changeLevel(index, changes) {
  const levels = get('colorLevels').map((l, i) => (i === index ? { ...l, ...changes } : l));
  levelsShown = levelState(levels);
  set({ colorLevels: levels });
}

// Puts the levels in order after one was moved or typed.
function sortLevels() {
  const levels = get('colorLevels');
  if (levels.every((l, i) => i === 0 || levels[i - 1].at >= l.at)) return;
  const selected = levels[levelParts.findIndex((p) => p.row.classList.contains('selected'))];
  setLevels(levels);
  if (selected) selectLevel(get('colorLevels').findIndex((l) => l.at === selected.at && l.color === selected.color));
}

function selectLevel(index) {
  levelParts.forEach(({ row, marker }, i) => {
    row.classList.toggle('selected', i === index);
    marker.classList.toggle('selected', i === index);
  });
}

function buildLevel(level, index, count) {
  const label = (text) => text + ', level ' + (index + 1);
  const input = (type, text) => {
    const i = document.createElement('input');
    i.type = type;
    i.setAttribute('aria-label', label(text));
    return i;
  };
  const button = (text, title, onClick) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'link';
    b.textContent = text;
    b.title = title;
    b.setAttribute('aria-label', label(title));
    b.addEventListener('click', onClick);
    return b;
  };

  const color = input('color', 'Color');
  color.addEventListener('input', () => changeLevel(index, { color: color.value }));

  const at = input('number', 'Percentage');
  Object.assign(at, { min: 0, max: 100, disabled: get('levelSpacing') === 'even' });
  at.addEventListener('input', () => { if (at.value !== '' && at.validity.valid) changeLevel(index, { at: Number(at.value) }); });
  at.addEventListener('change', () => {
    at.value = get('colorLevels')[index].at;
    sortLevels();
  });

  const flashLabel = document.createElement('label');
  flashLabel.className = 'check';
  const flash = input('checkbox', 'Flash');
  flash.checked = level.flash;
  flash.addEventListener('input', () => changeLevel(index, { flash: flash.checked }));
  flashLabel.append(flash, ' Flash');

  const add = button('+', 'Add a level after this one', () => {
    const levels = get('colorLevels');
    const below = levels[index + 1];
    insertLevel(index + 1, {
      at: roomAfter(index),
      color: below ? mix(levels[index].color, below.color, 0.5) : levels[index].color,
      flash: levels[index].flash,
    });
  });
  const remove = button('×', 'Remove this level', () => setLevels(get('colorLevels').filter((_, i) => i !== index)));
  remove.disabled = count <= 2;

  const row = document.createElement('div');
  row.className = 'level';
  row.append(color, at, '%', flashLabel, add, remove);
  row.addEventListener('focusin', () => selectLevel(index));

  const marker = document.createElement('button');
  marker.type = 'button';
  marker.className = 'marker';
  marker.setAttribute('role', 'slider');
  marker.setAttribute('aria-label', label('Percentage'));
  marker.setAttribute('aria-valuemin', 0);
  marker.setAttribute('aria-valuemax', 100);
  marker.addEventListener('focus', () => selectLevel(index));
  marker.addEventListener('blur', () => { if (!drag) sortLevels(); });
  marker.addEventListener('keydown', (event) => {
    // The bar runs from 100% on the left to 0% on the right.
    const step = { ArrowLeft: 1, ArrowUp: 1, ArrowRight: -1, ArrowDown: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    moveLevel(index, get('colorLevels')[index].at + step);
    levelParts[index].marker.focus();
  });
  return { row, marker, color, at, add };
}

// Moves a level by hand, so the percentages are no longer evenly spaced.
function moveLevel(index, at) {
  if (get('levelSpacing') === 'even') {
    set({ levelSpacing: 'exact' });
    selectLevel(index);
  }
  changeLevel(index, { at: Math.min(100, Math.max(0, Math.round(at))) });
}

// What the list has to be rebuilt for.
const levelState = (levels) => JSON.stringify([levels, get('levelSpacing'), colorTarget && colorTarget.key]);

function showLevels() {
  const levels = get('colorLevels');
  const steps = get('levelSteps');
  const even = get('levelSpacing') === 'even';
  const full = levels.length >= MOST_LEVELS;
  $('level-steps').value = steps ? 'steps' : 'blend';
  $('flash-options').hidden = !levels.some((l) => l.flash);
  $('level-bar').classList.toggle('full', full);
  $('level-bar-hint').textContent = (full ? 'This is the most levels a button can have.' : 'Click the bar to add a level there, or + to add one after another.')
    + (even ? ' Drag a marker to choose the percentages yourself.' : ' Drag a marker to move a level.');
  $('level-hint').textContent = (steps
    ? 'Each color starts at its percentage and stays until the next lower one.'
    : 'The colors blend from each percentage to the next.')
    + ' Flash starts at a level’s percentage and lasts until the next lower level.';

  if (levelsShown !== levelState(levels)) {
    levelsShown = levelState(levels);
    levelParts = levels.map((l, i) => buildLevel(l, i, levels.length));
    $('levels').replaceChildren(...levelParts.map((p) => p.row));
    $('level-track').replaceChildren(...levelParts.map((p) => p.marker));
  }
  levels.forEach((level, i) => {
    const { marker, color, at, add } = levelParts[i];
    marker.style.left = (100 - level.at) + '%';
    marker.style.background = level.color;
    marker.dataset.at = level.at;
    marker.setAttribute('aria-valuenow', level.at);
    color.value = level.color;
    if (at !== document.activeElement) at.value = level.at;
    add.disabled = roomAfter(i) === null;
  });

  $('level-track').style.background = gradient(currentColors());
}

$('level-steps').addEventListener('change', (event) => setLevels(get('colorLevels'), { levelSteps: event.target.value === 'steps' }));
$('level-spacing').addEventListener('change', () => setLevels(get('colorLevels')));

let drag = null; // { index, x, moved } while the mouse is down on the bar; no index when not on a marker

function barPercentage(event) {
  const track = $('level-track').getBoundingClientRect();
  return Math.min(100, Math.max(0, Math.round(100 - (100 * (event.clientX - track.left)) / track.width)));
}

$('level-bar').addEventListener('pointerdown', (event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  const index = levelParts.findIndex((p) => p.marker === event.target);
  // Keep getting the mouse's moves when it leaves the bar.
  $('level-bar').setPointerCapture(event.pointerId);
  drag = { index, x: event.clientX, moved: false };
  if (index >= 0) levelParts[index].marker.focus();
});
$('level-bar').addEventListener('pointermove', (event) => {
  // A click with a small wobble isn't a drag.
  if (!drag || (!drag.moved && Math.abs(event.clientX - drag.x) < 4)) return;
  drag.moved = true;
  if (drag.index >= 0) moveLevel(drag.index, barPercentage(event));
});
function endDrag(event) {
  if (!drag) return;
  const { index, moved } = drag;
  drag = null;
  if (index >= 0) sortLevels();
  else if (!moved && event.type === 'pointerup') {
    const at = barPercentage(event);
    const existing = get('colorLevels').findIndex((l) => l.at === at);
    if (existing >= 0) levelParts[existing].color.focus();
    else addLevel(at);
  }
}
$('level-bar').addEventListener('pointerup', endDrag);
$('level-bar').addEventListener('pointercancel', endDrag);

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

let presetValue = ''; // the preset the colors match, or ''
let presetsShown = ''; // the saved presets the list was built for

function presetButton(value, name) {
  const colors = presetColors(value);
  const bar = document.createElement('span');
  bar.style.background = gradient(colors);
  const swatch = document.createElement('span');
  swatch.className = 'swatch';
  swatch.style.background = colors.backgroundColor;
  swatch.append(bar);
  const label = document.createElement('span');
  label.className = 'name';
  label.textContent = name;

  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'preset';
  button.title = name;
  button.dataset.value = value;
  button.append(swatch, label);
  button.addEventListener('click', () => {
    presetValue = value;
    set(structuredClone(presetColors(value)));
  });
  return button;
}

function showPresets() {
  const mine = savedPresets();
  if (!presetList.children.length || presetsShown !== JSON.stringify(mine)) {
    presetsShown = JSON.stringify(mine);
    const heading = document.createElement('h3');
    heading.textContent = 'Saved by you';
    presetList.replaceChildren(
      ...COLOR_PRESETS.map((p, i) => presetButton(String(i), p.name)),
      ...(mine.length ? [heading, ...mine.map((p) => presetButton('mine:' + p.name, p.name))] : []),
    );
  }
  const buttons = [...presetList.querySelectorAll('.preset')];
  // Saved presets are more specific than built-in ones, so prefer them.
  if (!matches(presetValue)) presetValue = buttons.map((b) => b.dataset.value).reverse().find(matches) || '';
  for (const button of buttons) button.setAttribute('aria-pressed', button.dataset.value === presetValue);

  const isMine = presetValue.startsWith('mine:');
  $('preset-delete').hidden = !isMine;
  $('preset-delete').textContent = isMine ? 'Delete the preset “' + presetValue.slice(5) + '”' : '';
  $('color-preview').hidden = get('colorMode') === 'level';
  $('color-preview').style.background = gradient(currentColors());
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
  const colors = currentColors();
  const others = savedPresets().filter((p) => p.name !== name);
  input.value = '';
  presetValue = 'mine:' + name;
  storePresets([...others, { name, colors }]);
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

$('preset-save').addEventListener('click', savePreset);
$('preset-name').addEventListener('keydown', (event) => { if (event.key === 'Enter') savePreset(); });
$('preset-delete').addEventListener('click', () => {
  const name = presetValue.slice(5);
  storePresets(savedPresets().filter((p) => p.name !== name));
});

showSettings();

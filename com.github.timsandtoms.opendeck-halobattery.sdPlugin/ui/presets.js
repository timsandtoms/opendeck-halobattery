'use strict';
/*
 * The color presets and ring shapes offered in the settings panel. Choosing one copies its settings
 * to the button. To add one, copy an entry and change it; the names are the ones in battery.js.
 */

const DARK = { numberColor: '#f4f4f5', nameColor: '#d1d1d6', trackColor: '#2c2c2e', backgroundColor: '#000000' };

// One color for every battery level.
const single = (color) => ({ ...DARK, colorMode: 'single', color, warnLow: false });

// Colors from full to empty that blend, evenly spaced.
const blend = (...colors) => ({
  ...DARK, colorMode: 'level', levelSpacing: 'even', levelSteps: false,
  colorLevels: colors.map((color, i) => ({ at: Math.round(100 - (100 * i) / (colors.length - 1)), color, flash: false })),
});

// Colors at chosen percentages: [percentage, color], or [percentage, color, true] to flash.
const exact = (levelSteps, ...levels) => ({
  ...DARK, colorMode: 'level', levelSpacing: 'exact', levelSteps,
  colorLevels: levels.map(([at, color, flash = false]) => ({ at, color, flash })),
});

// eslint-disable-next-line no-unused-vars
const COLOR_PRESETS = [
  { name: 'Default (white)', colors: { ...DARK, colorMode: 'status' } },
  { name: 'Green, yellow, red', colors: blend('#34c759', '#ffd60a', '#ff3b30') },
  {
    name: 'Green, low alert',
    colors: exact(true, [100, '#34c759'], [20, '#ffd60a'], [15, '#ff9500'], [10, '#ff3b30'], [5, '#ff3b30', true]),
  },
  { name: 'Color-blind friendly', colors: blend('#56b4e9', '#f0e442', '#d55e00') },
  {
    name: 'Light background',
    colors: {
      ...blend('#248a3d', '#b27b00', '#d70015'),
      numberColor: '#1c1c1e', nameColor: '#3a3a3c', trackColor: '#d1d1d6', backgroundColor: '#f2f2f7',
    },
  },

  // Like the palettes of thermal cameras: a full battery is hot, an empty one is cold.
  { name: 'White hot', colors: { ...blend('#ffffff', '#6e6e73'), trackColor: '#1c1c1e' } },
  {
    name: 'Black hot',
    colors: {
      ...blend('#000000', '#85858b'),
      numberColor: '#1c1c1e', nameColor: '#3a3a3c', trackColor: '#d1d1d6', backgroundColor: '#f2f2f7',
    },
  },
  { name: 'White hot, red alert', colors: exact(false, [100, '#ffffff'], [25, '#a0a0a5'], [20, '#ff9500'], [10, '#ff3b30']) },
  { name: 'Ironbow', colors: blend('#fff3b0', '#ffb000', '#f0562b', '#c2188b', '#7a3fd0') },
  { name: 'Lava', colors: blend('#fff1a8', '#ff9f0a', '#f03a17', '#b8232f') },
  { name: 'Arctic', colors: blend('#ffe08a', '#f0a030', '#4fb3e8', '#4a63e0') },
  {
    name: 'Night vision',
    colors: {
      ...blend('#8dff9a', '#2a9d46'),
      numberColor: '#b6ffbe', nameColor: '#7fd68a', trackColor: '#0c3018', backgroundColor: '#00120a',
    },
  },

  // Rainbow runs from blue to red, so that red still means empty.
  { name: 'Rainbow', colors: blend('#5e7bff', '#32c5e6', '#34c759', '#ffd60a', '#ff3b30') },
  { name: 'Viridis', colors: blend('#fde725', '#5ec962', '#21918c', '#5470bd') },
  { name: 'Ocean', colors: blend('#63e6be', '#22b8cf', '#4c6ef5') },
  { name: 'Sunset', colors: blend('#ffb347', '#ff4d8d', '#8a45f8') },
  { name: 'Ice blue', colors: single('#64d2ff') },
  { name: 'Purple', colors: single('#bf5af2') },
];

// eslint-disable-next-line no-unused-vars
const RING_SHAPES = [
  { name: 'Full circle from the top', startAngle: 0, endAngle: 0 },
  { name: 'Full circle from the bottom', startAngle: 180, endAngle: 180 },
  { name: 'Gauge, open at the bottom', startAngle: 225, endAngle: 135 },
  { name: 'Half circle, top', startAngle: 270, endAngle: 90 },
  { name: 'Half circle, left', startAngle: 180, endAngle: 0 },
];

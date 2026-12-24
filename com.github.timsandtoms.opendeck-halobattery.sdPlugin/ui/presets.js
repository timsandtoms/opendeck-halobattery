'use strict';
/*
 * The color presets and ring shapes offered in the settings panel. Choosing one copies its settings
 * to the button. To add one, copy an entry and change it; the names are the ones in battery.js.
 */

const DARK = { numberColor: '#f4f4f5', nameColor: '#d1d1d6', trackColor: '#2c2c2e', backgroundColor: '#000000' };

// eslint-disable-next-line no-unused-vars
const COLOR_PRESETS = [
  { name: 'White with warnings (default)', colors: { ...DARK, colorMode: 'status' } },
  { name: 'Green, yellow, red', colors: { ...DARK, colorMode: 'level', colorFull: '#34c759', colorHalf: '#ffd60a', colorEmpty: '#ff3b30' } },
  { name: 'Color-blind friendly', colors: { ...DARK, colorMode: 'level', colorFull: '#56b4e9', colorHalf: '#f0e442', colorEmpty: '#d55e00' } },
  { name: 'Ocean', colors: { ...DARK, colorMode: 'level', colorFull: '#63e6be', colorHalf: '#22b8cf', colorEmpty: '#4263eb' } },
  { name: 'Sunset', colors: { ...DARK, colorMode: 'level', colorFull: '#ffb347', colorHalf: '#ff4d8d', colorEmpty: '#7b2ff7' } },
  { name: 'Ice blue', colors: { ...DARK, colorMode: 'single', color: '#64d2ff', warnLow: false } },
  { name: 'Purple', colors: { ...DARK, colorMode: 'single', color: '#bf5af2', warnLow: false } },
  {
    name: 'Light background',
    colors: {
      colorMode: 'level', colorFull: '#248a3d', colorHalf: '#e0a800', colorEmpty: '#d70015',
      numberColor: '#1c1c1e', nameColor: '#3a3a3c', trackColor: '#d1d1d6', backgroundColor: '#f2f2f7',
    },
  },
];

// eslint-disable-next-line no-unused-vars
const RING_SHAPES = [
  { name: 'Full circle from the top', startAngle: 0, endAngle: 0 },
  { name: 'Full circle from the bottom', startAngle: 180, endAngle: 180 },
  { name: 'Gauge, open at the bottom', startAngle: 225, endAngle: 135 },
  { name: 'Half circle, top', startAngle: 270, endAngle: 90 },
  { name: 'Half circle, left', startAngle: 180, endAngle: 0 },
];

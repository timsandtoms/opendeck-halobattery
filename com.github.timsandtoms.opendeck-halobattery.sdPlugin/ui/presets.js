'use strict';
/*
 * The color presets and ring shapes offered in the settings panel. Choosing one copies its settings
 * to the button. To add one, copy an entry and change it; the names are the ones in battery.js.
 */

const DARK = { numberColor: '#f4f4f5', nameColor: '#d1d1d6', trackColor: '#2c2c2e', backgroundColor: '#000000' };

// Color levels, from full to empty.
const level = (at, color, flash = false) => ({ at, color, flash });
const even = (full, half, empty) => ({ levelSpacing: 'even', levelSteps: false, colorLevels: [level(100, full), level(50, half), level(0, empty)] });

// eslint-disable-next-line no-unused-vars
const COLOR_PRESETS = [
  { name: 'White with warnings (default)', colors: { ...DARK, colorMode: 'status' } },
  { name: 'Green, yellow, red', colors: { ...DARK, colorMode: 'level', ...even('#34c759', '#ffd60a', '#ff3b30') } },
  {
    name: 'Green, then warnings from 20%',
    colors: {
      ...DARK, colorMode: 'level', levelSpacing: 'exact', levelSteps: true,
      colorLevels: [level(100, '#34c759'), level(20, '#ffd60a'), level(15, '#ff9500'), level(10, '#ff3b30'), level(5, '#ff3b30', true)],
    },
  },
  { name: 'Color-blind friendly', colors: { ...DARK, colorMode: 'level', ...even('#56b4e9', '#f0e442', '#d55e00') } },
  { name: 'Ocean', colors: { ...DARK, colorMode: 'level', ...even('#63e6be', '#22b8cf', '#4263eb') } },
  { name: 'Sunset', colors: { ...DARK, colorMode: 'level', ...even('#ffb347', '#ff4d8d', '#7b2ff7') } },
  { name: 'Ice blue', colors: { ...DARK, colorMode: 'single', color: '#64d2ff', warnLow: false } },
  { name: 'Purple', colors: { ...DARK, colorMode: 'single', color: '#bf5af2', warnLow: false } },
  {
    name: 'Light background',
    colors: {
      colorMode: 'level', ...even('#248a3d', '#e0a800', '#d70015'),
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

#!/usr/bin/env node
'use strict';
/*
 * Write THIRD-PARTY-LICENSES.txt, the licenses of the Rust libraries that are compiled into the
 * plugin's program, and of the Lucide icons in it. It goes into the plugin zip, because those licenses
 * ask for it.
 *
 *   node scripts/licenses.js           write the file; run this after changing a library or its version
 *   node scripts/licenses.js --check   only check that it lists the libraries in rust/Cargo.lock
 */
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const root = path.resolve(__dirname, '..');
const plugin = fs.readdirSync(root).find((d) => d.endsWith('.sdPlugin'));
const output = path.join(root, plugin, 'THIRD-PARTY-LICENSES.txt');

const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked',
  '--filter-platform', 'x86_64-pc-windows-msvc', '--manifest-path', path.join(root, 'rust', 'Cargo.toml')],
{ encoding: 'utf8', maxBuffer: 1 << 26, stdio: ['ignore', 'pipe', 'inherit'] }));

// Every library the program needs, leaving out the ones only used to build or test.
const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
const used = new Set();
const queue = [metadata.resolve.root];
while (queue.length) {
  const id = queue.pop();
  if (used.has(id)) continue;
  used.add(id);
  queue.push(...nodes.get(id).deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).map((d) => d.pkg));
}
used.delete(metadata.resolve.root);
const libraries = metadata.packages.filter((p) => used.has(p.id))
  .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
const lucide = fs.readFileSync(path.join(root, 'rust', 'icons', 'LICENSE'), 'utf8').replace(/\r\n/g, '\n').trim();
const title = (p) => p.name + ' ' + p.version;

if (process.argv[2] === '--check') {
  const current = fs.readFileSync(output, 'utf8').replace(/\r\n/g, '\n');
  const lines = new Set(current.split('\n'));
  const missing = libraries.filter((p) => !lines.has('  ' + title(p)));
  if (missing.length) {
    console.error('Not in ' + path.basename(output) + ': ' + missing.map(title).join(', ') + '\nRun: node scripts/licenses.js');
    process.exit(1);
  }
  if (!current.includes(lucide)) {
    console.error('The license in rust/icons is not in ' + path.basename(output) + '.\nRun: node scripts/licenses.js');
    process.exit(1);
  }
  console.log(path.basename(output) + ' lists all ' + libraries.length + ' libraries.');
  process.exit(0);
}

// The MIT license where there is a choice, plus any license that isn't one.
const texts = new Map(); // license text -> library names
for (const p of libraries) {
  const folder = path.dirname(p.manifest_path);
  const files = fs.readdirSync(folder).filter((f) => /^licen[sc]e/i.test(f));
  const mit = files.filter((f) => /mit/i.test(f));
  const chosen = [...(mit.length ? mit : files.filter((f) => /^licen[sc]e(\.\w+)?$/i.test(f))), ...files.filter((f) => /unicode/i.test(f))];
  if (!chosen.length || !/MIT/.test(p.license)) {
    console.error('Check the license of ' + title(p) + ' (' + p.license + ') by hand.');
    process.exit(1);
  }
  for (const file of chosen) {
    const text = fs.readFileSync(path.join(folder, file), 'utf8').replace(/\r\n/g, '\n').replace(/[ \t]+$/gm, '').trim();
    texts.set(text, [...(texts.get(text) || []), title(p)]);
  }
}

const rule = '-'.repeat(80);
texts.set(lucide, ['Lucide icons (https://lucide.dev), the device icons']);
const parts = [...texts].map(([text, names]) => rule + '\n' + names.map((n) => '  ' + n).join('\n') + '\n' + rule + '\n\n' + text + '\n');
fs.writeFileSync(output, `The program in this plugin is written in Rust. It contains the libraries and icons below, and Rust's own
standard library (https://www.rust-lang.org, Copyright (c) The Rust Project Contributors), which is
available under the same MIT license terms or the Apache License 2.0.

${parts.join('\n')}`);
console.log('Wrote ' + path.relative(root, output) + ': ' + libraries.length + ' libraries, ' + texts.size + ' license texts, with the one for the icons.');

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { api } from './common.mjs';
const source = readFileSync(new URL('../../src/lib.rs', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/index.d.ts', import.meta.url), 'utf8');
const code = readFileSync(new URL('../js/index.js', import.meta.url), 'utf8');
const generatedFolder = new URL('../../src/generated/', import.meta.url);
const generatedNames = new Set(readdirSync(generatedFolder).filter((name) => name.endsWith('.rs')).flatMap((name) =>
  [...readFileSync(new URL(name, generatedFolder), 'utf8').matchAll(/pub fn (\w+(?:_f32|_ratio))\(/g)].map((match) => match[1])));
for (const name of source.match(/\b(?:nudft\w+|nufft\w+|polar)\b/g) ?? []) {
  if (generatedNames.has(name)) continue;
  const base = name.replace(/_u$/, '').replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
  assert.ok(types.includes(base), `${name} needs a JavaScript type`);
  assert.equal(typeof api[base], 'function', `${name} needs a JavaScript function`);
}
const planSource = readFileSync(new URL('../../src/plan.rs', import.meta.url), 'utf8');
for (const match of planSource.matchAll(/pub fn (\w+)\(/g)) {
  const name = match[1];
  if (name.startsWith('nufft')) continue;
  const base = name === 'new' ? 'plan1' : name.replace(/_u$/, '').replace(/_([a-z])/g, (_, c) => c.toUpperCase());
  assert.ok(types.includes(base), `${name} needs a type`);
  assert.ok(code.includes(`${base}(`), `${name} needs a function`);
}
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
assert.equal(pkg.name, '@ricemath/nufft');
assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)[1]);
assert.equal(pkg.license, 'MIT OR Apache-2.0');
assert.equal(pkg.private, true);
assert.equal(pkg.exports['.'].types, './index.d.ts');
assert.equal(pkg.exports['.'].import, './index.js');
for (const file of pkg.files) assert.ok(readFileSync(new URL(`../js/${file}`, import.meta.url)).length > 0, file);
for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
  assert.deepEqual(readFileSync(new URL(`../js/${file}`, import.meta.url)), readFileSync(new URL(`../../${file}`, import.meta.url)));
}
console.log('JavaScript public function coverage and package metadata: PASS');

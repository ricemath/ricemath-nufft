import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const source = readFileSync(new URL('../../src/lib.rs', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/index.d.ts', import.meta.url), 'utf8');
for (const name of source.match(/\b(?:nudft\w+|nufft\w+|polar)\b/g) ?? []) {
  const base = name.replace(/_u$/, '').replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
  assert.ok(types.includes(base), `${name} needs a JavaScript type`);
}
console.log('JavaScript public function coverage: PASS');

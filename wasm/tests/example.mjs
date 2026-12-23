import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { api } from './common.mjs';
const values = api.nudft1Direct([0], [2, 1], 3, { sign: 1 });
const output = Array.from(values).join(', ');
const readme = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
assert.equal(output, /```text\n(.*?)\n```/s.exec(readme)[1]);
console.log('README example: PASS');

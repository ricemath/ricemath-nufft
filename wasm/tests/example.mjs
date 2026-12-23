import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const readme = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const example = /```js\n(.*?)\n```/s.exec(readme)[1]
  .replace("'@ricemath/nufft'", JSON.stringify(new URL('../js/index.js', import.meta.url).href))
  .replace("'node_modules/@ricemath/nufft/nufft.wasm'", JSON.stringify(fileURLToPath(new URL('../js/nufft.wasm', import.meta.url))));
const result = spawnSync(process.execPath, ['--input-type=module', '-e', example], { encoding: 'utf8' });
assert.equal(result.status, 0, result.stderr);
assert.equal(result.stdout.trimEnd(), /```text\n(.*?)\n```/s.exec(readme)[1]);
console.log('README example: PASS');

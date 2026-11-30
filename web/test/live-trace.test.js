// The recorded live-connection trace (web/test/traces/client-live-impl.jsonl) is what the kernel
// records today, so the replay claim m-client-live-impl-trace-parity speaks for the current kernel.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { record } from '../../scripts/record-live-trace.mjs';

test('the recorded live trace matches the kernel', () => {
  const file = readFileSync(new URL('./traces/client-live-impl.jsonl', import.meta.url), 'utf8');
  const expected = record().map((row) => JSON.stringify(row)).join('\n') + '\n';
  assert.equal(file.replace(/\r\n/g, '\n'), expected, 'run node scripts/record-live-trace.mjs and update the digest of m-client-live-impl-trace-parity');
});

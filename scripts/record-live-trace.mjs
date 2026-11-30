// Records a live-connection trace from the browser kernel (web/src/kernel/machines.js) as the
// JSON Lines file an Exegra `replays` claim reads (m-client-live-impl-trace-parity):
//
//   node scripts/record-live-trace.mjs [--out web/test/traces/client-live-impl.jsonl]
//
// The kernel is pure, so a scripted socket drives liveStep and liveTimer in Node with no browser;
// timers fire at the delay the kernel asked for. Each row is one machine event: an input the
// socket or a timer delivered (with the machine state after it), or an output the kernel sent,
// named by the specification event its effect stands for.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { liveInit, liveStep, liveTimer } from '../web/src/kernel/machines.js';

const MACHINE = 'client-live-flow-impl';

// What the socket delivers, at what time (ms from the start of the page).
const SOCKET = [
  { at: 0, event: 'ui-live-start', payload: {} },
  { at: 50, event: 'ui-live-welcome', payload: { head: 40, 'heartbeat-ms': 15000 } },
  { at: 100, event: 'ui-live-frame', payload: { n: 1, seq: 41 } },
  { at: 200, event: 'ui-live-frame', payload: { n: 2, seq: 41 } },
  { at: 300, event: 'ui-live-resync', payload: { head: 45 } },
  { at: 15100, event: 'ui-live-pong', payload: { head: 46 } },
  { at: 20000, event: 'ui-live-closed', payload: {} },
  { at: 20600, event: 'ui-live-closed', payload: {} },
  { at: 21700, event: 'ui-live-welcome', payload: { head: 50, 'heartbeat-ms': 20000 } },
  { at: 21800, event: 'ui-live-frame', payload: { n: 1, seq: 51 } },
];
const END = 45000;

/** The specification event a kernel effect stands for, or null for one that is not an emit. */
function emitted(effect) {
  if (effect.type === 'ws_close') return { event: 'ui-live-close-requested', payload: {} };
  if (effect.type !== 'ws_send') return null;
  const m = effect.message;
  if (m.type === 'subscribe') return { event: 'ui-live-subscribe', payload: { after: m.after ?? 0 } };
  if (m.type === 'ack') return { event: 'ui-live-ack', payload: { n: m.n } };
  if (m.type === 'ping') return { event: 'ui-live-ping', payload: {} };
  return null;
}

export function record() {
  let state = { ws: liveInit(), nextId: 1, session: null };
  /** @type {{ at: number, name: string, token: number }[]} */
  let timers = [];
  const rows = [];
  const apply = (at, event, payload, out) => {
    if (!out) return;
    state = out.state;
    rows.push({ time: at, event, ...(Object.keys(payload).length ? { payload } : {}), states: { [MACHINE]: state.ws.machine.state } });
    for (const effect of out.effects) {
      if (effect.type === 'timer') {
        timers = timers.filter((t) => t.name !== effect.name || effect.name === 'emit');
        timers.push({ at: at + effect.ms, name: effect.name, token: effect.token });
        continue;
      }
      const e = emitted(effect);
      if (e) rows.push({ time: at, event: e.event, ...(Object.keys(e.payload).length ? { payload: e.payload } : {}) });
    }
  };
  const inputs = [...SOCKET];
  for (;;) {
    timers.sort((a, b) => a.at - b.at || a.token - b.token);
    const timer = timers[0];
    const input = inputs[0];
    if (timer && timer.at <= END && (!input || timer.at < input.at)) {
      timers.shift();
      const event = { heartbeat: 'ui-live-heartbeat-due', reconnect: 'ui-live-reconnect-due' }[timer.name];
      apply(timer.at, event, {}, liveTimer(state, { name: timer.name, token: timer.token, at: timer.at, rand: 0 }));
    } else if (input) {
      inputs.shift();
      apply(input.at, input.event, input.payload, liveStep(state, input.event, input.payload, { at: input.at, rand: 0 }));
    } else break;
  }
  return rows;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const at = process.argv.indexOf('--out');
  const out = resolve(import.meta.dirname, '..', at >= 0 ? process.argv[at + 1] : 'web/test/traces/client-live-impl.jsonl');
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, record().map((row) => JSON.stringify(row)).join('\n') + '\n');
  console.log(`recorded ${out}`);
}

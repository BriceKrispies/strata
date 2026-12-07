// One leader tab per principal holds the browser's socket (D-FE-3, FE-116): the kernel's side of
// it (web/src/kernel/leadership.js and update.js) and the worker shell's lease decision
// (web/src/worker/leader.js). The browser itself is exercised in tests/e2e/tabs.spec.js.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { initialState, update } from '../src/kernel/update.js';
import { view } from '../src/kernel/view.js';
import { BEAT_MS, STALE_MS, leaseCheck } from '../src/worker/leader.js';

const stamp = { at: 1_000, rand: 0.5 };
const anonymous = { authenticated: false, tenant: 'fieldnotes', tenant_name: 'Fieldnotes', roles: ['public'], may: {}, may_manage_schema: false, csrf_token: 'issued' };
const home = {
  view: 'home', title: 'Home', path: '/', params: {}, depends_on: ['post'], revision: 3, theme: { accent: 'moss', paper: 'linen' },
  data: { site: { id: 1, version: 1, fields: { name: 'Fieldnotes', tagline: 'Essays.' }, refs: {} }, featured: null, recent: [], categories: [] },
};

function run(state, messages) {
  const effects = [];
  for (const message of messages) {
    const result = update(state, { ...stamp, ...message });
    state = result.state;
    effects.push(...result.effects);
  }
  return { state, effects };
}

/** A tab whose shell manages it, started with a bootstrapped page: it follows until granted. */
function managedTab(session = anonymous) {
  return run(initialState(), [
    { type: 'live_role', key: null, role: 'follower' },
    { type: 'init', path: '/', search: '', bootstrap: { path: '/', session: { session }, view: home }, systemDark: false, storedTheme: null },
  ]);
}

const types = (effects) => effects.map((e) => e.type);
const event = (n, seq, object = 'post') => ({ type: 'event', sub: 'site', n, seq, correlation: '', notice: { kind: 'upsert', object, id: 7, version: 2 } });

test('a managed tab opens no socket until it leads, and asks for its principal\'s lock', () => {
  // Verifies: FE-116
  const { state, effects } = managedTab();
  assert.equal(state.live.role, 'follower');
  assert.ok(!effects.some((e) => e.type === 'ws_connect'), 'a follower never connects');
  assert.deepEqual(effects.filter((e) => e.type === 'live_lead'), [{ type: 'live_lead', key: 'visitor' }]);
  assert.equal(view(state).shell.connection, 'connecting');
  assert.equal(view(state).shell.liveRole, 'follower');
});

test('a lone kernel, which no shell manages, leads as one tab always did', () => {
  const { state, effects } = run(initialState(), [
    { type: 'init', path: '/', search: '', bootstrap: { path: '/', session: { session: anonymous }, view: home }, systemDark: false, storedTheme: null },
  ]);
  assert.deepEqual(effects, [{ type: 'ws_connect', csrf: 'issued' }]);
  assert.equal(state.live.role, 'leader');
});

test('the granted tab connects afresh, and relays every frame and its connection state', () => {
  // Verifies: FE-116, FE-117
  const tab = managedTab();
  const granted = run(tab.state, [{ type: 'live_role', key: 'visitor', role: 'leader' }]);
  assert.deepEqual(types(granted.effects), ['ws_connect', 'live_broadcast']);
  assert.deepEqual(granted.effects[1].payload, { status: 'connecting', seq: null });
  const welcome = { type: 'welcome', v: 1, conn: 'c', head: 40, session: 'anonymous', heartbeat_ms: 10000 };
  const opened = run(granted.state, [{ type: 'ws_open' }, { type: 'ws_message', message: welcome }]);
  const relays = opened.effects.filter((e) => e.type === 'live_broadcast').map((e) => e.payload);
  assert.deepEqual(relays, [{ frame: welcome }, { status: 'open', seq: 40 }]);
  assert.ok(opened.effects.some((e) => e.type === 'ws_send' && e.message.type === 'subscribe'), 'the leader runs the connection');
  // A follower that says hello is told where the connection stands.
  const hello = run(opened.state, [{ type: 'live_joined' }]);
  assert.deepEqual(hello.effects.map((e) => e.payload), [{ status: 'open', seq: 40 }]);
});

test('a stale grant, for a principal the tab no longer names, is ignored', () => {
  const tab = managedTab();
  const stale = run(tab.state, [{ type: 'live_role', key: 'user:someone', role: 'leader' }]);
  assert.equal(stale.state.live.role, 'follower');
  assert.deepEqual(stale.effects, []);
});

test('a follower takes a relayed notice through the same decisions as its own socket\'s frame', () => {
  // Verifies: FE-117
  const tab = managedTab();
  // The first contact with a leader reads the view again: what changed since the page was read is never replayed.
  const contact = run(tab.state, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 1, payload: { status: 'open', seq: 40 } }]);
  assert.deepEqual(types(contact.effects), ['http', 'timer']);
  assert.equal(view(contact.state).shell.connection, 'open', 'it shows the leader\'s connection');
  const settled = run(contact.state, [{ type: 'http_result', id: contact.effects[0].id, ok: true, status: 200, body: home }]).state;
  // A notice about what the page shows reads it again, with no acknowledgement: the protocol is the leader's.
  const shown = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 2, payload: { frame: event(1, 41) } }]);
  assert.deepEqual(types(shown.effects), ['http', 'timer']);
  assert.equal(shown.state.live.seq, 41);
  // A notice about something else does nothing.
  const other = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 2, payload: { frame: event(1, 41, 'invoice') } }]);
  assert.deepEqual(other.effects, []);
});

test('a follower catches up when it may have missed something, and only then', () => {
  // Verifies: FE-117
  const tab = managedTab();
  const contact = run(tab.state, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 1, payload: { status: 'open', seq: 40 } }]);
  const settled = run(contact.state, [{ type: 'http_result', id: contact.effects[0].id, ok: true, status: 200, body: home }]).state;
  // A relay skipped (the tab was asleep): the view is read again.
  const skipped = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 3, payload: { frame: { type: 'pong', nonce: 1, head: 40 } } }]);
  assert.deepEqual(types(skipped.effects), ['http', 'timer']);
  // A pong whose head is past what was heard: changes arrived that no frame told of.
  const behind = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 2, payload: { frame: { type: 'pong', nonce: 1, head: 44 } } }]);
  assert.deepEqual(types(behind.effects), ['http', 'timer']);
  const current = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 2, payload: { frame: { type: 'pong', nonce: 1, head: 40 } } }]);
  assert.deepEqual(current.effects, []);
  // A frame of the leader's connection skipped.
  const welcomed = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 2, payload: { frame: { type: 'welcome', head: 40 } } }]).state;
  const gap = run(welcomed, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 3, payload: { frame: event(2, 42, 'invoice') } }]);
  assert.deepEqual(types(gap.effects), ['http', 'timer']);
  // Another leader (the first one closed): first contact again.
  const next = run(settled, [{ type: 'live_relay', key: 'visitor', leader: 'L2', n: 1, payload: { status: 'connecting', seq: null } }]);
  assert.deepEqual(types(next.effects), ['http', 'timer']);
});

test('a follower hears a session end the leader relays, and reads the session when the leader is refused', () => {
  // Verifies: FE-117
  const person = { ...anonymous, authenticated: true, principal: 'fieldnotes:tomasz', roles: ['author'], csrf_token: 't1' };
  const signedIn = managedTab(person);
  assert.equal(signedIn.state.live.key, 'user:fieldnotes:tomasz');
  const ended = run(signedIn.state, [{ type: 'live_relay', key: 'user:fieldnotes:tomasz', leader: 'L1', n: 1, payload: { frame: { type: 'session', state: 'revoked' } } }]);
  assert.ok(ended.state.toasts.some((t) => t.text === 'You have been signed out.'));
  const tab = managedTab();
  const refused = run(tab.state, [{ type: 'live_relay', key: 'visitor', leader: 'L1', n: 1, payload: { refused: true } }]);
  assert.ok(refused.effects.some((e) => e.type === 'http' && e.path === '/api/session'));
});

test('a follower forwards what the application sends and drops the connection\'s protocol', () => {
  // Verifies: FE-117
  const tab = managedTab();
  const { state } = tab;
  const following = { ...state, lab: { ...state.lab, run: { id: 'run-1', status: 'running', progress: null } } };
  const cancelled = update(following, { type: 'action', name: 'lab.cancel', ...stamp });
  assert.deepEqual(cancelled.effects.map((e) => e.type), ['live_forward']);
  assert.equal(cancelled.effects[0].message.type, 'cancel');
  // Its own socket's messages are not its: a follower that was a leader ignores the old socket.
  assert.deepEqual(update(state, { type: 'ws_closed', refused: true, ...stamp }).effects, []);
  assert.deepEqual(update(state, { type: 'ws_message', message: event(1, 41), ...stamp }).effects, []);
});

test('a leader whose lock was taken closes its socket and follows; a change of person changes the lock', () => {
  // Verifies: FE-116, FE-118
  const leader = run(managedTab().state, [{ type: 'live_role', key: 'visitor', role: 'leader' }]).state;
  const taken = run(leader, [{ type: 'live_role', key: 'visitor', role: 'follower' }]);
  assert.deepEqual(types(taken.effects), ['ws_close']);
  assert.equal(taken.state.live.role, 'follower');
  // Signing in names another principal: the visitor's socket is closed and the person's lock asked for.
  const signedIn = { ...anonymous, authenticated: true, principal: 'fieldnotes:tomasz', csrf_token: 't2' };
  const moved = run(leader, [{ type: 'http_result', id: -1, ok: true, status: 200, body: null }]);
  const changed = update({ ...moved.state, session: signedIn }, { type: 'timer', name: 'none', token: 0, ...stamp });
  assert.deepEqual(changed.effects.filter((e) => e.type === 'ws_close' || e.type === 'live_lead'), [{ type: 'ws_close' }, { type: 'live_lead', key: 'user:fieldnotes:tomasz' }]);
  assert.equal(changed.state.live.role, 'follower');
  assert.ok(!changed.effects.some((e) => e.type === 'ws_connect'));
});

test('a follower takes the lock over only after hearing no beat for several beats, and not because it slept', () => {
  // Verifies: FE-118
  const now = 100_000;
  assert.equal(leaseCheck({ leading: false, lastHeard: now - STALE_MS + 1, lastTick: now - BEAT_MS, now }), 'wait');
  assert.equal(leaseCheck({ leading: false, lastHeard: now - STALE_MS - 1, lastTick: now - BEAT_MS, now }), 'steal');
  assert.equal(leaseCheck({ leading: true, lastHeard: 0, lastTick: now - BEAT_MS, now }), 'wait');
  // Its own timer was frozen: missed beats prove nothing about the leader.
  assert.equal(leaseCheck({ leading: false, lastHeard: 0, lastTick: now - 3 * BEAT_MS, now }), 'resumed');
});

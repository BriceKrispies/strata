// @ts-check
// Which tab of the browser holds the live socket (D-FE-3, FE-116).
//
// One leader tab per principal holds the browser's socket; the others follow it, hearing what it
// hears on a BroadcastChannel. The kernel keeps the role here and the worker shell keeps the Web
// Lock and the channel. A kernel is a leader until its shell says it follows, so a lone kernel (a
// test, a page with no shell around it) behaves as one tab always did. These are the pure parts:
// the lock's key, the connection state a tab shows, and the rule that only the leader touches the
// socket.

/** The messages of the connection itself, which belong to the leader's socket alone. */
const PROTOCOL = new Set(['subscribe', 'ack', 'ping']);

/**
 * The role of this tab's kernel and what it has heard from the leader.
 * `managed`: a shell has said which role the tab has (a lone kernel never hears it).
 * `leader`, `n`: the leader whose relay was heard last and the number of its last relay.
 * `frameN`: the number of the leader connection's last event frame (null before its welcome).
 * `seq`: the last log position heard; `status`: the leader's connection state as it reported it.
 */
export function leadershipInit() {
  return {
    key: /** @type {string | null} */ (null),
    role: /** @type {'leader' | 'follower'} */ ('leader'),
    managed: false,
    leader: /** @type {string | null} */ (null),
    n: 0,
    frameN: /** @type {number | null} */ (null),
    seq: /** @type {number | null} */ (null),
    status: /** @type {string | null} */ (null),
  };
}

/**
 * The name of the lock and channel of this tab's principal: one per person, and one for visitors.
 * Null before the session is known, when the tab asks for no lock.
 * @param {any} state
 * @returns {string | null}
 */
export function leadKey(state) {
  if (!state.session) return null;
  return state.session.authenticated === true && state.session.principal ? `user:${state.session.principal}` : 'visitor';
}

/**
 * The connection state the tab shows: its own connection's if it leads, the leader's if it follows.
 * @param {any} state
 * @returns {string}
 */
export function connectionOf(state) {
  if (state.live.role !== 'leader') return state.live.status ?? 'connecting';
  return state.wsStopped ? 'stopped' : state.ws.status;
}

/**
 * The effects a follower may carry out: it never connects and never speaks the connection's
 * protocol; an application message it would send (a cancel of a run) is forwarded to the leader.
 * A leader's effects pass unchanged. Closing is always allowed: a tab that stops leading closes
 * its socket, and closing none is nothing.
 * @param {any} state The state after the step.
 * @param {any[]} effects
 * @returns {any[]}
 */
export function allowedEffects(state, effects) {
  if (state.live.role === 'leader') return effects;
  return effects.flatMap((e) => {
    if (e.type === 'ws_connect') return [];
    if (e.type === 'ws_send') return PROTOCOL.has(e.message?.type) ? [] : [{ type: 'live_forward', message: e.message }];
    return [e];
  });
}

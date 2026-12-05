// @ts-check
// The leader tab's lease, as the worker shell keeps it (D-FE-3). The lock is the browser's Web
// Lock of the principal; the beat says on the principal's BroadcastChannel that its holder is
// alive. A holder that is frozen keeps the lock and posts no beat, so a follower that has heard no
// beat for a while takes the lock over with a stealing request. These are the decisions, apart
// from the browser's APIs, so they can be tested.

/** How often the leader posts its beat. */
export const BEAT_MS = 2_000;
/** How long without a beat before a follower takes the lock over: several beats. */
export const STALE_MS = 10_000;

/** The name of the Web Lock and of the BroadcastChannel of a principal's key. */
export function channelName(/** @type {string} */ key) {
  return `strata-live:${key}`;
}

/**
 * Whether a follower should take the lock over now.
 *
 * - `lastHeard`: when it last heard the leader (a beat or a relay), or when it began waiting.
 * - `lastTick`: when this check last ran. A gap of more than two beats since then means this tab
 *   was itself frozen, and missed beats prove nothing about the leader; the caller then counts
 *   from now.
 * @param {{ leading: boolean, lastHeard: number, lastTick: number, now: number }} at
 * @returns {'steal' | 'wait' | 'resumed'}
 */
export function leaseCheck({ leading, lastHeard, lastTick, now }) {
  if (leading) return 'wait';
  if (now - lastTick > 2 * BEAT_MS) return 'resumed';
  return now - lastHeard > STALE_MS ? 'steal' : 'wait';
}

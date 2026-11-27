// Reports part of the frontend kernel (Demo 1, D-8707). Pure, like the rest of it.
//
// The page lists the tenant's maintained summaries. For each, the person can ask the aggregate from
// the records (its `_live` twin), from the summary, and for a recount of every record. The backend
// answers all three; this module only tracks what was asked and what came back.
// @ts-check

export function reportsInit() {
  return {
    overview: null,
    loading: false,
    error: '',
    /** The answers shown, by aggregate id: { pending, ok, result, error, millis, plan }. */
    answers: {},
    /** The recounts shown, by aggregate id. */
    recounts: {},
  };
}

function withReports(state, patch) {
  return { ...state, reports: { ...state.reports, ...patch } };
}

/** Called when the Reports page has been loaded: fetch its overview if we do not have one. */
export function reportsEnter(state, msg, { request }) {
  const reports = state.reports;
  if (reports.overview || reports.loading || state.session?.authenticated !== true) return { state, effects: [] };
  const [next, effect] = request(withReports(state, { loading: true, error: '' }), 'reports.overview', { path: '/api/reports/overview' }, msg);
  return { state: next, effects: [effect] };
}

/** The arguments of an action: the query and the aggregate it names. */
function named(arg) {
  return arg && typeof arg === 'object' && typeof arg.query === 'string' && typeof arg.aggregate === 'string' ? arg : null;
}

/**
 * @returns {{ state: any, effects: any[] } | null}
 */
export function reportsUpdate(state, msg, { request }) {
  const reports = state.reports;
  switch (msg.type) {
    case 'action': {
      const name = msg.name.slice('reports.'.length);
      const arg = named(msg.arg);
      if (!arg) return { state, effects: [] };
      if (name === 'run') {
        const answers = { ...reports.answers, [arg.aggregate]: { pending: true } };
        const [next, effect] = request(withReports(state, { answers }), 'reports.run', { method: 'POST', path: '/api/reports/run', write: true, body: arg, meta: { aggregate: arg.aggregate } }, msg);
        return { state: { ...next, announce: `Running ${arg.aggregate}.` }, effects: [effect] };
      }
      if (name === 'recount') {
        const recounts = { ...reports.recounts, [arg.aggregate]: { pending: true } };
        const [next, effect] = request(withReports(state, { recounts }), 'reports.recount', { method: 'POST', path: '/api/reports/recount', write: true, body: arg, meta: { aggregate: arg.aggregate } }, msg);
        return { state: { ...next, announce: `Recounting ${arg.aggregate} from every record.` }, effects: [effect] };
      }
      if (name === 'refresh') {
        const [next, effect] = request(withReports(state, { loading: true, error: '' }), 'reports.overview', { path: '/api/reports/overview' }, msg);
        return { state: next, effects: [effect] };
      }
      return { state, effects: [] };
    }
    case 'http_result': {
      const { pending, error } = msg;
      switch (pending.kind) {
        case 'reports.overview':
          if (!msg.ok) return { state: withReports(state, { loading: false, error: error.message }), effects: [] };
          return { state: withReports(state, { loading: false, overview: msg.body }), effects: [] };
        case 'reports.run': {
          const answer = msg.ok ? { pending: false, ...msg.body } : { pending: false, ok: false, error: { code: error.code, message: error.message, rule: null } };
          const text = answer.ok ? `${pending.aggregate} answered.` : `${pending.aggregate} refused: ${answer.error?.rule ?? answer.error?.message}.`;
          return { state: { ...withReports(state, { answers: { ...reports.answers, [pending.aggregate]: answer } }), announce: text }, effects: [] };
        }
        case 'reports.recount': {
          const recount = msg.ok ? { pending: false, ...msg.body } : { pending: false, failed: error.message };
          const text = !msg.ok ? `The recount failed: ${error.message}` : recount.equal ? 'The recount equals the summary.' : 'The recount differs from the summary.';
          return { state: { ...withReports(state, { recounts: { ...reports.recounts, [pending.aggregate]: recount } }), announce: text }, effects: [] };
        }
        default:
          return null;
      }
    }
    default:
      return null;
  }
}

/** The page model of the Reports screen. */
export function reportsView(state) {
  const reports = state.reports;
  return {
    kind: 'reports',
    loading: reports.loading || (!reports.overview && !reports.error),
    error: reports.error,
    overview: reports.overview,
    answers: reports.answers,
    recounts: reports.recounts,
  };
}

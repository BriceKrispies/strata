// Reports: the maintained summaries of the tenant (Demo 1). Each row is an aggregate; the person asks
// for it from the records, from the summary, and for a recount of every record. Everything shown was
// computed by the backend with the production kernel.
// @ts-check

import { h } from '../components/dom.js';
import { hrefFor } from '../generated/routes.js';

function arg(value) {
  return JSON.stringify(value);
}

const KIND = { count: 'Count', sum: 'Sum', average: 'Average', minimum: 'Minimum', maximum: 'Maximum' };

/** A value of an aggregate result as text. */
function value(v) {
  if (v === undefined || v === null || v === 'Null') return '—';
  if (typeof v !== 'object') return String(v);
  const [kind, inner] = Object.entries(v)[0] ?? [];
  if (kind === 'Time') return new Date(inner).toISOString().slice(0, 10);
  if (kind === 'Str') return String(inner);
  if (kind === 'Ref') return `#${inner}`;
  return String(inner);
}

function groupKey(g, bucket) {
  // A bucketed first key is the start of its day, week or month, in milliseconds.
  const first = bucket && typeof g.key === 'number' ? new Date(g.key).toISOString().slice(0, 10) : g.key;
  const parts = [first, g.key_second].filter((k) => k !== undefined && k !== null).map(value);
  return parts.length ? parts.join(' · ') : 'all';
}

function grouping(s) {
  const by = [s.group_by && (s.bucket ? `${s.group_by} by ${s.bucket}` : s.group_by), s.group_by_second].filter(Boolean);
  return by.length ? by.join(', ') : '—';
}

function plan(lines) {
  if (!lines?.length) return null;
  return h(
    'div',
    { class: 'report-plan' },
    h('p', { class: 'table__sub' }, 'Plan (explain-query is not on this branch; this is the plan the kernel states for a maintained aggregate):'),
    h('ol', { class: 'checks' }, lines.map((line, i) => h('li', { key: i }, h('code', null, line)))),
  );
}

function answer(label, a, bucket) {
  if (!a) return null;
  if (a.pending) return h('p', { role: 'status' }, `${label}: working…`);
  if (!a.ok) {
    return h(
      'div',
      { class: 'report-answer', 'data-answer': 'refused' },
      h('p', null, h('strong', null, `${label}: refused`), ' ', a.error?.rule ? h('code', null, a.error.rule) : null),
      h('p', { class: 'table__sub' }, a.error?.message ?? ''),
      plan(a.plan),
    );
  }
  const r = a.result;
  const groups = r.groups ?? [];
  const from = r.maintained ? 'from the summary' : 'from the records';
  return h(
    'div',
    { class: 'report-answer', 'data-answer': r.maintained ? 'summary' : 'records' },
    h('p', null, h('strong', null, `${label}: ${groups.length} group${groups.length === 1 ? '' : 's'} ${from}`), ` in ${Number(a.millis ?? 0).toFixed(1)} ms, ${r.scanned ?? 0} records read, at revision ${r.revision}.`),
    h(
      'div',
      { class: 'scroll', tabindex: '0', role: 'group', 'aria-label': `${label} groups` },
      h(
        'table',
        { class: 'grid' },
        h('thead', null, h('tr', null, h('th', { scope: 'col' }, 'Group'), h('th', { scope: 'col' }, 'Value'))),
        h('tbody', null, groups.slice(0, 40).map((g, i) => h('tr', { key: i }, h('td', null, groupKey(g, bucket)), h('td', null, value(g.value))))),
      ),
    ),
    groups.length > 40 ? h('p', { class: 'table__sub' }, `${groups.length - 40} more groups not shown.`) : null,
    plan(a.plan),
  );
}

function recount(rc) {
  if (!rc) return null;
  if (rc.pending) return h('p', { role: 'status' }, 'Recounting every record…');
  if (rc.failed) return h('p', { role: 'alert' }, `The recount failed: ${rc.failed}`);
  return h(
    'div',
    { class: 'report-answer', 'data-recount': rc.equal ? 'equal' : 'different' },
    h(
      'p',
      null,
      h('strong', null, rc.equal ? 'Recount equals the summary' : 'Recount differs from the summary'),
      ` — ${rc.examined} records read in ${rc.millis} ms at revision ${rc.revision}; ${rc.groups} groups, ${rc.differences} different; ${rc.independent} different from the independent recount.`,
    ),
    h(
      'div',
      { class: 'scroll', tabindex: '0', role: 'group', 'aria-label': 'Recount by group' },
      h(
        'table',
        { class: 'grid' },
        h('thead', null, h('tr', null, ['Group', 'Recount: records', 'Summary: records', 'Recount: sum', 'Summary: sum', 'Same'].map((t) => h('th', { scope: 'col', key: t }, t)))),
        h(
          'tbody',
          null,
          (rc.shown ?? []).map((g, i) =>
            h(
              'tr',
              { key: i },
              h('td', null, (g.key ?? []).map((k) => value(k)).join(' · ') || 'all'),
              h('td', null, String(g.recount.count)),
              h('td', null, g.summary ? String(g.summary.count) : '—'),
              h('td', null, g.recount.sum),
              h('td', null, g.summary ? g.summary.sum : '—'),
              h('td', null, g.same ? 'yes' : 'NO'),
            ),
          ),
        ),
      ),
    ),
  );
}

function row(s, page, mayRecount) {
  const ask = { query: s.query, aggregate: s.aggregate };
  const live = s.live ? { query: s.query, aggregate: s.live } : null;
  const state = !s.sees ? 'not shared with you' : s.ready ? `ready, ${s.groups} groups` : s.held ? 'not ready' : 'not held';
  return [
    h(
      'tr',
      { key: s.key, 'data-summary': s.aggregate },
      h('th', { scope: 'row' }, h('code', null, s.aggregate), h('span', { class: 'table__sub' }, `${KIND[s.kind] ?? s.kind}${s.measure ? ` of ${s.measure}` : ''}`)),
      h('td', null, grouping(s)),
      h('td', null, s.audience.join(', ')),
      h('td', null, s.eligible ? `refused: ${s.eligible}` : state),
      h(
        'td',
        { class: 'table__actions' },
        live ? h('button', { class: 'button button--small button--quiet', type: 'button', 'data-action': 'reports.run', 'data-arg': arg(live), 'aria-label': `Compute ${s.aggregate} from the records` }, 'From the records') : null,
        h('button', { class: 'button button--small', type: 'button', 'data-action': 'reports.run', 'data-arg': arg(ask), 'aria-label': `Answer ${s.aggregate} from the summary` }, 'From the summary'),
        mayRecount && s.sees ? h('button', { class: 'button button--small button--quiet', type: 'button', 'data-action': 'reports.recount', 'data-arg': arg(ask), 'aria-label': `Verify ${s.aggregate} by a full recount` }, 'Verify') : null,
      ),
    ),
    page.answers[s.live ?? ''] || page.answers[s.aggregate] || page.recounts[s.aggregate]
      ? h(
          'tr',
          { key: `${s.key}:detail`, class: 'report-detail' },
          h(
            'td',
            { colspan: '5' },
            live ? answer('From the records', page.answers[s.live], s.bucket) : null,
            answer('From the summary', page.answers[s.aggregate], s.bucket),
            recount(page.recounts[s.aggregate]),
          ),
        )
      : null,
  ];
}

export function reports(page) {
  const o = page.overview;
  return [
    h('h1', { class: 'page-title' }, 'Reports'),
    h(
      'p',
      { class: 'standfirst' },
      'Maintained summaries kept by every commit. An aggregate computed from the records reads at most 10,000 of them; its summary reads none. Verify recounts every record and compares.',
    ),
    h('p', { class: 'toolbar' }, h('a', { class: 'button button--quiet', href: hrefFor('screen-desk') }, 'Back to the desk'), h('button', { class: 'button button--quiet', type: 'button', 'data-action': 'reports.refresh', 'data-arg': arg({ query: '', aggregate: '' }) }, 'Refresh')),
    page.loading ? h('p', { role: 'status' }, 'Loading the summaries…') : null,
    page.error ? h('p', { role: 'alert' }, page.error) : null,
    o
      ? h('p', { class: 'table__sub' }, `Tenant ${o.tenant}, revision ${o.revision}, schema version ${o.schema_version}.`)
      : null,
    o && o.summaries.length === 0 ? h('p', { class: 'empty' }, 'This site declares no maintained summary.') : null,
    o && o.summaries.length
      ? h(
          'table',
          { class: 'table' },
          h('caption', { class: 'visually-hidden' }, 'Maintained summaries'),
          h('thead', null, h('tr', null, ['Aggregate', 'Grouped by', 'Shared with', 'State', 'Actions'].map((t) => h('th', { scope: 'col', key: t }, t)))),
          h('tbody', null, o.summaries.flatMap((s) => row(s, page, o.may_recount))),
        )
      : null,
  ];
}

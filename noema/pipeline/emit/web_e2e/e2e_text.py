"""The shared text of the generated journeys: the runtime module and the Playwright config.

Ported from specc `e2e.rs` (`RUNTIME_IMPORTS`, `RUNTIME`, `config`): the text of each is
carried unchanged; the parts that depend on the specification (the screens, the log files and the
written origin) are written by `e2e.runtime` between the imports and `RUNTIME`.
"""

RUNTIME_IMPORTS = """\
// The runtime of the generated journeys: one Journey per test holds its browsers, the values it
// captured, the requests and live notices each page saw, and the log lines written since it began.
import AxeBuilder from '@axe-core/playwright';
import { expect, request as apiRequest, test } from '@playwright/test';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export { expect, test };
"""

RUNTIME = r"""
// The stack under test. Without STRATA_E2E_BASE_URL it is the one the Playwright configuration
// starts. With it, the addresses the journeys name are moved from WRITTEN_ORIGIN to that stack,
// another port of the written host to STRATA_E2E_BACKEND_URL when that is set, and the service logs
// are read from the containers named in STRATA_E2E_LOG_CONTAINERS (podman logs).
const EXTERNAL = process.env.STRATA_E2E_BASE_URL ? new URL(process.env.STRATA_E2E_BASE_URL) : null;
const BACKEND = process.env.STRATA_E2E_BACKEND_URL ? new URL(process.env.STRATA_E2E_BACKEND_URL) : null;
const CONTAINERS = (process.env.STRATA_E2E_LOG_CONTAINERS ?? '').split(',').map((name) => name.trim()).filter(Boolean);
const WRITTEN = WRITTEN_ORIGIN ? new URL(WRITTEN_ORIGIN) : null;
const ROOT = new URL('../../../', import.meta.url);
const READY = 'main[data-page]:not([data-page="loading"])';
const READY_TIMEOUT = 15_000;
// The members every log line has; any other member must be one the event's allowlist names.
const RECORD_MEMBERS = ['ts', 'level', 'service', 'event', 'correlation', 'tenant'];
// The frames of the live protocol that carry a notice (docs/protocol.md): an event, a resync, the
// end of the session. Answers to the page's own requests and heartbeats are not notices.
const NOTICE_TYPES = ['event', 'resync', 'session'];
// Requests a script makes, as opposed to documents, styles, fonts and images.
const SCRIPT_KINDS = ['fetch', 'xhr', 'websocket', 'eventsource'];
const CAPTURE_REF = /\$\{([A-Za-z_][A-Za-z0-9_]*)\}/g;

const escapeRe = (text) => text.replace(/[.*+?^${}()|[\]\\/]/g, '\\$&');
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function hostParts(host) {
  const m = /^(.*?)(?::(\d+))?$/.exec(host);
  return { name: m[1], port: m[2] ?? '' };
}

/** The host a journey names, on the stack under test. */
function hostOf(host) {
  if (!EXTERNAL || !WRITTEN) return host;
  const { name, port } = hostParts(host);
  if (port === WRITTEN.port) return `${name === WRITTEN.hostname ? EXTERNAL.hostname : name}${EXTERNAL.port ? `:${EXTERNAL.port}` : ''}`;
  if (BACKEND && name === WRITTEN.hostname) return BACKEND.host;
  return host;
}

/** A host the external stack does not publish: only the site is reachable there. */
const unpublished = (host) => Boolean(EXTERNAL && WRITTEN && !BACKEND && hostParts(host).port !== WRITTEN.port);

/** A text (a header value) with the written origin moved to the stack under test. */
const onSite = (text) => (EXTERNAL && WRITTEN ? text.split(WRITTEN.origin).join(EXTERNAL.origin) : text);

/** A pattern over addresses with the written host moved to the stack under test. */
const onSitePattern = (source) => (EXTERNAL && WRITTEN ? source.split(escapeRe(WRITTEN.host)).join(escapeRe(EXTERNAL.host)) : source);

/** The screen an address belongs to: the matching route with the most literal segments, else the catch-all. */
function screenOf(pathname) {
  const hits = SCREENS.filter((s) => !s.catchAll && s.route.test(pathname)).sort((a, b) => b.literal - a.literal);
  return hits[0]?.id ?? SCREENS.find((s) => s.catchAll)?.id ?? null;
}

/** A value inside a JSON reply by a path of names and indexes joined by '.'. */
function at(json, path) {
  let v = json;
  for (const key of path.split('.')) {
    if (v === null || typeof v !== 'object') return undefined;
    v = Array.isArray(v) ? v[Number(key)] : v[key];
  }
  return v;
}

// ---- the services' logs ------------------------------------------------------------------------

function readLogFile(file) {
  try {
    return readFileSync(fileURLToPath(new URL(file, ROOT)), 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

/** Every log source's whole text by key (null: a log file that does not exist yet). */
function readLogs() {
  const texts = new Map();
  if (CONTAINERS.length) {
    for (const name of CONTAINERS) {
      const done = spawnSync('podman', ['logs', name], { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 });
      if (done.error || done.status !== 0) throw new Error(`podman logs ${name} failed: ${done.error?.message ?? done.stderr}`);
      texts.set(`${name}:stdout`, done.stdout);
      texts.set(`${name}:stderr`, done.stderr);
    }
    return texts;
  }
  if (EXTERNAL) throw new Error('STRATA_E2E_BASE_URL is set but STRATA_E2E_LOG_CONTAINERS is not: name the containers whose output holds the service logs');
  for (const file of new Set(Object.values(LOG_FILES))) texts.set(file, readLogFile(file));
  return texts;
}

/** Waits until no log source grows for a moment, so lines still being written are there. */
async function settled() {
  let last = '';
  for (let i = 0; i < 20; i += 1) {
    const now = [...readLogs()].map(([key, text]) => `${key}:${text?.length ?? -1}`).join(',');
    if (now === last) return;
    last = now;
    await sleep(150);
  }
}

// Installed in every document: notes what the page's own thread fetches or connects to, so a
// request a worker made can be told from one the main thread made.
function hooks() {
  if (window.__journeyCalls) return;
  const calls = (window.__journeyCalls = []);
  const note = (target) => {
    const url = typeof target === 'string' || target instanceof URL ? String(target) : target?.url;
    try {
      calls.push(new URL(url, location.href).href);
    } catch {
      calls.push(String(url));
    }
  };
  const fetch0 = window.fetch;
  window.fetch = function (input, init) {
    note(input);
    return fetch0.call(this, input, init);
  };
  const open0 = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (method, url, ...rest) {
    note(url);
    return open0.call(this, method, url, ...rest);
  };
  const Socket = window.WebSocket;
  window.WebSocket = class extends Socket {
    constructor(url, protocols) {
      note(url);
      super(url, protocols);
    }
  };
  const Source = window.EventSource;
  if (Source) {
    window.EventSource = class extends Source {
      constructor(url, init) {
        note(url);
        super(url, init);
      }
    };
  }
  if (navigator.sendBeacon) {
    const beacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = (url, data) => {
      note(url);
      return beacon(url, data);
    };
  }
}

export class Journey {
  constructor({ browser, baseURL }) {
    this.browser = browser;
    this.baseURL = baseURL;
    this.sessions = new Map();
    this.owned = [];
    this.disposables = [];
    this.captures = new Map();
    // Every x-correlation-id the journey's browsers and API calls sent.
    this.correlations = new Set();
    this.claimed = new Set();
    this.logFrom = new Map();
    this.lastResponse = null;
    this.seq = 0;
    this.calls = 0;
    // The mail captureMail took, so that a later capture for the same address reads a newer message.
    this.mailTaken = new Set();
  }

  /** A journey over the named browsers (the first is the test's own page). */
  static async start(fixtures, names, { logs = false } = {}) {
    const j = new Journey(fixtures);
    if (logs) for (const [key, text] of readLogs()) j.logFrom.set(key, text?.length ?? 0);
    const list = names.length ? names : [''];
    for (const [i, name] of list.entries()) {
      let session = { context: fixtures.context, page: fixtures.page };
      if (i > 0) {
        const context = await fixtures.browser.newContext({ baseURL: fixtures.baseURL, viewport: fixtures.page.viewportSize() });
        j.owned.push(context);
        session = { context, page: await context.newPage() };
      }
      j.sessions.set(name, await j.instrument({ ...session, name, response: null, navigated: false, navs: 0, mark: 0, notices: [], views: [], logs: new Map() }));
    }
    j.current = j.sessions.get(list[0]);
    return j;
  }

  async instrument(t) {
    const page = t.page;
    await page.addInitScript(hooks);
    const views = new WeakMap();
    page.on('framenavigated', (frame) => {
      if (frame === page.mainFrame()) t.navs += 1;
    });
    page.on('request', (request) => {
      const correlation = request.headers()['x-correlation-id'];
      if (correlation) this.correlations.add(correlation);
      const entry = { url: request.url(), kind: request.resourceType(), seq: (this.seq += 1) };
      for (const log of t.logs.values()) log.push(entry);
      const url = new URL(request.url());
      if (url.pathname === '/api/view') {
        const view = { seq: entry.seq, nav: t.navs, path: url.searchParams.get('path'), done: false };
        t.views.push(view);
        views.set(request, view);
      }
    });
    page.on('requestfinished', async (request) => {
      const view = views.get(request);
      // A refetch that finds nothing (the record was removed) is a refresh all the same.
      if (view) view.done = (await request.response()) !== null;
    });
    page.on('websocket', (socket) => {
      const entry = { url: socket.url(), kind: 'websocket', seq: (this.seq += 1) };
      for (const log of t.logs.values()) log.push(entry);
      socket.on('framereceived', ({ payload }) => {
        let message;
        try {
          message = JSON.parse(String(payload));
        } catch {
          return;
        }
        // A session frame saying the session is still active changes nothing.
        if (NOTICE_TYPES.includes(message?.type) && !(message.type === 'session' && message.state === 'active')) t.notices.push({ seq: (this.seq += 1), nav: t.navs, path: new URL(page.url()).pathname });
      });
    });
    return t;
  }

  get page() {
    return this.current.page;
  }

  get context() {
    return this.current.context;
  }

  get response() {
    return this.current.response;
  }

  async close() {
    for (const d of this.disposables) await d.dispose().catch(() => {});
    for (const c of this.owned) await c.close().catch(() => {});
  }

  /** Switches browser; what the left one sees from now on counts for its next waitFor. */
  use(name) {
    this.current.mark = this.seq;
    this.current = this.sessions.get(name);
  }

  // ---- captured values ----

  sub(text) {
    return text.replace(CAPTURE_REF, (_, name) => {
      if (!this.captures.has(name)) throw new Error(`no value \${${name}} was captured`);
      return this.captures.get(name);
    });
  }

  subPath(text) {
    return text.replace(CAPTURE_REF, (whole) => encodeURIComponent(this.sub(whole)));
  }

  /** A fragment: captured values stand for their own text, which may hold only what a fragment may. */
  subFragment(text) {
    const fragment = this.sub(text);
    if (!/^[A-Za-z0-9=&_.~%-]+$/.test(fragment)) throw new Error('a captured value put into a fragment holds a character a fragment may not');
    return fragment;
  }

  subDeep(value) {
    if (typeof value === 'string') return this.sub(value);
    if (Array.isArray(value)) return value.map((v) => this.subDeep(v));
    if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, this.subDeep(v)]));
    return value;
  }

  /** A text matched literally and case-sensitively. */
  text(text) {
    return new RegExp(escapeRe(this.sub(text)), 'u');
  }

  /** A pattern; a captured value in it stands for its literal text. */
  re(pattern) {
    return new RegExp(pattern.replace(CAPTURE_REF, (whole) => escapeRe(this.sub(whole))), 'u');
  }

  urlRe(pattern) {
    return new RegExp(onSitePattern(pattern.replace(CAPTURE_REF, (whole) => escapeRe(this.sub(whole)))), 'u');
  }

  scheme() {
    return new URL(this.baseURL).protocol;
  }

  // ---- navigation ----

  async ready() {
    await this.page.locator(READY).first().waitFor({ timeout: READY_TIMEOUT });
  }

  async goto(path, host) {
    const t = this.current;
    const url = host ? `${this.scheme()}//${hostOf(host)}${path}` : path;
    t.response = await t.page.goto(url);
    this.lastResponse = t.response;
    t.navigated = true;
    await this.ready();
    t.mark = this.seq;
  }

  async reload() {
    const t = this.current;
    t.response = await t.page.reload();
    this.lastResponse = t.response;
    await this.ready();
    t.mark = this.seq;
  }

  async back() {
    await this.page.goBack();
    await this.ready();
  }

  screen() {
    return screenOf(new URL(this.page.url()).pathname);
  }

  async expectScreen(id, timeout) {
    await expect.poll(() => this.screen(), { message: `the screen open at ${this.page.url()}`, timeout }).toBe(id);
  }

  /** The address: the path, and every declared query parameter given or absent. */
  async expectAddress(path, query, declared, timeout) {
    const address = () => {
      const url = new URL(this.page.url());
      return { path: decodeURIComponent(url.pathname), query: Object.fromEntries(declared.filter((k) => url.searchParams.has(k)).map((k) => [k, url.searchParams.get(k)])) };
    };
    await expect.poll(address, { message: 'the address', timeout }).toEqual({ path: decodeURIComponent(path), query });
  }

  /** The address the page is at (fragment included) matches a pattern, or no longer does. The address is never printed: it may hold a secret. */
  async expectUrl(pattern, absent, timeout) {
    await expect.poll(() => pattern.test(this.page.url()), { message: `the address ${absent ? 'does not match' : 'matches'} ${pattern}`, timeout }).toBe(!absent);
  }

  // ---- what the page shows ----

  async expectText(scope, matcher, timeout) {
    const hits = scope ? scope.filter({ hasText: matcher, visible: true }) : this.page.getByText(matcher).filter({ visible: true });
    await expect(hits.first(), `a visible element with text ${matcher}`).toBeVisible({ timeout });
  }

  async expectNoText(scope, matcher, timeout) {
    const hits = scope ? scope.filter({ hasText: matcher, visible: true }) : this.page.getByText(matcher).filter({ visible: true });
    await expect(hits, `no visible element with text ${matcher}`).toHaveCount(0, { timeout });
  }

  /** The element exists (a hidden one included) and none of its matches is visible. */
  async expectHidden(locator, timeout) {
    await expect(locator, 'the element exists').not.toHaveCount(0, { timeout });
    await expect(locator.filter({ visible: true }), 'and is hidden').toHaveCount(0, { timeout });
  }

  async chooseRadio(group, value) {
    const radios = group.getByRole('radio');
    const count = await radios.count();
    for (let i = 0; i < count; i += 1) {
      const radio = radios.nth(i);
      if ((await radio.getAttribute('value')) === value || (await radio.getAttribute('aria-label')) === value || (await radio.evaluate((e) => e.labels?.[0]?.textContent?.trim() ?? '')) === value) {
        await radio.check();
        return;
      }
    }
    throw new Error(`no radio button of the group has the value or label ${value}`);
  }

  async mark(name) {
    await this.page.evaluate((n) => {
      window.__journeyMarks = { ...window.__journeyMarks, [n]: true };
    }, name);
  }

  async expectNoReload(name) {
    expect(await this.page.evaluate((n) => window.__journeyMarks?.[n] === true, name), `the document marked ${name} was not reloaded`).toBe(true);
  }

  async expectNoOverflow() {
    const wide = await this.page.evaluate(() => {
      const width = document.documentElement.clientWidth;
      if (document.documentElement.scrollWidth <= width) return [];
      const over = [...document.querySelectorAll('body *')].filter((e) => e.getBoundingClientRect().right > width + 0.5);
      return over.length ? over.slice(0, 5).map((e) => `${e.tagName.toLowerCase()}${e.id ? `#${e.id}` : ''}${[...e.classList].map((c) => `.${c}`).join('')}`) : ['the document'];
    });
    expect(wide, 'elements wider than the viewport').toEqual([]);
  }

  async expectBeside(a, b, side) {
    await expect(a).toBeVisible();
    await expect(b).toBeVisible();
    const [x, y] = [await a.boundingBox(), await b.boundingBox()];
    const holds = {
      left: x.x + x.width <= y.x + 1,
      right: x.x >= y.x + y.width - 1,
      above: x.y + x.height <= y.y + 1,
      below: x.y >= y.y + y.height - 1,
    }[side];
    expect(holds, `a is ${side} of b: ${JSON.stringify(x)} against ${JSON.stringify(y)}`).toBe(true);
  }

  async emulate({ colorScheme, reducedMotion, touch, mobile }) {
    const t = this.current;
    if (touch !== undefined || mobile !== undefined) {
      // A browser context fixes touch and mobile, so the browser gets a new one before it navigates.
      const context = await this.browser.newContext({ baseURL: this.baseURL, viewport: t.page.viewportSize(), hasTouch: touch ?? false, isMobile: mobile ?? false });
      this.owned.push(context);
      Object.assign(t, { context, page: await context.newPage() });
      await this.instrument(t);
    }
    const media = { ...(colorScheme ? { colorScheme } : {}), ...(reducedMotion ? { reducedMotion } : {}) };
    if (Object.keys(media).length) await t.page.emulateMedia(media);
  }

  async axe(name) {
    const results = await new AxeBuilder({ page: this.page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa']).analyze();
    const problems = results.violations.map((v) => `${v.id}: ${v.help} (${v.nodes.length}) ${v.nodes[0]?.target}`);
    expect(problems, `accessibility problems at ${name}`).toEqual([]);
  }

  // ---- requests ----

  recordRequests(name) {
    this.current.logs.set(name, []);
  }

  async expectRequests(name, to, { only = false, atLeast = 1, fromWorker = false } = {}) {
    const log = this.current.logs.get(name);
    const matching = () => log.filter((e) => to.test(e.url));
    await expect.poll(() => matching().length, { message: `requests in log ${name} to ${to}` }).toBeGreaterThanOrEqual(atLeast);
    if (only) expect(log.filter((e) => !to.test(e.url)).map((e) => e.url), `requests in log ${name} not to ${to}`).toEqual([]);
    if (fromWorker) {
      expect(this.page.workers().length, 'workers of the page').toBeGreaterThan(0);
      const main = new Set(await this.page.evaluate(() => window.__journeyCalls ?? []));
      expect(matching().filter((e) => !SCRIPT_KINDS.includes(e.kind) || main.has(e.url)).map((e) => `${e.kind} ${e.url}`), 'requests the page itself made rather than a worker').toEqual([]);
    }
  }

  expectNoRequest(name, path) {
    const log = this.current.logs.get(name);
    expect(log.filter((e) => path.test(new URL(e.url).pathname)).map((e) => e.url), `requests in log ${name} to ${path}`).toEqual([]);
  }

  async apiCall(call) {
    const { method, path, host, headers = {}, body, as, anonymous, expectStatus, expectJson = {}, expectBodyIncludes = [], expectBodyExcludes = [], capture = {} } = call;
    const target = host ? `${this.scheme()}//${hostOf(host)}${this.sub(path)}` : this.sub(path);
    const sent = Object.fromEntries(Object.entries(headers).map(([k, v]) => [k, onSite(this.sub(v))]));
    if (!Object.keys(sent).some((k) => k.toLowerCase() === 'x-correlation-id')) {
      this.calls += 1;
      sent['x-correlation-id'] = `t-${Date.now().toString(36)}-${this.calls}`;
    }
    for (const [k, v] of Object.entries(sent)) if (k.toLowerCase() === 'x-correlation-id') this.correlations.add(v);
    let api;
    if (anonymous) {
      api = await apiRequest.newContext({ baseURL: this.baseURL });
      this.disposables.push(api);
    } else {
      api = (as === undefined ? this.current : this.sessions.get(as)).context.request;
    }
    const options = { method, headers: sent, failOnStatusCode: false, maxRedirects: 0, ...(body === undefined ? {} : { data: this.subDeep(body) }) };
    const what = `${method} ${path}`;
    if (host && unpublished(host)) {
      // The external stack publishes only the site: nothing may answer at another port.
      expect(expectStatus === undefined || expectStatus >= 400, `${what} expects ${expectStatus} from a host the stack under test does not publish`).toBe(true);
      await expect(api.fetch(target, { ...options, timeout: 5_000 }), `${what} at ${target} is unreachable`).rejects.toThrow();
      return;
    }
    const response = await api.fetch(...(await this.loopback(target, options, anonymous ? null : (as === undefined ? this.current : this.sessions.get(as)).context)));
    this.lastResponse = response;
    const text = await response.text();
    if (expectStatus !== undefined) expect(response.status(), `${what}: the status (reply ${text.slice(0, 300)})`).toBe(expectStatus);
    for (const s of expectBodyIncludes) expect(text.includes(this.sub(s)), `${what}: the reply holds ${s}`).toBe(true);
    for (const s of expectBodyExcludes) expect(text.includes(this.sub(s)), `${what}: the reply does not hold ${s}`).toBe(false);
    if (Object.keys(expectJson).length || Object.keys(capture).length) {
      let json;
      try {
        json = JSON.parse(text);
      } catch {
        throw new Error(`${what}: the reply is not JSON: ${text.slice(0, 300)}`);
      }
      for (const [p, v] of Object.entries(expectJson)) expect(at(json, p), `${what}: ${p}`).toEqual(this.subDeep(v));
      for (const [name, p] of Object.entries(capture)) {
        const v = at(json, p);
        expect(v !== undefined && v !== null && typeof v !== 'object', `${what}: ${p} is a value to capture`).toBe(true);
        this.captures.set(name, String(v));
      }
    }
  }

  // ---- cookies and captures ----

  async cookie(name) {
    const host = new URL(this.page.url()).hostname;
    return (await this.context.cookies()).find((c) => c.name === name && (c.domain === host || (c.domain.startsWith('.') && `.${host}`.endsWith(c.domain))));
  }

  async expectCookie({ name, absent = false, attributes = {} }) {
    if (absent) {
      await expect.poll(async () => (await this.cookie(name)) === undefined, { message: `no cookie ${name}` }).toBe(true);
      return;
    }
    await expect.poll(async () => (await this.cookie(name)) !== undefined, { message: `a cookie ${name}` }).toBe(true);
    const c = await this.cookie(name);
    const got = {};
    for (const k of ['secure', 'httpOnly', 'sameSite', 'path']) if (attributes[k] !== undefined) got[k] = c[k];
    if (attributes.hostPrefix !== undefined) got.hostPrefix = name.startsWith('__Host-') && c.secure && c.path === '/' && !c.domain.startsWith('.');
    expect(got, `the attributes of cookie ${name}`).toEqual(attributes);
  }

  /**
   * A name under `.localhost` is the loopback address (RFC 6761), which browsers know and Node's
   * resolver may not: such a request goes to 127.0.0.1 with the name as its Host, and carries the
   * cookies the browser holds for the name, which the context would otherwise match by address.
   */
  async loopback(target, options, context) {
    const url = new URL(target, this.baseURL);
    if (!url.hostname.endsWith('.localhost')) return [target, options];
    const headers = { ...options.headers, host: url.host };
    if (context && !Object.keys(headers).some((k) => k.toLowerCase() === 'cookie')) {
      const cookies = await context.cookies(url.href);
      if (cookies.length) headers.cookie = cookies.map((c) => `${c.name}=${c.value}`).join('; ');
    }
    url.hostname = '127.0.0.1';
    return [url.href, { ...options, headers }];
  }

  async setCookie({ name, value, host, attributes = {} }) {
    await this.context.addCookies([{
      name,
      value: this.sub(value),
      // By domain and path, as a browser stores it: a cookie has no port, and a secure one set
      // through an http address is refused.
      domain: hostParts(hostOf(host)).name,
      path: attributes.path ?? '/',
      secure: attributes.secure ?? false,
      httpOnly: attributes.httpOnly ?? false,
      ...(attributes.sameSite ? { sameSite: attributes.sameSite } : {}),
    }]);
  }

  async captureCookie(name, cookie) {
    const c = await this.cookie(cookie);
    expect(c?.value, `cookie ${cookie} to capture`).toBeTruthy();
    this.captures.set(name, c.value);
  }

  async captureHeader(name, header) {
    const value = this.lastResponse?.headers()[header.toLowerCase()];
    expect(value, `header ${header} of the last response to capture`).toBeTruthy();
    this.captures.set(name, value);
  }

  async captureText(name, locator) {
    await expect(locator).toBeVisible();
    const text = ((await locator.textContent()) ?? '').replace(/\s+/g, ' ').trim();
    expect(text, 'the text to capture').not.toBe('');
    this.captures.set(name, text);
  }

  async captureAttribute(name, locator, attribute) {
    await expect(locator).toBeVisible();
    const value = attribute === 'value' ? await locator.inputValue() : await locator.getAttribute(attribute);
    expect(value, `attribute ${attribute} to capture`).not.toBeNull();
    this.captures.set(name, value);
  }

  /**
   * The latest message to an address in the development mail outbox that no earlier captureMail of
   * this journey took, bound by a pattern to a name.
   * Only a stack started for development answers (STRATA_DEV), and only to the site's owner, so the
   * browser that reads it (`as`, or the current one) is signed in as the owner. The text of the
   * message is never printed: it holds links that sign people in.
   */
  async captureMail({ to, pattern, name, as, timeout = 8_000 }) {
    const t = as === undefined ? this.current : this.sessions.get(as);
    const origin = new URL(this.baseURL).origin;
    const address = this.sub(to).trim().toLowerCase();
    const re = this.re(pattern);
    const send = async (method, path, extra = {}) => {
      const options = { method, headers: { origin, ...extra.headers }, failOnStatusCode: false, maxRedirects: 0, ...(extra.data === undefined ? {} : { data: extra.data }) };
      return t.context.request.fetch(...(await this.loopback(path, options, t.context)));
    };
    const session = await send('GET', '/api/session');
    expect(session.status(), 'GET /api/session').toBe(200);
    const csrf = (await session.json()).session?.csrf_token;
    expect(csrf, 'the request token of the browser that reads the mail outbox').toBeTruthy();
    let value;
    const read = async () => {
      const reply = await send('POST', '/api/dev/mail-outbox', { headers: { 'x-csrf-token': csrf, 'content-type': 'application/json' }, data: {} });
      expect(reply.status(), 'POST /api/dev/mail-outbox (the stack must run with STRATA_DEV and the browser must be signed in as the site owner)').toBe(200);
      const mine = ((await reply.json()).messages ?? []).filter((mail) => String(mail.to).trim().toLowerCase() === address && !this.mailTaken.has(String(mail.text)));
      const text = mine.length ? String(mine[mine.length - 1].text) : '';
      const hit = mine.length ? re.exec(text) : null;
      value = hit ? (hit[1] ?? hit[0]) : undefined;
      if (value !== undefined) this.mailTaken.add(text);
      return value !== undefined;
    };
    await expect.poll(read, { message: `the latest mail to ${address} in the development mail outbox, not taken before, holds what the pattern matches`, timeout }).toBe(true);
    this.captures.set(name, value);
  }

  // ---- live notices ----

  /** A live notice arrived and then the open screen refetched its view, with no navigation between. */
  async waitFor(bound, timeout) {
    const t = this.current;
    const screen = this.screen();
    expect(bound, `the open screen ${screen} (at ${t.page.url()}) is refreshed by the event`).toContain(screen);
    const refreshed = () => {
      const path = new URL(t.page.url()).pathname;
      return t.notices.some((n) => n.seq > t.mark && n.nav === t.navs && n.path === path && t.views.some((v) => v.seq > n.seq && v.nav === n.nav && v.path === path && v.done));
    };
    await expect.poll(refreshed, { message: 'a live notice, then the open screen refetching its view', timeout }).toBe(true);
    t.mark = this.seq;
  }

  /** No live notice reaches this browser for a while (counted from when it was last left). */
  async expectNoEvent(forMs) {
    const t = this.current;
    await t.page.waitForTimeout(forMs);
    expect(t.notices.filter((n) => n.seq > t.mark).length, `live notices in the last ${forMs} ms and since this browser was left`).toBe(0);
  }

  // ---- logs ----

  /** The lines written since the journey began, with a stable key each. */
  logLines(texts = readLogs()) {
    const out = [];
    for (const [key, text] of texts) {
      if (text === null) continue;
      let from = this.logFrom.get(key) ?? 0;
      if (from > text.length) from = 0;
      let pos = from;
      for (const raw of text.slice(from).split('\n')) {
        const start = pos;
        pos += raw.length + 1;
        const line = raw.trim();
        if (!line) continue;
        let json = null;
        try {
          json = JSON.parse(line.slice(Math.max(0, line.indexOf('{'))));
        } catch {
          json = null;
        }
        out.push({ key: `${key}@${start}`, text: raw, json: json && typeof json === 'object' ? json : null });
      }
    }
    return out;
  }

  async logScan(patterns) {
    await settled();
    const texts = readLogs();
    for (const [key, text] of texts) expect(text, `the log ${key}`).not.toBeNull();
    const lines = this.logLines(texts);
    expect(lines.length, 'log lines written during the journey').toBeGreaterThan(0);
    for (const pattern of patterns) {
      // The positions only: a matching line holds what must not be printed.
      expect(lines.filter((l) => pattern.test(l.text)).map((l) => l.key), `log lines matching a forbidden pattern (${pattern.source.length} characters)`).toEqual([]);
    }
  }

  async expectLog(service, event, { level, fields, members, timeout }) {
    let found;
    const find = () => {
      found = this.logLines().find((l) => l.json && !this.claimed.has(l.key) && l.json.service === service && l.json.event === event && Object.entries(fields).every(([k, v]) => l.json[k] === v));
      return found !== undefined;
    };
    await expect.poll(find, { message: `a ${service} log line ${event} with ${JSON.stringify(fields)}`, timeout }).toBe(true);
    this.claimed.add(found.key);
    const line = found.json;
    expect(line.level, `the level of ${event}`).toBe(level);
    expect(typeof line.ts, `the time of ${event}`).toBe('number');
    expect(Object.keys(line).filter((k) => !RECORD_MEMBERS.includes(k) && !members.includes(k)), `members of ${event} its allowlist does not name`).toEqual([]);
    expect(typeof line.correlation === 'string' && this.correlations.has(line.correlation), `the correlation ${line.correlation} of ${event} is one this journey's browsers sent`).toBe(true);
    const services = new Set(Object.keys(LOG_FILES));
    if (services.size > 1) {
      await expect.poll(() => this.logLines().some((l) => l.json && l.json.service !== service && l.json.correlation === line.correlation), {
        message: `another service logged the request ${line.correlation} that caused ${event}`,
        timeout,
      }).toBe(true);
    }
  }
}
"""

CONFIG = r"""// Runs the generated journeys against the stack of the hand-written suite and writes a JUnit report.
// Expected at tests/e2e/generated/playwright.generated.config.js. With
// STRATA_E2E_BASE_URL it starts nothing and runs against that stack instead.
import { defineConfig } from '@playwright/test';
import base from '../playwright.config.js';

const report = new URL('../../../var/test-results/e2e-junit.xml', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const external = process.env.STRATA_E2E_BASE_URL;
// The servers of the stack the journeys run against: all of the hand-written suite's but the
// stacks a project of its own addresses (such as the development loop), which serve other tests.
const others = (base.projects ?? []).map((p) => p.use?.baseURL).filter(Boolean);
const servers = (base.webServer ?? []).filter((s) => !others.some((url) => s.url.startsWith(url)));

export default defineConfig({
  ...base,
  testDir: '.',
  testMatch: '*.spec.js',
  outputDir: '../test-results',
  reporter: [['list'], ['junit', { outputFile: report }]],
  use: { ...base.use, ...(external ? { baseURL: external } : {}) },
  projects: [{ name: 'generated' }],
  webServer: external ? [] : servers,
});
"""

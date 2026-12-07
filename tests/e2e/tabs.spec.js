// Several tabs of one browser: one cookie, one session, a kernel worker per tab, and one socket per
// principal, held by the leader tab and relayed to the others (D-FE-3, FE-116).
//
// The offline write queue (D-FE-5) is not built. These tests check what the design has to hold: a
// change of session in one tab reaches the others, a stale tab never writes as someone else, two
// tabs never overwrite each other silently, the socket count does not grow with the tabs, and the
// socket passes to another tab when its tab closes or freezes.
import { expect, test } from '@playwright/test';

const BASE = (process.env.STRATA_E2E_BASE_URL ?? 'http://127.0.0.1:4200').replace(/\/$/, '');

async function ready(page) {
  await page.locator('main[data-page]:not([data-page="loading"])').waitFor();
}

async function open(page, path) {
  await page.goto(path);
  await ready(page);
}

async function signIn(page, name) {
  await open(page, '/login');
  await page.getByLabel('Name').fill(name);
  await page.getByLabel('Password').fill(`strata-dev-${name}`);
  await page.getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Writing desk' })).toBeVisible();
}

async function mark(page) {
  await page.evaluate(() => {
    window.__notReloaded = true;
  });
}

async function stillTheSameDocument(page) {
  expect(await page.evaluate(() => window.__notReloaded === true)).toBe(true);
}

async function live(page) {
  await expect(page.locator('.colophon__live')).toHaveAttribute('data-connection', 'open');
}

async function csrfOf(page) {
  return (await (await page.request.get('/api/session')).json()).session.csrf_token;
}

const cleanups = [];
test.afterEach(async ({ browser }) => {
  while (cleanups.length) {
    try {
      await cleanups.pop()(browser);
    } catch (error) {
      console.warn(`cleanup failed: ${error.message}`);
    }
  }
});

async function deletePostsTitled(browser, title) {
  const page = await (await browser.newContext()).newPage();
  await signIn(page, 'admin');
  const headers = { origin: BASE, 'x-csrf-token': await csrfOf(page) };
  const posts = (await (await page.request.get('/api/view?path=/desk')).json()).data.posts.filter((row) => row.fields.title === title);
  for (const row of posts) await page.request.post('/api/records', { data: { op: 'delete', object: 'post', id: row.id, version: row.version }, headers });
  await page.context().close();
}

async function writeDraft(page, title) {
  cleanups.push((browser) => deletePostsTitled(browser, title));
  await page.getByRole('link', { name: 'Write a new article' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'New article' })).toBeVisible();
  await page.getByLabel('Title').fill(title);
  await page.getByLabel('Text', { exact: true }).fill('A paragraph written by the tab test.');
  await page.getByRole('button', { name: 'Save draft' }).click();
  await expect(page.locator('.toast', { hasText: 'Draft saved.' })).toBeVisible();
  await expect(page.getByRole('heading', { level: 1, name: 'Edit article' })).toBeVisible();
}

test('signing out in one tab signs out every tab of the browser, without a reload', async ({ context }) => {
  const a = await context.newPage();
  await signIn(a, 'tomasz');
  const b = await context.newPage();
  await open(b, '/desk');
  await expect(b.getByRole('heading', { level: 1, name: 'Writing desk' })).toBeVisible();
  await live(a);
  await live(b);
  await mark(b);
  const token = await csrfOf(b);

  await a.getByRole('button', { name: 'Sign out', exact: true }).click();
  await expect(a.locator('.toast', { hasText: 'Signed out.' })).toBeVisible();

  // The other tab hears it on its own socket and drops what it held of the person.
  await expect(b.locator('.toast', { hasText: 'You have been signed out.' })).toBeVisible();
  await expect(b.getByRole('heading', { level: 1, name: 'Sign in to continue' })).toBeVisible();
  await stillTheSameDocument(b);
  // A write with the token the tab held is refused.
  const write = await b.request.post('/api/records', { data: { op: 'create', object: 'post', fields: { title: 'x' } }, headers: { origin: BASE, 'x-csrf-token': token } });
  expect(write.status()).toBe(401);
});

test('when another person signs in in one tab, a tab still showing the first person never writes as the second', async ({ context }) => {
  const a = await context.newPage();
  await signIn(a, 'tomasz');
  const b = await context.newPage();
  await open(b, '/desk');
  await live(b);
  const tomaszToken = await csrfOf(b);

  await a.getByRole('button', { name: 'Sign out', exact: true }).click();
  await expect(a.locator('.toast', { hasText: 'Signed out.' })).toBeVisible();
  await signIn(a, 'ines');

  // The cookie is now Inès's. A request carrying Tomasz's token, which a tab that has not caught up
  // still holds, is refused as stale: the token is bound to the session, not to the browser.
  const stale = await b.request.post('/api/records', { data: { op: 'create', object: 'post', fields: { title: 'Written as the wrong person' } }, headers: { origin: BASE, 'x-csrf-token': tomaszToken } });
  expect(stale.status()).toBe(403);

  // The tab itself fell back to signed out when Tomasz's session ended, and shows nothing of his.
  await expect(b.getByRole('heading', { level: 1, name: 'Sign in to continue' })).toBeVisible();
  // Once it reads the page again it is Inès's desk, for Inès; never Tomasz's under Inès's cookie.
  await open(b, '/desk');
  await expect(b.getByRole('heading', { level: 1, name: 'Writing desk' })).toBeVisible();
  const session = (await (await b.request.get('/api/session')).json()).session;
  expect(session.csrf_token).not.toBe(tomaszToken);
  await expect(b.getByRole('row', { name: /Notes Toward a Workbench/ })).toContainText('Draft');
});

test('two tabs editing the same article: the later save is refused as a conflict, the first is kept', async ({ context }) => {
  const a = await context.newPage();
  await signIn(a, 'tomasz');
  await writeDraft(a, 'Two Tabs One Draft');
  const address = a.url();
  const b = await context.newPage();
  await open(b, address);
  await expect(b.getByLabel('Title')).toHaveValue('Two Tabs One Draft');

  await a.getByLabel('Excerpt').fill('Written in the first tab.');
  await a.getByRole('button', { name: 'Save draft' }).click();
  await expect(a.locator('.toast', { hasText: 'Draft saved.' })).toBeVisible();

  await b.getByLabel('Excerpt').fill('Written in the second tab.');
  await b.getByRole('button', { name: 'Save draft' }).click();
  // The second tab heard the first tab's save (through the leader tab's socket, D-FE-3) and says
  // so; the save is refused, never written over the first tab's.
  await expect(b.getByRole('alert').first()).toContainText('Someone else saved this article while you were editing');

  const c = await context.newPage();
  await open(c, address);
  await expect(c.getByLabel('Excerpt')).toHaveValue('Written in the first tab.');
});

test('text typed in one tab is kept when another tab signs out', async ({ context }) => {
  // Known gap: D-FE-13 (decided) keeps the person's own typed text through a session end, with a
  // "copy and dismiss" action; the kernel's clearUserState drops the editor and its text instead.
  // Marked as failing so the suite stays a true record; it fails loudly once the gap is closed.
  test.fail();
  const a = await context.newPage();
  await signIn(a, 'tomasz');
  await writeDraft(a, 'Kept Through A Sign Out');
  const b = await context.newPage();
  await open(b, a.url());
  await live(b);
  await b.getByLabel('Excerpt').fill('Typed but not saved.');

  await open(a, '/desk');
  await a.getByRole('button', { name: 'Sign out', exact: true }).click();
  await expect(b.locator('.toast', { hasText: 'You have been signed out.' })).toBeVisible();
  // FE (D-FE-13): the person's own typed text is not discarded by a session change it did not make.
  await expect(b.getByLabel('Excerpt')).toHaveValue('Typed but not saved.');
});

async function role(page) {
  return page.locator('.colophon__live').getAttribute('data-live-role');
}

/** The tabs that lead, once exactly one does. */
async function oneLeader(tabs) {
  let leaders = [];
  await expect.poll(async () => {
    leaders = [];
    for (const tab of tabs) if ((await role(tab)) === 'leader') leaders.push(tab);
    return leaders.length;
  }, { timeout: 20_000 }).toBe(1);
  return leaders[0];
}

/** Another person, in another browser, writes a draft: a change the admin's desk shows. */
async function publishElsewhere(browser, title) {
  const page = await (await browser.newContext()).newPage();
  await signIn(page, 'tomasz');
  await writeDraft(page, title);
  await page.context().close();
}

test('nine tabs of one person share one socket: one tab leads, and every tab is live and hears a change', async ({ context, browser }) => {
  // Verifies: FE-116, FE-117
  // Each tab holding its own socket stopped live updates in a ninth tab at the per-session cap of
  // eight sockets (limits.rs); one leader per principal holds the browser's socket (D-FE-3).
  test.setTimeout(90_000);
  const sockets = [];
  context.on('page', (page) => page.on('websocket', (ws) => sockets.push(ws.url())));
  const first = await context.newPage();
  await signIn(first, 'admin');
  const tabs = [first];
  for (let i = 1; i < 9; i += 1) {
    const tab = await context.newPage();
    await open(tab, '/desk');
    tabs.push(tab);
  }
  for (const tab of tabs) await live(tab);
  await oneLeader(tabs);
  const title = `Heard In Nine Tabs ${Date.now()}`;
  await publishElsewhere(browser, title);
  for (const tab of tabs) await expect(tab.getByText(title).first()).toBeVisible({ timeout: 15_000 });
  // The tabs opened sockets only as leaders: the visitor's before signing in, then the person's.
  expect(sockets.length).toBeLessThanOrEqual(3);
});

test('when the leading tab closes, another tab takes the socket over without a reload', async ({ context, browser }) => {
  // Verifies: FE-118
  test.setTimeout(90_000);
  const first = await context.newPage();
  await signIn(first, 'admin');
  const tabs = [first];
  for (let i = 1; i < 3; i += 1) {
    const tab = await context.newPage();
    await open(tab, '/desk');
    tabs.push(tab);
  }
  for (const tab of tabs) await mark(tab);
  const leader = await oneLeader(tabs);
  await leader.close();
  const rest = tabs.filter((tab) => tab !== leader);
  await oneLeader(rest);
  for (const tab of rest) await live(tab);
  const title = `Heard After A Handover ${Date.now()}`;
  await publishElsewhere(browser, title);
  for (const tab of rest) {
    await expect(tab.getByText(title).first()).toBeVisible({ timeout: 15_000 });
    await stillTheSameDocument(tab);
  }
});

/**
 * Freeze a tab as the browser freezes a background tab: the page, and its kernel worker with it.
 * CDP's page lifecycle freezes the page only, so the worker's JavaScript is paused in the debugger
 * as well: no beat, no timer and no message runs in it until it thaws. Returns the thaw.
 */
async function freeze(context, page) {
  const cdp = await context.newCDPSession(page);
  const attached = new Promise((resolve) => {
    cdp.on('Target.attachedToTarget', (event) => {
      if (event.targetInfo.type === 'worker') resolve(event.sessionId);
    });
  });
  await cdp.send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: false, flatten: false });
  const worker = await attached;
  let id = 0;
  const inWorker = (method) => cdp.send('Target.sendMessageToTarget', { sessionId: worker, message: JSON.stringify({ id: (id += 1), method }) });
  await inWorker('Debugger.enable');
  await inWorker('Debugger.pause');
  await cdp.send('Page.setWebLifecycleState', { state: 'frozen' });
  return async () => {
    await inWorker('Debugger.resume');
    await cdp.send('Page.setWebLifecycleState', { state: 'active' });
  };
}

test('a frozen leading tab is replaced, and steps down when it thaws', async ({ context, browser }) => {
  // Verifies: FE-118
  test.setTimeout(90_000);
  const first = await context.newPage();
  await signIn(first, 'admin');
  const second = await context.newPage();
  await open(second, '/desk');
  const tabs = [first, second];
  const leader = await oneLeader(tabs);
  const other = tabs.find((tab) => tab !== leader);
  const thaw = await freeze(context, leader);
  // The follower hears no beat for several beats and takes the lock over (leader.js STALE_MS).
  await expect(other.locator('.colophon__live')).toHaveAttribute('data-live-role', 'leader', { timeout: 30_000 });
  await live(other);
  const title = `Heard While Frozen ${Date.now()}`;
  await publishElsewhere(browser, title);
  await expect(other.getByText(title).first()).toBeVisible({ timeout: 15_000 });
  await thaw();
  // Thawed, it finds its lock taken: it follows, and catches up on what it missed.
  await expect(leader.locator('.colophon__live')).toHaveAttribute('data-live-role', 'follower', { timeout: 15_000 });
  await oneLeader(tabs);
  await expect(leader.getByText(title).first()).toBeVisible({ timeout: 15_000 });
});

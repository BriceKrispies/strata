// The Reports screen of Demo 1 (D-8707): over more orders than the scan bound, the aggregate computed
// from the records is refused with scan-bound-exceeded, the same aggregate is answered from its
// maintained summary reading no record, and Verify recounts every order and finds the summary equal.
// Run by tests/e2e/reports.config.js against the stack scripts/demo-scale.mjs starts.
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

async function ready(page) {
  await page.locator('main[data-page]:not([data-page="loading"])').waitFor();
}

async function signIn(page, name) {
  await page.goto('/login');
  await ready(page);
  await page.getByLabel('Name').fill(name);
  await page.getByLabel('Password').fill(`strata-dev-${name}`);
  await page.getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Writing desk' })).toBeVisible();
}

test('an aggregate refused over the scan bound is answered from its summary, and the recount equals it', async ({ page }) => {
  await signIn(page, 'admin');
  await page.getByRole('link', { name: 'Reports', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Reports' })).toBeVisible();
  await expect(page.locator('main[data-page="reports"]')).toBeVisible();

  const orders = page.locator('tr[data-summary="orders"]');
  await expect(orders).toContainText(/ready, 1 groups/);

  // From the records: more orders than the window, so the kernel refuses and names the rule.
  await orders.getByRole('button', { name: 'Compute orders from the records' }).click();
  const refused = page.locator('[data-answer="refused"]').first();
  await expect(refused).toContainText('scan-bound-exceeded');
  await expect(refused).toContainText('scan commerce__order in id order');

  // From the summary: answered, reading no record.
  await orders.getByRole('button', { name: 'Answer orders from the summary' }).click();
  const answered = page.locator('[data-answer="summary"]').first();
  await expect(answered).toContainText('from the summary');
  await expect(answered).toContainText('0 records read');
  await expect(answered).toContainText('read summary orders_report.orders: ready');
  const total = Number(await answered.locator('tbody td').nth(1).textContent());
  expect(total).toBeGreaterThan(10_000);

  // Verify: every order recounted, equal to the summary.
  await orders.getByRole('button', { name: 'Verify orders by a full recount' }).click();
  const recount = page.locator('[data-recount]').first();
  await expect(recount).toHaveAttribute('data-recount', 'equal');
  await expect(recount).toContainText(`${total} records read`);

  // A grouped summary: revenue by month and currency, answered and verified the same way.
  const revenue = page.locator('tr[data-summary="revenue_by_month"]');
  await revenue.getByRole('button', { name: 'Answer revenue_by_month from the summary' }).click();
  await expect(page.locator('[data-answer="summary"]').nth(1)).toContainText(/groups from the summary/);
  await revenue.getByRole('button', { name: 'Verify revenue_by_month by a full recount' }).click();
  await expect(page.locator('[data-recount]').nth(1)).toHaveAttribute('data-recount', 'equal');

  const scan = await new AxeBuilder({ page }).include('main').analyze();
  expect(scan.violations.map((v) => v.id)).toEqual([]);
});

test('a member outside the audience sees the declaration, not the state, and is offered no recount', async ({ page }) => {
  await signIn(page, 'tomasz');
  await page.goto('/reports');
  await ready(page);
  await expect(page.getByRole('heading', { level: 1, name: 'Reports' })).toBeVisible();
  const orders = page.locator('tr[data-summary="orders"]');
  await expect(orders.getByRole('button', { name: 'Answer orders from the summary' })).toBeVisible();
  await expect(orders.getByRole('button', { name: /Verify/ })).toHaveCount(0);
  await expect(orders).toContainText('not shared with you');
  await expect(orders).not.toContainText(/groups/);
  // The author holds no role of the summary's audience: the aggregate is computed from the records,
  // and over more orders than the bound it is refused.
  await orders.getByRole('button', { name: 'Answer orders from the summary' }).click();
  await expect(page.locator('[data-answer]').first()).toHaveAttribute('data-answer', /refused|records/);
});

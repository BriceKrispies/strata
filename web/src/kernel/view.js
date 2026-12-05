// View-model derivation: everything the main thread needs to draw, and nothing else.
// Pure and serialisable. The main thread never sees kernel state, only this.
// @ts-check

import { connectionOf } from './leadership.js';
import { hrefFor } from '../generated/routes.js';
import { SIGN_IN_PATH, SIGN_IN_SCREEN, guardedView, navigation, pageTitle as statedTitle, screenOfView } from '../generated/screens.js';
import { pageBuilderOf } from './page-builders.js';
import { matchTenantRoute, partOf, tenantPage, tenantScreenOfView, tenantScreens } from './tenant-ui.js';
import { hrefOf } from './update.js';
// The publication's page builders register themselves; a product's are registered the same way
// (`registerPageBuilder`), by a module the entry point imports, without editing this file.
import './publication-pages.js';

/** What the interpreter of tenant screens is told besides the part and the model. */
function tenantContext(state, signedIn) {
  const moreRequest = state.view.more ? state.pending?.[state.view.more] : null;
  return {
    forms: state.tenant.forms,
    confirm: state.tenant.confirm,
    signedIn,
    now: typeof state.view.at === 'number' ? state.view.at : undefined,
    screens: tenantScreens(state.ui),
    moreLoading: typeof moreRequest?.section === 'string' ? moreRequest.section : null,
  };
}

function page(state) {
  const { view, session } = state;
  if (view.status === 'loading' && !view.model) {
    // A tenant screen whose part the page holds is drawn at once, each section as its skeleton.
    const signedIn = session?.authenticated === true;
    const match = matchTenantRoute(state.ui, state.route.path, state.route.query);
    const part = match ? partOf(state.ui, match.entry) : null;
    if (match && part && (match.entry.auth !== 'session' || signedIn)) return tenantPage(match.entry, part, null, tenantContext(state, signedIn));
    return { kind: 'loading' };
  }
  if (view.status === 'missing') return { kind: 'missing', path: state.route.path };
  // The gateway refuses a view that needs a session before it is read (unauthenticated, 401): a
  // visitor without one is asked to sign in, as a guarded page is, and that is not a failure.
  if (view.status === 'error' && view.error?.code === 'unauthenticated' && session?.authenticated !== true) {
    return { kind: 'signin_required', next: hrefOf(state.route) };
  }
  if (view.status === 'error') return { kind: 'error', message: view.error?.message ?? 'The page could not be loaded.' };
  const model = view.model;
  const d = model.data;
  const signedIn = session?.authenticated === true;
  const canWrite = signedIn && (session.may?.post ?? []).includes('create');
  // A view a screen of the tenant's interface definition shows is drawn by the interpreter, from
  // the screen's part (D-8250, INT-3257).
  const tenant = tenantScreenOfView(state.ui, model.view);
  if (tenant) {
    if (tenant.auth === 'session' && !signedIn) return view.status === 'loading' ? { kind: 'loading' } : { kind: 'signin_required', next: hrefOf(state.route) };
    const part = partOf(state.ui, tenant);
    if (!part) return { kind: 'loading' };
    return tenantPage(tenant, part, model, tenantContext(state, signedIn));
  }
  const guarded = guardedView(model.view);
  // While the next page is on its way, a guarded page the visitor just left is not shown again.
  if (guarded && !signedIn) return view.status === 'loading' ? { kind: 'loading' } : { kind: 'signin_required', next: hrefOf(state.route) };

  const build = pageBuilderOf(screenOfView(model.view)?.kind);
  if (build) return build(state, { model, d, session, signedIn, canWrite });
  // The tenant's interface definition is on its way: the view may be one of its screens.
  // A request made for the former person does not count: its reply will be dropped.
  const asking = Object.values(state.pending ?? {}).some((p) => p.kind === 'ui.manifest' && (p.generation ?? 0) === (state.generation ?? 0));
  if (asking) return { kind: 'loading' };
  // A visitor is not served screens for signed-in people, so a view no screen of theirs shows
  // may be one: they are asked to sign in rather than told there is nothing here.
  return !signedIn && state.ui?.manifest ? { kind: 'signin_required', next: hrefOf(state.route) } : { kind: 'missing', path: state.route.path };
}

/** The titles of the states the page frame shows itself, which no screen states. */
const FRAME_TITLES = {
  loading: '',
  missing: 'Page not found',
  error: 'Something went wrong',
  forbidden: 'Not allowed',
  signin_required: 'Sign in',
};

/**
 * The title of the page: a frame state's, else the page's own (`pageTitle`), else the one the
 * screen of the view states (generated).
 * @param {any} p @param {any} model
 */
function titleOf(p, model) {
  if (p.kind in FRAME_TITLES) return FRAME_TITLES[/** @type {keyof typeof FRAME_TITLES} */ (p.kind)];
  if (typeof p.pageTitle === 'string') return p.pageTitle;
  return statedTitle(model?.view, model) ?? '';
}

/**
 * Derive the view model.
 * @param {ReturnType<typeof import('./update.js').initialState>} state
 */
export function view(state) {
  const built = page(state);
  const { pageTitle: _own, ...p } = built;
  const session = state.session;
  const signedIn = session?.authenticated === true;
  const path = state.route.path;
  const pageTitle = titleOf(built, state.view.model);
  // The generated navigation: the entries this visitor may see, in the generated order.
  const entries = navigation(path, signedIn).map(({ href, label, area, current }) => ({ href, label, area, current }));
  const nav = entries.filter((e) => e.area === 'menu');
  // The publication's name: the one its site record gives, or, on a page whose view carries no
  // site record (the desk), the tenant's name the session names.
  const siteName = state.site.name || session?.tenant_name || '';
  const tools = entries.filter((e) => e.area === 'tools');
  return {
    title: pageTitle ? `${pageTitle} — ${siteName || 'Strata'}` : siteName || 'Strata',
    pageTitle,
    theme: {
      accent: state.theme.accent,
      paper: state.theme.paper,
      theme: state.theme.preset,
      scheme: state.theme.mode === 'auto' ? (state.theme.systemDark ? 'dark' : 'light') : state.theme.mode,
      mode: state.theme.mode,
    },
    shell: {
      siteName,
      tagline: state.site.tagline,
      nav,
      tools,
      menuOpen: state.menuOpen,
      searchQ: path === hrefFor('screen-search') ? state.route.query.q ?? '' : '',
      signedIn,
      userName: signedIn ? session.display_name : '',
      loginHref: SIGN_IN_SCREEN === null ? null : hrefFor(SIGN_IN_SCREEN, path === SIGN_IN_PATH ? {} : { next: hrefOf(state.route) }),
      connection: connectionOf(state),
      liveRole: state.live.role,
      refreshing: state.view.status === 'loading' && !!state.view.model,
    },
    page: p,
    toasts: state.toasts,
    announce: state.announce,
    focus: state.focus,
  };
}

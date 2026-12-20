"""The fixed text of the kernel modules `contracts.js`, `forms.js`, `actions.js` and
`live.js`, as `crates/spec-compiler/src/web_kernel.rs` writes it. A `@@NAME@@` stands
for the part the generator fills in (a `{name}` or `{}` of the Rust `format!`)."""

CONTRACTS_HEAD = r'''// @ts-check
// The contracts the kernel calls, as the BFF serves them: one request builder and one reply
// decoder per contract. Inputs and outputs are named in the contract's wire case.

/**
 * What the kernel's HTTP effect sends. `write` requests carry the session's request token.
 * @typedef {{ method: 'GET' | 'POST', path: string, body?: any, write: boolean }} Request
 */

/**
 * The properties of an object that have a value.
 * @param {Record<string, unknown>} values
 * @returns {Record<string, any>}
 */
function defined(values) {
  return Object.fromEntries(Object.entries(values).filter(([, v]) => v !== undefined));
}

/**
 * The address of the view endpoint for a screen's address and its other inputs.
 * @param {string} path
 * @param {[string, unknown][]} query
 * @returns {string}
 */
function viewPath(path, query) {
  const pairs = [['path', path], ...query.filter(([, v]) => v !== undefined && v !== null)];
  return `/api/view?${pairs.map(([k, v]) => `${encodeURIComponent(String(k))}=${encodeURIComponent(String(v))}`).join('&')}`;
}

/**
 * The declared members of a reply that it holds.
 * @param {any} body
 * @param {string[]} names
 * @returns {Record<string, any>}
 */
function pick(body, names) {
  /** @type {Record<string, any>} */
  const out = {};
  for (const name of names) {
    if (body != null && body[name] !== undefined) out[name] = body[name];
  }
  return out;
}

/**
 * A value as text: empty when absent.
 * @param {unknown} value
 * @returns {string}
 */
function text(value) {
  return value == null ? '' : String(value);
}

/**
 * A value as an endpoint takes it (an input's `encode`): trimmed, split into its trimmed
 * non-empty parts, made a number, and an empty value (an empty text, an empty list, false or
 * nothing) sent as null or left out. A value not given stays left out.
 * @param {unknown} value
 * @param {{ trim?: boolean, split?: string, number?: boolean, empty?: string }} how
 * @returns {any}
 */
function encoded(value, how) {
  if (value === undefined) return undefined;
  /** @type {any} */
  let v = value;
  if (how.trim) v = text(v).trim();
  if (how.split !== undefined) v = text(v).split(how.split).map((part) => part.trim()).filter(Boolean);
  if (how.number && v != null && v !== '') v = Number(v);
  const empty = v == null || v === '' || v === false || (Array.isArray(v) && v.length === 0);
  if (how.empty !== undefined && empty) return how.empty === 'null' ? null : undefined;
  return v;
}

'''

CONTRACTS_TAIL = r'''/**
 * The request of a contract with these inputs; `address` is the screen's address for a view
 * model.
 * @param {string} contract
 * @param {any} inputs
 * @param {string} [address]
 * @returns {Request}
 */
export function request(contract, inputs, address = '/') {
  switch (contract) {
@@ARG1@@
    default:
      throw new Error(`the web application does not call contract ${contract}`);
  }
}

/**
 * The outputs of a contract from its reply, given the inputs it was called with.
 * @param {string} contract
 * @param {any} body
 * @param {any} [inputs]
 * @returns {any}
 */
export function decode(contract, body, inputs = {}) {
  switch (contract) {
@@ARG2@@
    default:
      throw new Error(`the web application does not call contract ${contract}`);
  }
}

/**
 * How the BFF serves each contract: its route, and for the records endpoint the operation and
 * the object.
 * @type {Record<string, { method: 'GET' | 'POST', path: string, shape: 'json' | 'view' | 'records', op: string | null, object: string | null }>}
 */
export const BFF = {
@@ARG3@@
};
'''

FORMS = r'''// @ts-check
// The forms: their fields, initial values, choices, derived fields, client-side validation,
// the inputs a submission sends and what a success does. Values are named by field, in the wire
// case; `edited` lists the derived fields the person has edited.

import { hrefFor } from './routes.js';
import { sameSite } from './site-path.js';

/**
 * A field: the input it fills, its accessible name, its control, and whether it is derived.
 * @typedef {{ name: string, input: string, label: string, control: string, derived?: 'always' | 'until-edited' }} FormField
 * A form's `then` is the contract of its second call, `holds` the view-model outputs its success
 * sets and holds while the form has unsaved changes.
 * @typedef {{ screen: string, contract: string, submitLabel: string, show: string, navigates: boolean, then: string | null, holds: string[], fields: FormField[] }} FormInfo
 */

/** @type {Record<string, FormInfo>} */
export const FORMS = {
@@TABLE@@
};

/**
 * A value as text: empty when absent.
 * @param {unknown} value
 * @returns {string}
 */
function text(value) {
  return value == null ? '' : String(value);
}

/**
 * True when a value is absent, an empty text or an empty list.
 * @param {unknown} value
 * @returns {boolean}
 */
function empty(value) {
  return value == null || value === '' || (Array.isArray(value) && value.length === 0);
}

@@NUMERIC@@
/**
 * A text as an address segment: Unicode NFKD, combining marks removed, lower case, every run of
 * characters other than a-z and 0-9 replaced by `-`, `-` trimmed at both ends, cut to 80
 * characters, a trailing `-` trimmed again.
 * @param {string} value
 * @returns {string}
 */
export function slug(value) {
  return value
    .normalize('NFKD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80)
    .replace(/-+$/, '');
}

@@CODE@@
/** @type {Record<string, any>} */
const CODE = {
@@CASES@@
};

/**
 * @param {string} form
 * @returns {any}
 */
function of(form) {
  const code = CODE[form];
  if (!code) throw new Error(`there is no form ${form}`);
  return code;
}

/**
 * The values of a form as it opens on a screen with this scope (`scope.view` its view model):
 * the values its fields take from the view model, else empty texts, unchecked boxes and the
 * first choice of a select or radio; and the derived fields derived.
 * @param {string} form
 * @param {any} scope
 * @returns {Record<string, any>}
 */
export function initialValues(form, scope) {
  return of(form).initial(scope);
}

/**
 * The values of a submission as the form holds them: texts (trimmed where the field says so)
 * and checkboxes.
 * @param {string} form
 * @param {Record<string, any>} raw
 * @returns {Record<string, any>}
 */
export function submitted(form, raw) {
  return of(form).submitted(raw);
}

/**
 * The choices of a select or radio field.
 * @param {string} form
 * @param {string} field
 * @param {any} view
 * @returns {{ value: any, label: string }[]}
 */
export function options(form, field, view) {
  const make = of(form).options[field];
  return make ? make(view) : [];
}

/**
 * A change to a field: the new values, with the derived fields derived again, and the derived
 * fields the person has now edited.
 * @param {string} form
 * @param {Record<string, any>} values
 * @param {string[]} edited
 * @param {string} name
 * @param {unknown} value
 * @param {any} [context] The screen's scope, which derivations may read.
 * @returns {{ values: Record<string, any>, edited: string[] }}
 */
export function input(form, values, edited, name, value, context = {}) {
  const field = FORMS[form]?.fields.find((f) => f.name === name);
  if (!field) return { values, edited };
  const now = field.derived === 'until-edited' && !edited.includes(name) ? [...edited, name] : edited;
  return { values: of(form).derive({ ...values, [name]: value }, now, context), edited: now };
}

/**
 * The client-side checks of a form: field -> the message of its first failing validation.
 * @param {string} form
 * @param {Record<string, any>} values
 * @returns {Record<string, string>}
 */
export function validate(form, values) {
  return of(form).validate(values);
}

/**
 * The inputs a submission sends: the fields and the arguments.
 * @param {string} form
 * @param {Record<string, any>} values
 * @param {any} scope
 * @returns {Record<string, any>}
 */
export function inputs(form, values, scope) {
  return of(form).inputs(values, scope);
}

/**
 * The second call of a form, made when the first succeeds: its contract and inputs, or null.
 * `scope.form` holds the submitted values and `scope.response` the first call's outputs.
 * @param {string} form
 * @param {any} scope
 * @returns {{ contract: string, inputs: Record<string, any> } | null}
 */
export function followUp(form, scope) {
  return of(form).then(scope);
}

/**
 * The outputs of a form's calls: the first's, with the second's where it has one.
 * @param {any} first
 * @param {any} second
 * @returns {any}
 */
export function bothResponses(first, second) {
  return { ...first, ...Object.fromEntries(Object.entries(second ?? {}).filter(([, v]) => v !== undefined)) };
}

/**
 * What an accepted submission does: the address to open (or null), the message to show (or
 * null) and the view-model outputs it sets (or null), which hold until the view model is read
 * again. `scope.form` holds the submitted values and `scope.response` the outputs.
 * @param {string} form
 * @param {any} scope
 * @returns {{ navigate: string | null, toast: string | null, view: Record<string, any> | null }}
 */
export function succeeded(form, scope) {
  return of(form).succeeded(scope);
}

/**
 * The view-model outputs a form holds while it has unsaved changes (those its success sets),
 * as this view model has them.
 * @param {string} form
 * @param {any} view
 * @returns {Record<string, any>}
 */
export function held(form, view) {
  return Object.fromEntries((FORMS[form]?.holds ?? []).map((name) => [name, view?.[name]]));
}
'''

ACTIONS = r'''// @ts-check
// The actions: buttons that call a contract, per row of a list or once, with a confirmation, a
// visibility decided by the policies on the contract, and what a success does.

import { hrefFor } from './routes.js';
import { sameSite } from './site-path.js';

/**
 * `screens` are the screens it is offered on: its own, and with `alsoOn` every other screen of
 * that authentication. `confirmAnnounce` is what is announced when a first press asks for the
 * second.
 * @typedef {{ screen: string, screens: string[], contract: string, forEach: string | null, form: string | null, confirm: boolean, confirmAnnounce: string | null, optimistic: boolean, result: { into: string, output: string } | null, show: string, navigates: boolean }} ActionInfo
 */

/** @type {Record<string, ActionInfo>} */
export const ACTIONS = {
@@TABLE@@
};

/**
 * A value as text: empty when absent.
 * @param {unknown} value
 * @returns {string}
 */
function text(value) {
  return value == null ? '' : String(value);
}

/**
 * True when the principal is of this kind and holds this role (either left out: any).
 * @param {any} principal
 * @param {string | null} kind
 * @param {string | null} role
 * @returns {boolean}
 */
function subject(principal, kind, role) {
  return principal != null && (kind === null || principal.kind === kind) && (role === null || (principal.roles ?? []).includes(role));
}

@@CODE@@
/** @type {Record<string, any>} */
const CODE = {
@@CASES@@
};

/**
 * @param {string} action
 * @returns {any}
 */
function of(action) {
  const code = CODE[action];
  if (!code) throw new Error(`there is no action ${action}`);
  return code;
}

/**
 * The actions offered on a screen, in declaration order.
 * @param {string} screen
 * @returns {string[]}
 */
export function actionsOn(screen) {
  return Object.keys(ACTIONS).filter((id) => ACTIONS[id].screens.includes(screen));
}

/**
 * The rows a per-row action is repeated for (none for another action).
 * @param {string} action
 * @param {any} view
 * @returns {any[]}
 */
export function rows(action, view) {
  return of(action).rows(view);
}

/**
 * The accessible name of an action's button, filled in with the row.
 * @param {string} action
 * @param {any} [item]
 * @returns {string}
 */
export function label(action, item) {
  return of(action).label(item);
}

/**
 * The confirmation an action asks for first, filled in with the row, or null.
 * @param {string} action
 * @param {any} [item]
 * @returns {string | null}
 */
export function confirmText(action, item) {
  return of(action).confirmText(item);
}

/**
 * The inputs of the call an action makes.
 * @param {string} action
 * @param {any} scope
 * @returns {Record<string, any>}
 */
export function args(action, scope) {
  return of(action).args(scope);
}

/**
 * Whether the policies on the action's contract may permit the principal: a matching deny
 * refuses, else a matching allow permits, else the contract's policyDefault (permit when it
 * states none). A condition that reads the record counts as matching.
 * @param {string} action
 * @param {any} scope
 * @param {Record<string, any>} inputs
 * @returns {boolean}
 */
export function visible(action, scope, inputs) {
  return of(action).visible(scope, inputs);
}

/**
 * What a success does: the address to open (or null), the message to show (or null) and the
 * view-model outputs it sets until the view model is read again (or null).
 * @param {string} action
 * @param {any} scope
 * @returns {{ navigate: string | null, toast: string | null, view: Record<string, any> | null }}
 */
export function succeeded(action, scope) {
  return of(action).succeeded(scope);
}

/**
 * The screen-local values after a success: the output an action keeps placed in its value.
 * @param {string} action
 * @param {Record<string, any>} local
 * @param {any} outputs
 * @returns {Record<string, any>}
 */
export function placeResult(action, local, outputs) {
  return of(action).placeResult(local, outputs);
}
'''

LIVE = r'''// @ts-check
// The live bindings: which events refresh which screen's view model, and when.

/**
 * @typedef {{ id: string, screen: string, event: string, refresh: string }} Binding
 */

/** @type {Binding[]} */
export const BINDINGS = [
@@ARG1@@
];

/**
 * Whether an occurrence of `event` with this payload refreshes the view model of `screen`.
 * `refresh` of the binding says what to refresh (`whole`, or a path into the view model).
 * @param {string} screen
 * @param {string} event
 * @param {any} @@P@@
 * @param {any} @@V@@
 * @returns {boolean}
 */
export function refreshes(screen, event, @@P@@, @@V@@) {
  switch (screen) {
@@BODY@@
    default:
      return false;
  }
}
'''


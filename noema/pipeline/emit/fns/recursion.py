"""Port of specc's `function/recursion.rs`: structural recursion (Exegra WG-4957,
`selfRecursion` in `src/core/function.js`): whether every call a typed function makes of itself
passes, at one parameter position shared by all of them, a strict sub-value of that parameter,
whose type is a union."""

from . import syntax as S
from .typing_ import unshared

SUB_VALUE_OPS = ("values", "get", "find", "filter", "take", "sortBy")


# Origin: (i, strict) or None

def _get(env, name):
    for n, o in reversed(env):
        if n == name:
            return o
    return None


def _bind(env, name, o):
    return env + [(name, o)]


def _strict(o):
    return None if o is None else (o[0], True)


def _origin(e, env):
    k = e.kind
    if k == "Ref":
        path = e.a[0]
        o = _get(env, path[0])
        if o is None:
            return None
        return _strict(o) if len(path) > 1 else o
    if k == "Field":
        return _strict(_origin(e.a[0], env))
    if k == "Op" and e.a[0].name in SUB_VALUE_OPS:
        op = e.a[0]
        if op.binder is not None:
            src = op.binder[1]
        elif op.args:
            src = op.args[0]
        else:
            return None
        return _strict(_origin(src, env))
    return None


class _Walk:
    def __init__(self, me):
        self.me = me
        self.found = []

    def walk(self, e, env):
        k = e.kind
        if k == "Let":
            name, value, body = e.a
            self.walk(value, env)
            o = _origin(value, env)
            self.walk(body, _bind(env, name, o))
        elif k == "Match":
            scrutinee, arms = e.a
            self.walk(scrutinee, env)
            o = _origin(scrutinee, env)
            st = scrutinee.get_ty()
            u = unshared(st)
            if o is None:
                sub = None
            elif u.k == "Union":
                sub = _strict(o)
            elif u.k in ("Option", "Result"):
                sub = o
            else:
                sub = None
            for arm in arms:
                env2 = list(env)
                pat = arm.pat
                if not pat.wild:
                    if pat.bind is not None and pat.bind != "_":
                        env2 = _bind(env2, pat.bind, sub)
                    for _, b in (pat.fields or []):
                        if b != "_":
                            env2 = _bind(env2, b, sub)
                self.walk(arm.body, env2)
        elif k == "Op" and e.a[0].binder is not None:
            op = e.a[0]
            name, src = op.binder
            self.walk(src, env)
            o = _origin(src, env)
            inner = _bind(env, name, _strict(o))
            if op.acc is not None:
                acc, init = op.acc
                self.walk(init, env)
                inner = _bind(inner, acc, None)
            for a in op.args:
                self.walk(a, inner)
        elif k == "Call":
            f, args = e.a
            for a in args:
                self.walk(a, env)
            if f != self.me:
                return
            ok = [j for j, a in enumerate(args)
                  if (lambda o: o is not None and o[0] == j and o[1])(_origin(a, env))]
            self.found.append(ok)
        else:
            S.each_child(e, lambda c: self.walk(c, env))


def self_recursion(sig, lets, body):
    """None when the calls of itself are structural (or there are none), else why not."""
    w = _Walk(sig.id)
    env = [(name, (i, False)) for i, (name, _) in enumerate(sig.params)]
    for name, e in lets:
        w.walk(e, env)
        o = _origin(e, env)
        env = _bind(env, name, o)
    w.walk(body, env)
    if not w.found:
        return None
    unions = [i for i, (_, t) in enumerate(sig.params) if unshared(t).k == "Union"]
    shared = any(all(i in ok for ok in w.found) for i in unions)
    if shared:
        return None
    if not unions:
        return "no parameter is a union, so no call can be on a strict sub-value of one"
    names = [sig.params[i][0] for i in unions]
    return ("no union parameter (%s) is given a strict sub-value of itself in every self-call: a "
            "field of a variant matched from it, or an item of a list in such a field" % ", ".join(names))

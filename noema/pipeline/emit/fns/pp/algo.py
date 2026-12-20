"""Port of prettyplease 0.2.37's `algorithm.rs` (an Oppen/Wadler pretty printer: the
`rustc_ast_pretty` one) and `convenience.rs`: the layout engine `emit::rust_file` runs before rustfmt.
"""

MARGIN = 89
INDENT = 4
MIN_SPACE = 60
SIZE_INFINITY = 0xFFFF

CONSISTENT, INCONSISTENT = True, False

STRING, BREAK, BEGIN, END = 0, 1, 2, 3


class Brk:
    __slots__ = ("offset", "blank_space", "pre_break", "post_break", "no_break", "if_nonempty", "never_break")

    def __init__(self, offset=0, blank_space=0, pre_break=None, post_break="", no_break=None,
                 if_nonempty=False, never_break=False):
        self.offset = offset
        self.blank_space = blank_space
        self.pre_break = pre_break
        self.post_break = post_break
        self.no_break = no_break
        self.if_nonempty = if_nonempty
        self.never_break = never_break


class Printer:
    def __init__(self):
        self.out = []
        self.space_ = MARGIN
        self.buf = []          # entries [kind, payload, size]
        self.base = 0          # absolute index of buf[0]
        self.left_total = 0
        self.right_total = 0
        self.scan_stack = []   # absolute indexes; used as a deque (front pops are rare)
        self.print_stack = []  # (fits: bool, breaks) or (False, breaks, indent)
        self.indent = 0
        self.pending_indentation = 0

    # ---- ring buffer ------------------------------------------------------------------------
    def _push(self, kind, payload, size):
        self.buf.append([kind, payload, size])
        return self.base + len(self.buf) - 1

    def _entry(self, index):
        return self.buf[index - self.base]

    def _pop_first(self):
        e = self.buf.pop(0)
        self.base += 1
        return e

    def _clear(self):
        self.buf = []
        self.base = 0

    # ---- scanning ----------------------------------------------------------------------------
    def eof(self):
        if self.scan_stack:
            self.check_stack(0)
            self.advance_left()
        return "".join(self.out)

    def scan_begin(self, offset, breaks):
        if not self.scan_stack:
            self.left_total = 1
            self.right_total = 1
            self._clear()
        right = self._push(BEGIN, (offset, breaks), -self.right_total)
        self.scan_stack.append(right)

    def scan_end(self):
        if not self.scan_stack:
            self.print_end()
            return
        if self.buf:
            last = self.buf[-1]
            if last[0] == BREAK:
                bt = last[1]
                if len(self.buf) >= 2 and self.buf[-2][0] == BEGIN:
                    self.buf.pop()
                    self.buf.pop()
                    self.scan_stack.pop()
                    self.scan_stack.pop()
                    self.right_total -= bt.blank_space
                    return
                if bt.if_nonempty:
                    self.buf.pop()
                    self.scan_stack.pop()
                    self.right_total -= bt.blank_space
        right = self._push(END, None, -1)
        self.scan_stack.append(right)

    def scan_break(self, token):
        if not self.scan_stack:
            self.left_total = 1
            self.right_total = 1
            self._clear()
        else:
            self.check_stack(0)
        right = self._push(BREAK, token, -self.right_total)
        self.scan_stack.append(right)
        self.right_total += token.blank_space

    def scan_string(self, s):
        if not self.scan_stack:
            self.print_string(s)
        else:
            n = len(s)
            self._push(STRING, s, n)
            self.right_total += n
            self.check_stream()

    def offset(self, off):
        last = self.buf[-1]
        if last[0] == BREAK:
            last[1].offset += off
        elif last[0] == BEGIN:
            pass
        else:
            raise AssertionError("offset after a string or end")

    def end_with_max_width(self, mx):
        depth = 1
        for index in reversed(self.scan_stack):
            entry = self._entry(index)
            if entry[0] == BEGIN:
                depth -= 1
                if depth == 0:
                    if entry[2] < 0:
                        actual = entry[2] + self.right_total
                        if actual > mx:
                            self._push(STRING, "", SIZE_INFINITY)
                            self.right_total += SIZE_INFINITY
                    break
            elif entry[0] == END:
                depth += 1
        self.scan_end()

    def ends_with(self, ch):
        for e in reversed(self.buf):
            if e[0] == STRING:
                return e[1].endswith(ch)
        out = self.out
        for s in reversed(out):
            if s:
                return s.endswith(ch)
        return False

    def check_stream(self):
        while self.right_total - self.left_total > self.space_:
            if self.scan_stack and self.scan_stack[0] == self.base:
                self.scan_stack.pop(0)
                self.buf[0][2] = SIZE_INFINITY
            self.advance_left()
            if not self.buf:
                break

    def advance_left(self):
        while self.buf and self.buf[0][2] >= 0:
            kind, payload, size = self._pop_first()
            if kind == STRING:
                self.left_total += size
                self.print_string(payload)
            elif kind == BREAK:
                self.left_total += payload.blank_space
                self.print_break(payload, size)
            elif kind == BEGIN:
                self.print_begin(payload, size)
            else:
                self.print_end()
            if not self.buf:
                break

    def check_stack(self, depth):
        while self.scan_stack:
            index = self.scan_stack[-1]
            entry = self._entry(index)
            kind = entry[0]
            if kind == BEGIN:
                if depth == 0:
                    break
                self.scan_stack.pop()
                entry[2] += self.right_total
                depth -= 1
            elif kind == END:
                self.scan_stack.pop()
                entry[2] = 1
                depth += 1
            else:
                self.scan_stack.pop()
                entry[2] += self.right_total
                if depth == 0:
                    break

    # ---- printing ----------------------------------------------------------------------------
    def print_begin(self, token, size):
        offset, breaks = token
        if size > self.space_:
            self.print_stack.append((False, breaks, self.indent))
            self.indent = self.indent + offset
        else:
            self.print_stack.append((True, breaks, 0))

    def print_end(self):
        fits, breaks, indent = self.print_stack.pop()
        if not fits:
            self.indent = indent

    def print_break(self, token, size):
        if token.never_break:
            fits = True
        elif not self.print_stack:
            fits = size <= self.space_  # OUTER: Broken, Inconsistent
        else:
            f, breaks, _ = self.print_stack[-1]
            if f:
                fits = True
            elif breaks == CONSISTENT:
                fits = False
            else:
                fits = size <= self.space_
        if fits:
            self.pending_indentation += token.blank_space
            self.space_ -= token.blank_space
            if token.no_break is not None:
                self.out.append(token.no_break)
                self.space_ -= len(token.no_break.encode("utf-8"))
        else:
            if token.pre_break is not None:
                self.print_indent()
                self.out.append(token.pre_break)
            self.out.append("\n")
            indent = self.indent + token.offset
            self.pending_indentation = indent
            self.space_ = max(MARGIN - indent, MIN_SPACE)
            if token.post_break:
                self.print_indent()
                self.out.append(token.post_break)
                self.space_ -= len(token.post_break)

    def print_string(self, s):
        self.print_indent()
        self.out.append(s)
        self.space_ -= len(s.encode("utf-8")) if not s.isascii() else len(s)

    def print_indent(self):
        if self.pending_indentation:
            self.out.append(" " * self.pending_indentation)
            self.pending_indentation = 0

    # ---- convenience.rs ----------------------------------------------------------------------
    def ibox(self, indent):
        self.scan_begin(indent, INCONSISTENT)

    def cbox(self, indent):
        self.scan_begin(indent, CONSISTENT)

    def end(self):
        self.scan_end()

    def word(self, s):
        self.scan_string(s)

    def spaces(self, n):
        self.scan_break(Brk(blank_space=n))

    def zerobreak(self):
        self.spaces(0)

    def space(self):
        self.spaces(1)

    def nbsp(self):
        self.word(" ")

    def hardbreak(self):
        self.spaces(SIZE_INFINITY)

    def space_if_nonempty(self):
        self.scan_break(Brk(blank_space=1, if_nonempty=True))

    def hardbreak_if_nonempty(self):
        self.scan_break(Brk(blank_space=SIZE_INFINITY, if_nonempty=True))

    def trailing_comma(self, is_last):
        if is_last:
            self.scan_break(Brk(pre_break=","))
        else:
            self.word(",")
            self.space()

    def trailing_comma_or_space(self, is_last):
        if is_last:
            self.scan_break(Brk(blank_space=1, pre_break=","))
        else:
            self.word(",")
            self.space()

    def neverbreak(self):
        self.scan_break(Brk(never_break=True))

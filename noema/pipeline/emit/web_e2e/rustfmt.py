"""rustfmt for the emitted Rust of the web_e2e/satellite areas.

specc formats every Rust file it writes with `rustfmt --edition 2021`
from PATH (crates/spec-compiler/src/emit.rs `rustfmt`) and refuses to
write unformatted code; the emitters here do the same: a missing or
failing rustfmt is a refusal, never an unformatted file.
"""
import shutil
import subprocess


class RustfmtRefusal(Exception):
    pass


def rustfmt(text):
    fmt = shutil.which("rustfmt")
    if not fmt:
        raise RustfmtRefusal("rustfmt is not on PATH; the generated Rust is written only formatted")
    done = subprocess.run([fmt, "--edition", "2021", "--emit", "stdout"],
                          input=text.encode("utf-8"), capture_output=True, timeout=300)
    if done.returncode != 0:
        raise RustfmtRefusal("rustfmt refused the emitted Rust: " + done.stderr.decode("utf-8", "replace").strip())
    return done.stdout.decode("utf-8")

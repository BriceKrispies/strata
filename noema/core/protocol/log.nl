module strata.protocol.log.

type $Level :: Debug() | Info() | Warn() | Error().
derive $Level :: [eq].
note $Level :: doc("rust crates/protocol/src/log.rs:84 log::Level").
type $Logger :: Logger(service: str).
note $Logger :: doc("rust crates/protocol/src/log.rs:110 log::Logger -- A logger bound to one service name.").

def $Level.name :: arrow(adt(strata.protocol.log.Level, []), [], str).
$Level.name(Debug()) := hole(str, "crates/protocol/src/log.rs:94 Debug").
$Level.name(Info()) := hole(str, "crates/protocol/src/log.rs:95 Info").
$Level.name(Warn()) := hole(str, "crates/protocol/src/log.rs:96 Warn").
$Level.name(Error()) := hole(str, "crates/protocol/src/log.rs:97 Error").
note $Level.name :: doc("rust crates/protocol/src/log.rs:92-99 log::Level::name").

def $Logger.error :: arrow(adt(strata.protocol.log.Logger, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Json, []), [], unit)))).
$Logger.error(Self, Event, Correlation, Fields) := hole(unit, "crates/protocol/src/log.rs:139").
note $Logger.error :: doc("rust crates/protocol/src/log.rs:139-141 log::Logger::error").

def $Logger.info :: arrow(adt(strata.protocol.log.Logger, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Json, []), [], unit)))).
$Logger.info(Self, Event, Correlation, Fields) := hole(unit, "crates/protocol/src/log.rs:131").
note $Logger.info :: doc("rust crates/protocol/src/log.rs:131-133 log::Logger::info").

def $Logger.log :: arrow(adt(strata.protocol.log.Logger, []), [], arrow(adt(strata.protocol.log.Level, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Json, []), [], unit))))).
$Logger.log(Self, Level, Event, Correlation, Fields) := hole(unit, "crates/protocol/src/log.rs:116").
note $Logger.log :: doc("rust crates/protocol/src/log.rs:116-129 log::Logger::log -- Write one line. `fields` must be a JSON object; its members are merged into the line.").

def $Logger.warn :: arrow(adt(strata.protocol.log.Logger, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Json, []), [], unit)))).
$Logger.warn(Self, Event, Correlation, Fields) := hole(unit, "crates/protocol/src/log.rs:135").
note $Logger.warn :: doc("rust crates/protocol/src/log.rs:135-137 log::Logger::warn").

def $emit_line :: arrow(str, [], unit).
$emit_line(Line) := hole(unit, "crates/protocol/src/log.rs:37").
note $emit_line :: doc("rust crates/protocol/src/log.rs:37-46 log::emit_line -- Write one finished log line (no trailing newline in `line`). Every structured log in Strata goes through here, the runtime's telemetry included. The sink is chosen per process: - a service binary that called [`use_stdout`] writes directly to standard output, ignoring errors, exactly as the services always have; - otherwise the line goes through `print!`, so a test binary captures it the way libtest captures any printed output (shown only when the test fails), and - `STRATA_TEST_LOG` set in the environment writes directly to standard output past that capture, so a developer can read a test's logs. It is read once per process.").

def $now_ms :: arrow(unit, [], i64).
$now_ms(Unit) := hole(i64, "crates/protocol/src/log.rs:102").
note $now_ms :: doc("rust crates/protocol/src/log.rs:102-106 log::now_ms").

def $use_stdout :: arrow(unit, [], unit).
$use_stdout(Unit) := hole(unit, "crates/protocol/src/log.rs:23").
note $use_stdout :: doc("rust crates/protocol/src/log.rs:23-25 log::use_stdout -- Switch this process's log lines to direct writes on standard output, for a service binary. Call it first thing in `main`. Writes ignore errors, so a closed standard output drops lines rather than panicking. Without this call, lines go through `print!`, which libtest captures inside a test binary; a test binary that needs its logs sets `STRATA_TEST_LOG`.").


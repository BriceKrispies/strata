module strata.substrate.markdown.

type $Inline :: Text(text: str) | Em(children: array(adt(strata.substrate.markdown.Inline, []))) | Strong(children: array(adt(strata.substrate.markdown.Inline, []))) | Code(text: str) | Link(href: str, children: array(adt(strata.substrate.markdown.Inline, []))).
derive $Inline :: [eq].
note $Inline :: doc("rust crates/substrate/src/markdown.rs:32 markdown::Inline").
type $Block :: Heading(level: u8, inlines: array(adt(strata.substrate.markdown.Inline, []))) | Paragraph(inlines: array(adt(strata.substrate.markdown.Inline, []))) | Quote(blocks: array(adt(strata.substrate.markdown.Block, []))) | List(ordered: bool, items: array(array(adt(strata.substrate.markdown.Inline, [])))) | Code(lang: str, text: str) | Figure(src: str, alt: str, caption: str) | Rule().
derive $Block :: [eq].
note $Block :: doc("rust crates/substrate/src/markdown.rs:42 markdown::Block").

def $MAX_INLINE_DEPTH :: arrow(unit, [], int).
$MAX_INLINE_DEPTH(Unit) := lit(int(8)).
note $MAX_INLINE_DEPTH :: doc("rust crates/substrate/src/markdown.rs:16-16 markdown::MAX_INLINE_DEPTH [rules: const-as-unit-arrow, usize-as-int] -- The most inline elements inside inline elements (a link or emphasis in a link, and so on). Markup nested deeper is kept as text.").

def $MAX_QUOTE_DEPTH :: arrow(unit, [], int).
$MAX_QUOTE_DEPTH(Unit) := lit(int(8)).
note $MAX_QUOTE_DEPTH :: doc("rust crates/substrate/src/markdown.rs:13-13 markdown::MAX_QUOTE_DEPTH [rules: const-as-unit-arrow, usize-as-int] -- The most quotes inside quotes. A deeper `>` run is kept as text of a paragraph.").

def $MAX_SOURCE_BYTES :: arrow(unit, [], int).
$MAX_SOURCE_BYTES(Unit) := lit(int(200000)).
note $MAX_SOURCE_BYTES :: doc("rust crates/substrate/src/markdown.rs:11-11 markdown::MAX_SOURCE_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The most bytes of one Markdown source that are read; the rest is dropped.").

def $bounded :: arrow(str, [], str).
$bounded(Source) := hole(str, "crates/substrate/src/markdown.rs:19").
note $bounded :: doc("rust crates/substrate/src/markdown.rs:19-28 markdown::bounded [rules: loop-as-recursion] [loops: L24 while carries end: ?; exits condition] -- The source cut to [`MAX_SOURCE_BYTES`], at a character boundary.").

def $bullet_item :: arrow(str, [], option(str)).
$bullet_item(Line) := hole(option(str), "crates/substrate/src/markdown.rs:220").
note $bullet_item :: doc("rust crates/substrate/src/markdown.rs:220-222 markdown::bullet_item").

def $figure :: arrow(str, [], option(adt(strata.substrate.markdown.Block, []))).
$figure(Line) := hole(option(adt(strata.substrate.markdown.Block, [])), "crates/substrate/src/markdown.rs:225").
note $figure :: doc("rust crates/substrate/src/markdown.rs:225-243 markdown::figure -- `![alt](/media/file \"caption\")` alone on a line.").

def $find_close :: arrow(array(char), [], arrow(int, [], arrow(array(char), [], option(int)))).
$find_close(Chars, From, Delimiter) := hole(option(int), "crates/substrate/src/markdown.rs:87").
note $find_close :: doc("rust crates/substrate/src/markdown.rs:87-100 markdown::find_close [rules: loop-as-recursion, usize-as-int] [loops: L89 while carries i: int; exits condition, continue, return] -- Find the closing delimiter, skipping escaped characters.").

def $inline_words :: arrow(array(adt(strata.substrate.markdown.Inline, [])), [], int).
$inline_words(Inlines) := hole(int, "crates/substrate/src/markdown.rs:382").
note $inline_words :: doc("rust crates/substrate/src/markdown.rs:382-392 markdown::inline_words [rules: usize-as-int]").

def $inlines :: arrow(array(char), [], arrow(int, [], array(adt(strata.substrate.markdown.Inline, [])))).
$inlines(Chars, Depth) := hole(array(adt(strata.substrate.markdown.Inline, [])), "crates/substrate/src/markdown.rs:108").
note $inlines :: doc("rust crates/substrate/src/markdown.rs:108-210 markdown::inlines [rules: loop-as-recursion, usize-as-int] [loops: L123 while carries text: str, i: ?, out: array(adt(strata.substrate.markdown.Inline, [])), no_more_links: bool; exits condition]").

def $ordered_item :: arrow(str, [], option(str)).
$ordered_item(Line) := hole(option(str), "crates/substrate/src/markdown.rs:212").
note $ordered_item :: doc("rust crates/substrate/src/markdown.rs:212-218 markdown::ordered_item").

def $parse :: arrow(str, [], array(adt(strata.substrate.markdown.Block, []))).
$parse(Source) := hole(array(adt(strata.substrate.markdown.Block, [])), "crates/substrate/src/markdown.rs:252").
note $parse :: doc("rust crates/substrate/src/markdown.rs:252-254 markdown::parse -- Parse constrained Markdown into blocks. At most [`MAX_SOURCE_BYTES`] of the source are read, quotes nest at most [`MAX_QUOTE_DEPTH`] deep and inline markup at most [`MAX_INLINE_DEPTH`], so no source can exhaust the stack or take more than linear time per level. Implements: H-009").

def $parse_at :: arrow(str, [], arrow(int, [], array(adt(strata.substrate.markdown.Block, [])))).
$parse_at(Source, QuoteDepth) := hole(array(adt(strata.substrate.markdown.Block, [])), "crates/substrate/src/markdown.rs:256").
note $parse_at :: doc("rust crates/substrate/src/markdown.rs:256-373 markdown::parse_at [rules: loop-as-recursion, usize-as-int] [loops: L261 while carries i: ?, blocks: array(adt(strata.substrate.markdown.Block, [])); exits condition | L269 while (nested 1) carries text: ?, i: ?; exits condition | L298 while (nested 1) carries inner: ?, i: ?; exits condition | L319 while (nested 1) carries items: array(str), i: ?; exits condition, break | L349 while (nested 1) carries text: str, i: ?; exits condition, break]").

def $parse_inlines :: arrow(str, [], array(adt(strata.substrate.markdown.Inline, []))).
$parse_inlines(Source) := hole(array(adt(strata.substrate.markdown.Inline, [])), "crates/substrate/src/markdown.rs:103").
note $parse_inlines :: doc("rust crates/substrate/src/markdown.rs:103-106 markdown::parse_inlines -- Parse inline markup: `code`, `**strong**`, `*em*`, `_em_`, `[text](href)` and `\\` escapes.").

def $push_text :: arrow(array(adt(strata.substrate.markdown.Inline, [])), [], arrow(str, [], tuple(array(adt(strata.substrate.markdown.Inline, [])), str))).
$push_text(Out, Text) := hole(tuple(array(adt(strata.substrate.markdown.Inline, [])), str), "crates/substrate/src/markdown.rs:78").
note $push_text :: doc("rust crates/substrate/src/markdown.rs:78-84 markdown::push_text [rules: mut-threading]").

def $safe_href :: arrow(str, [], bool).
$safe_href(Href) := hole(bool, "crates/substrate/src/markdown.rs:69").
note $safe_href :: doc("rust crates/substrate/src/markdown.rs:69-76 markdown::safe_href").

def $word_count :: arrow(array(adt(strata.substrate.markdown.Block, [])), [], int).
$word_count(Blocks) := hole(int, "crates/substrate/src/markdown.rs:395").
note $word_count :: doc("rust crates/substrate/src/markdown.rs:395-406 markdown::word_count [rules: usize-as-int] -- The number of words a reader has to get through.").

def $words :: arrow(str, [], int).
$words(Text) := hole(int, "crates/substrate/src/markdown.rs:376").
note $words :: doc("rust crates/substrate/src/markdown.rs:376-380 markdown::words [rules: usize-as-int] -- Whitespace-separated runs that contain a letter or digit; stray punctuation is not a word.").


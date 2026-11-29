# 0732: Python's lexer of strata into the Bitlex compiler

Status: built; the hand-written strata removed (the user, 2026-11-28: "make a list of all the changes in items 93 to 128, then make EACH AND
EVERY ONE happen in the compiler. NEVER EDIT GENERATED CODE EVER AGAIN"). Follows 0698 (items 93 to 128) and
0715 (the passes from the middle).

## Intro

0698's items 93 to 128 built Python's lexer of strata by hand, in `rerail-python-lean`'s `strata` (`strata.rs`,
`strata/middle.rs`, `strata/starts.rs`: 5868 lines without their tests). That was item 93's spike, a reference to
compare with the lean lexer. From item 95 on it was grown and tuned by hand instead of the changes being made
where Python's lexer comes from: the Bitlex compiler (`rerail_bitlex::bitlex_lex_rust`), which writes
`rerail-python-aot`'s `tier1.rs` from `python.bitlex`.

The compiler's passes from the middle are 0715's: a chunk's summary runs its lanes one after another
(`lanes_from`, `chunk_ends`), pass 3 is a look-back (`entries_waits`), pass 2 lexes each chunk from its entry
(`lex_chunked`). None of the strata design is in the generator: no stratum made by masks for a whole block, no
superposed pass 1, no machine composed by Kogge–Stone, no depth by prefix sums, no walk by masks.

## The decision

Every change of items 93 to 128 is made in the compiler, so that the tier 1 it writes for `python.bitlex` has it.
The hand-written strata stay only as the reference the generated code is compared with, for its records and for
its code's shape and size, until the generated tier 1 has each item; then they are removed. No generated file is
edited by hand: each change is in the generator, and the file is written again from it (`RERAIL_BLESS=1`).

## The list

Each item's changes, and where the compiler builds them (the numbers are the "Built" sections below).

| Item | The change | In the compiler |
|---|---|---|
| 93 | The lexer as strata made by bit operations, the regions' openers and terminators included; a nested f-string refused; the bracket depth's bound (31) a refusal | Built: the strata (Built 1–11); a nested f-string's interpolation and past `MAX` frames are variant A's, refused as the loop refuses (16) |
| 94 | The bracket depth clamped at 0, one bit (`depth0`) a byte; `\N{…}` in an f-string refused; a string's prefix read at its quote; the walk reads a run of tokens from one mask of starts; the line end's look taken once | Built: the counts clamped at 0 (4); `\N{…}` refused by the grammar's errors (10); a string's prefix by masks (8); a run's tokens from one mask of starts (8, 15) |
| 95 | The depth as a prefix sum in SIMD registers with a prefix minimum for the clamp; escaped braces by the odd-run trick (`lbu`); a string's prefix by masks (`leading_zeros` below the quote); region variant A (an outer block loop, each opener the lowest live bit, its closer one mask search) and variant B (triples and one-line strings by bit-sliced three-state machines composed by Kogge–Stone, comments by an addition carry chain, the prefix XOR shortcut where no quote of one kind lies in the other's strings, each layer's guess checked by masks, A where B's check fails); the walk reads a string to stratum 2's closer (`send`) | Built: variant A (3), variant B with its checks and A where they fail (5), B through the interpolations (16); the depth a count whose runs compose (4, 11) |
| 96 | A run's tokens from its start bits one by one (`starts &= starts - 1`); a name's keyword by a perfect hash of its first 8 bytes; stratum 1's classes by simdjson's nibble tables, a union of classes one bit test | Built: a run's tokens bit by bit (8); a keyword by `word_at`'s hash of its first 8 bytes (9); stratum 1 by nibble tables (1) |
| 97 | From the middle: stratum 2 is variant B's, its carries a few bits; what crosses a chunk's start (`Entry`: stratum 1's three escape bits, B's carries and the depth, the walk's state); each stratum run over a range of blocks from its carries | Built: B (5); each stratum from its carries over a range of blocks (6, 11) |
| 98 | Stratum 1's carries read from the bytes below a block (`s1_at`); B's carries as 144 lanes; the depth a clamped counter whose runs compose (`Depth::then`); a chunk's summary each lane's exit and depth run | Built: `s1_at`, B's carries as lanes, the counts' runs composed (6, 11) |
| 99 | The walk from the middle: its place in a chunk; its summary a lane for each of `open` and `header`'s 3 states, the indents a symbolic stack (`Sym`: the levels opened, a filter `t`, the reads of the entry's top); two summaries composed; each chunk's exit checked against the next chunk's entry | Built: each chunk on its own by passes; the records' writer's runs composed (`WalkRun`, `Walk::then`) and checked (18); the indents a stack by chunks, each chunk's run the least column it closes the entry's levels to and the levels it opens (`LevelRun`, `level_then`), into tier 1's records (20) |
| 100 | Pass 1 superposed for strata 2 and 3: a block's map over the 144 lanes made layer by layer (the triples' machine once and run from its 3 states, the strings' for each of the triples' 12, the comments' for each of the strings' 36); B's checks as masks, a failed lane `WRONG`; the depth's run by masks (`Depth::of_masks`); the prefixes' refusal one addition a lane (`pfx`, made in stratum 1); the block loop the only loop, the lanes unrolled, a zero block below the text's start, the maps composed by gathers (`then_block`) | Built: pass 1 superposed, the shared layers once a block (13) |
| 101 | Stratum 1 tests nothing per block (each class a compare in every block); the last block not copied (one 64-byte load from the lesser of its start and the text's last 64 bytes, shifted); a text under 64 bytes padded, chosen once a call; carries kept by a select, blocks written by one `extend`; pass 3's composition is `then_block`, the depth's application a select | Built: stratum 1 tests nothing per block, a block's classes written once in place from the padded source (1) |
| 102 | The walk's token starts in code by masks: operators' longest match from masks of the byte and the two after, the walk's choice by a three-state machine composed by Kogge–Stone; numbers as runs by carry additions (digits, underscores, fraction, exponent and sign, suffix, bases 16, 8, 2), made twice for a signed exponent; names the other word runs' starts; the walk's quirks (a number's rest in a word run); the rare cases waiting for the chunk before | Built: the token starts in code by masks (8), each mask made once a block (17) |
| 103 | The token starts in strings by masks: a string's start, its interior, its kinds from the prefix filled through it, its escapes (lengths as `escape_at`'s from masks), a format string's brace pairs by the odd-run trick, its text runs, its end; the carry from a block to the next; the rare cases | Built: the token starts in strings by masks (8) |
| 104 | The starts in interpolations by masks: each one's end by a prefix sum of the brackets, the format spec and the conversion; five rounds unrolled; the tokens inside by the code's starts (`starts_in`); the carry; the rare cases | Built: the starts in interpolations by masks (8); B reads the interpolations' code by its level (16) |
| 105 | The extras by masks: each comment's `#` (`cstart`); each backslash in code one extra unless the next line starts a string's prefix and quote; the rare cases | Built: the extras by masks (8, 9) |
| 106 | The walk's loop tops by masks (a run's end, a string's, a comment's at `cend`, a continuation's); a chunk's place its first top, or the chunk after's | Built: the tokens need no loop tops: each start a token whatever is before it (8) |
| 107 | The walk's summary by masks: a chunk's tokens and extras the popcounts of their starts in its range; its layout from its events (a top whose next byte past blanks ends a line): in brackets or not, the next line's width and its first comment's by popcounts, a quote next; each lane's levels, `t`, phantoms, reads, `open`, `header` in fixed arrays; the dedent check's last two records; the lanes not known | Built: the layout by masks, a carry bit a mask (12) |
| 108 | `lex_middle` takes the walk's pass 1 by masks; a chunk masks do not know waits for the one before | Built: a chunk whose map is wrong from its entry waits (11) |
| 109 | The walk's pass 1 one block function with no branch, every lane at once; the layout's events in steps of selections; the dedent check's kinds carried as codes; the text read by one load (a text under 64 bytes byte by byte, an instance each); the block below chosen by the loop over blocks; x86-64 at `x86-64-v3` | Built: the layout's words a block function every mask at once (12); x86-64 at `x86-64-v3` (`native/.cargo/config.toml`, every x86-64 build); every read of a stratum a load from its padded array, no bounds check and no test of the text's end (21). Measured (`scripts/dev/strata-code`: each function's instructions, conditional branches, selects, calls, frame and stack loads and stores; AArch64, the `profiling` build, as shipped: optimized, no debug assertions): the strata were 324260 instructions, 53197 conditional branches and 52383 stack loads and stores, and are 39470, 1086 and 4733; `carried` 61660, 9642 and 8085 to 5848, 15 and 359; `s5_into` 59026, 11509 and 13421 to 2252, 3 and 752. The branches left are the loops over blocks and the walks' (variant A's, the serial reading's). Reads clamped to the last block instead (`tmp/0732-109-clamped-reads.diff`) made the code larger (877843 instructions in the test build against 488892), so not taken |
| 110 | The walk's pass 3 in fixed-size lanes with no branch (`WLane`, `then_walk`); x86-64's cmov converter off for memory operands | Built: pass 3 by fixed-size maps and runs (`[u16; LANES]`, `Run`, `WalkRun`) composed by lookups (11, 13, 18); x86-64's cmov converter off for memory operands (`-x86-cmov-converter-force-mem-operand=false`, `native/.cargo/config.toml`) Measured on x86-64 (`scripts/dev/strata-code`): 101243 conditional branches with it, 101248 without; the code has almost no select of a memory operand for it to keep |
| 111 | Why a lane is not known as bits (`WHY_*`); the next line past the window read from the chunks after (`Far`, `far_block`), filled from the right; two fixes (the mask below an event's content, a comment from below the window) | Built: the causes (`WHY_*`, 14). The next line past a window: a comment's level is read from its own column against the levels open at it (`within`), the dedents tier 2 makes before it by `close_indented`'s order, so no line after is read (20) |
| 112 | Rare starts by cause; a run's name start known whatever is below the window; a string in an interpolation's code read by its quotes (`iq`, `idq`) | Built: a string in an interpolation's code read by B's layers (16); tested on its own (`b_reads_strings_in_an_interpolations_code`: the records the loop's at 1, 2 and 16 blocks a chunk). Decided by measure: a chunk entered in an interpolation's code with one of the code's strings open has no lane and waits (`WHY_LANE`: 14% of that test's chunks, 136 of the corpus's 230843 at 1 block). A lane for each such state (11 a kind and level, `tmp/0732-112-code-open-lanes.diff`) reads them all but is read at every chunk: measured again with the strata padded (21), the corpus's strata by chunks (`corpus_the_strata_by_chunks_are_the_loop`, one host, two runs each, CPU): 324 lanes and 136 waits 15.6 to 16.2 s; the lanes of levels 0 and 1 only (380, `tmp/0732-112-code-open-lanes-by-level.diff`, `CODE_LEVELS`) 25 waits, 22.1 to 22.2 s; of every level (632) none, 34.8 to 35.2 s. A lane in a code's string open is read through the whole chunk (its bytes hidden, it neither ends wrong nor meets another), so each costs every chunk's pass 1 more than a lane of the others, for at most 136 of 230843 chunks a wait (one chunk read serially): not taken. A track shared by the kinds and levels does not pay either: it splits at the string's closer, in most blocks |
| 113 | Measuring: `lex_middle_to` stopped after a pass (`Stage`), the counts of lanes, waits and chunks lexed again (`MiddleCounts`) | Built: `Counts`, `Stage`, `lex_chunked_to` (13) |
| 114 | The strata's pass 1 shares its lanes' depths: 72 codes, a few sets of brackets each block, chosen by selections (`Sets`, `REPS` = 6), a depth a set; more sets read by `block_map_each`, the loop over blocks' choice | Built: the lanes on tracks, a track for each distinct carries (13); the depth stratum 3's, shared by every lane (4) |
| 115 | The sets chosen by compares in vectors (nine `u64x8`); the strings' machine once for each of the triples' 3 states, composed from byte 2 on (`run_from_2`) | Built: the triples' machine run once a block from each state (13) |
| 116 | A chunk's later blocks read on tracks, one for each state its lanes are in (`TRACKS` = 3, `block_map_tracks`); more states read from every lane, chosen once a chunk | Built: tracks (13) |
| 117 | The layout's steps split: a few in the block function, the rest in `walk_more` where events are left (as item 127 has it now) | Built: the layout by masks has no events to split (12); `header` and `open` are a level's opening, read of the token before a line (`header`), and its closing, of the line's column (20) |
| 118 | The walk's pass 3 by look-back in waves of `IN_FLIGHT` (32), a chunk waiting where its entry is not known (`walk_after_by_sym`, else lexed again) | Built: look-back in waves of `IN_FLIGHT` for every stratum (13) |
| 119 | The interpolations' rounds only where a block may hold one (`interp_may`, an instance each); the byte classes once a block, the shifted ones from the block's and the next's masks (`Bytes::from`, `SBytes::from`) | Built: B's segments only where an interpolation is (16); the masks made once a block (17) |
| 120 | The byte classes carried from block to block (`ClsCarry`: the next block's classified alone); the layout's folds kept scalar (vector compares measured, no gain) | Built: the masks made once a block, their neighbours' read, not made again (17) |
| 121 | One read of the entry kept a layout step (`line` and `in_brackets` return theirs, `cond` once a step) | Built: the layout by masks reads each mask once a block (12) |
| 122 | The operators' machine scanned a block at a time from each of its 3 states (`ks3_64`), the window's scan from the block below's carried scan and a selection (`ops_window`, `Ops`) | Built: the operators' masks made once a block (17) |
| 123 | Two layout lanes stepped, the third made from the first (`Lanes`: `pending`, `more`) | Built: one carry a layout mask, no lanes to step (12); the levels a stack, each chunk's run one least column and its own levels (20) |
| 124 | The strata's masks made once for the text (`text_masks`: each chunk's blocks from its entries, stratum 2's prefix write into the block below held, each chunk's carries checked against the next's entries), read by every pass of the walk | Built: stratum 5's starts and stops (15) and every mask it reads (17) made once a block |
| 125 | The strata's pass 3 by look-back in waves of `IN_FLIGHT`, one composition a chunk in place (`apply_strata`) | Built: look-back in waves, one composition a chunk (13) |
| 126 | A token's 8 bytes by one load for its kind (`bytes8`); a block's reads by value (by reference measured slower) | Built: a token's kind from one byte (`FIRST_KIND`), its word from one load (`word_at`) (9); tested on its own (`every_tokens_kind_and_word`: names, keywords, every operator, numbers of every base, strings of every prefix, 11 kinds and 80 words, the loop's at once and by chunks) |
| 127 | The layout one event a step: a block's first in `walk_block`, each next a call of `walk_more` while events are left, to `EVENTS` | Built: the layout a block at a time by masks (12) |
| 128 | The strings' classes from stratum 1's masks (quotes, line ends, braces), a union of classes one mask | Built: the strings' classes in stratum 1 (1) |

## The order

The generator builds each stratum, then the passes over them, in the items' order of dependence: stratum 1's
classes (96, 101, 128), the regions (95, 97) and the depth (95, 98), then the walk's starts (102 to 106, 112, 119,
120, 122, 126), its layout (107, 109, 117, 121, 123, 127), and the passes (98 to 100, 108, 110, 111, 113 to 116, 118,
124, 125). Each is checked against the hand-written reference: the generated tier 1's records against the serial
lexer's on the test texts and the 1644-file corpus, and its code against the reference's, part by part.

## Built

The compiler writes the strata in `bitlex_lex_rust/strata.rs`, as `pub mod strata` at the end of tier 1 (`tier1.rs`'s
`strata`), for a lexer whose regions have a string reader with a `level` (0698's design of a template's code; Kotlin's
`nests`, 0621's, gets none). Its masks are the grammar's own: a stratum is written from the statements, never from
Python's names. `rerail-python-parser`'s `strata_tests` check each stratum against what it is made of, on the chunked
tests' cases and the corpus.

1. **Stratum 1** (items 96, 101, 128): `B`, a block's classes (each class a mask expression reads) and the bytes each
   `escaped(C)` of a class escapes; `S1`, the escapes' carry bits; `classes`, a text's blocks in one pass, a write a
   block; `classes_into`, a range of blocks from their carries. The classes by the generator's nibble tables
   (`class_code`), a union of classes one bit test (128); each mask in every block, no test of whether the block has
   one; each block loaded where it is, the source padded (`PADDING`), so no block is copied and no text needs a
   short path (101). Checked byte by byte against the classes' bytes and the runs before each escape
   (`classes_differ`): the cases and the corpus's 1644 files agree. Item 96's other two changes are the walk's (its
   starts one by one, a name's keyword by the perfect hash the generator writes, `WORDS`): with the walk, below.
   Stratum 1 holds every class a mask names (58); the passes' reads choose which are kept per block (item 124).
2. **The masks' compiler**: a mask expression's value at a block, each name a stratum's field or a function of the
   masks the grammar defines (`m_NAME`, written once as it is read): `prev` and `next` read the block beside, `~` is
   cut to the text, `escaped(C)` of a class is stratum 1's. The masks the syntax makes of a reader (`pw`, `p1`, `p2`,
   the flags' `F_q`, each quote's `Q3`, `Q_c`, `Q3_c`, `i_open`) are written so, from their statements.
3. **Stratum 2, variant A** (item 95): the regions walked left to right as the reference evaluator walks them
   (`bitlex::eval`'s `walk_regions`), over the masks a block at a time: each kind's openers, closers and second
   closers and the level's brackets made once a block (`Ends`), each region's opener the lowest bit past the last
   region of the kinds that may open there, its closer one search of its closers' mask; the template's level and
   nest kept as the evaluator keeps them. Out come a block's `o_K` and `f_K` of each kind, the hidden bytes, the
   level's deep bytes and the nest's depth bits (`R`). Checked against the evaluator's masks by name: the 1614 cases
   and the corpus's 1644 files agree.
4. **Stratum 3** (items 95, 98): each count (`scan C = count(U, D) max N`) a block at a time, a prefix sum over its 64
   lanes in four registers of 16 (each four shifted adds, the count carried in added first), clamped at 0 by a prefix
   minimum where the sum goes below it (one test skips it), past `N` a refusal; a block with neither `U` nor `D` one
   test. Out comes `C.eq(0)` (`C`'s `depth0`). Checked against the evaluator's count: the cases (with a text past the
   bound, closes with none open, a run of brackets) and the corpus agree.
5. **Stratum 2, variant B** (items 95, 97): a block's regions from a fixed sequence of bit operations in three layers,
   each a machine carried from block to block (`RB`): the triples (runs of exactly three of a quote no escape
   escapes, a machine of three states composed by Kogge–Stone), the one-line strings (each quote outside the triples
   swaps none and its string, by the prefix XOR where it holds, else the machine; a line end no escape escapes ends
   one), the comments (one addition's carries). Each region's kind, plain or of the interpolation's flag, a fill of
   its run from its opener, one carry bit a layer. Each layer's guess is checked by masks; where it fails, or a string
   of the flag holds an interpolation's opener, the regions are walked by variant A (`walk`) from the last byte B knew
   none open to the first byte past the block where none is again, and B goes on. Written from the reader's two
   quotes, its escape, the comment's kind and the flag; another grammar gets A alone. On the corpus, B reads 220601
   of its 230843 blocks; A and B both agree with the evaluator on every mask.
6. **Each stratum from its carries** (items 97, 98): stratum 1's carries read from the bytes below a block
   (`s1_at`); B over a range of blocks from its carries (`regions_b_in`); a count's run over a range (`Run`: after
   it `max(x, lo) + add`, its highest `max(x + p, q)`), one a block by the lanes' prefix sums (`count_run`), runs
   composed (`then`). `the_strata_run_from_their_carries` checks each against the serial strata: `s1_at` at every
   block, the runs composed at every block, B split at every block.
7. **Stratum 4, the carried masks** (items 102, 103): each `fill(s, e)` and each `escaped` of a mask the tokens read,
   one pass over the blocks a mask, a carry bit from block to block (`fill_step`: one addition; `escaped_step`), in the
   order the masks read them, an inner one's pass first. Each is written once, in one vector of the passes' words;
   the masks' functions read it (`M::fw`).
8. **Stratum 5, the tokens** (items 102–104): each token statement's start and end (`last`, `through`, a region's
   `open K` at the file's end) compiled from the grammar's masks over strata 1–4, and the walk the reference
   evaluator's `finish` is: each start a token of the last statement whose start holds it. The numbers' runs, the
   operators' pairs and threes, the strings' parts, the interpolations' and the comments' are the grammar's masks,
   not code of their own. `stratum_5_is_the_evaluators_tokens` compares every token's kind and bytes with
   `bitlex::eval`'s: 28657 tokens on the 1614 cases and 2093499 on the 1644 corpus files, none different.
9. **Stratum 5's records** (items 102, 126): each token's record as tier 1's token loop writes it, from the compiler's
   own tables (`Input`): its kind its row's (`row_kinds`), else its first byte's (`kinds`); its word by the loop's
   one load and hash (`word_at`), for a token that may be a word (not a region's, a string's piece, nor an extra);
   an extra's bits (`extra_bits`), the extras apart. `stratum_5_is_the_loops_records` compares each record's bytes,
   kind and word with `rerail_python_aot::lex`'s: on the 1472 cases and the 1642 corpus files the loop reads, none
   different. The marks are the layout's (stage 4).
10. **The records' marks and the refusal** (items 105, 106; the layout's bits of items 107, 117): each mark tier 1
    writes a bit of, from the grammar's `mark` statements: its mask's bits since the grammar token before (`newline`
    and `indent` at `lf & code & depth == 0`; the indent's column is tier 2's), its token tests (`real`), an extra's
    own gap's (`own`), less the marks the records leave to tier 2 (the compiler's `UNRECORDED`: `dedent` is its
    carrier's). The refusal is the reference evaluator's errors: each `error` and `escape` mask, a count past its
    bound, two starts at a byte, a token inside the one before, a byte in no token nor `skip`, a `check` its token
    fails (tier 1's `check_K`), a required keyword that is none. Tier 1's whole output (records, extras, refusal)
    is the token loop's on all 1614 cases and 1644 corpus files.
11. **The strata by chunks** (items 97, 98, 100, 108, 118, 124, 125; `lex_chunked`): each stratum's chunks from
    their entries, every stratum's masks made once for the text and read by the strata above. Stratum 1 from the
    carries read below each chunk (`s1_at`). Stratum 2's pass 1 a chunk's map over B's 288 lanes (the triples' and
    strings' machines' states, the comment's carry, the closer's taken bits, the two flags), each lane run in turn;
    each chunk's entry the lane the chunk before leaves in; a chunk whose map is wrong from its entry waits for the
    one before (item 108): read serially (`serial_to`, variant A where B's reading is wrong) to the first chunk after
    it entered with B's carries known. Stratum 3's entries by the chunks' composed runs (`run_in`, `counts_in`); stratum 4's by each
    carried mask's two lanes (carry 0, carry 1); stratum 5's tokens need no entry (each start is a token), its records
    the writer's few values the chunk before leaves (`Walk`). `the_strata_by_chunks_are_the_loop` compares the whole
    output with `rerail_python_aot::lex` at 1, 2, 16 and 256 blocks a chunk: none different on the 1614 cases and the
    1644 corpus files. On the corpus the maps read 215933 of its 230843 chunks of one block, 106257 of 115811 of two,
    11676 of 15160 of 16, 1168 of 2069 of 256.

12. **The layout by masks** (items 107, 109, 117, 121, 123, 127): the layout's marks a block at a time, one carry bit
    a mask, as stratum 4's: each distinct mask `A` of the marks the records hold a bit of (`newline` and `indent`
    share one), its bits at the grammar tokens' starts `G` where it holds since the grammar token before,
    `G & (A | prev(fill(A & !G, G)))` (`layout_word`); by chunks each chunk's carries out from either carry in, the
    carries into each by look-back, its words from them. The records read their token's bit (`records_in`): the
    writer carries no layout from a token to the next, only the byte past the tokens before and the token tests'
    bits. Tier 1's records hold only these bits: the indents' levels, the spike's stack (`Sym`), are tier 2's
    (`DERIVED`). Equal to the loop on the cases and the corpus, serially and by chunks.
13. **Pass 1 superposed, the waves, the measures** (items 100, 116, 118, 125, 113): B's block split in two, what it
    reads whatever its carries (`b_shared`: the quotes no escape escapes and their runs, the triples' machine, the
    line ends, the comments' openers, the escaped quotes, the flag, the interpolations' openers), made once a block
    for every lane, and its layers from the carries (`b_lane`). A chunk's map reads its lanes on tracks: every lane at
    its first block, then one track for each distinct carries its lanes are in, tracks that meet one (`summary`). On
    a text of 2512 blocks in chunks of 16, 54588 runs of a track, against 723456 of the lanes alone. Each stratum's
    look-back in waves of `IN_FLIGHT` (32) chunks: a wave's maps (or runs, or carries out) made, then its chunks
    read in order from their entries. `Counts` (the chunks, those the maps read, those that waited, the tracks'
    runs) and `lex_chunked_to`, stopped after a `Stage`.

    The triples' machine run once a block from each of its three states (item 115), a lane's triples then a lookup
    of its state; a block's next tracks found by the lane each one's carries are (item 114), not a search of them.
14. **The lanes B does not know, by cause** (item 111): a lane B reads wrongly in is `WRONG + WHY_*`, the cause its
    track stopped at (a run of four quotes or more, a layer's guess wrong, a string of the flag holding an
    interpolation's opener, a region open at the text's end), and `Counts::why` counts the waits by it. Over the
    corpus at 1 block a chunk, of 4840 waits: 4836 the flag, 2 quotes, 2 a guess; at 256 blocks, 877 the flag, 1
    quotes. So the waits left are the f-strings' interpolations, which B leaves to variant A.
15. **Stratum 5's masks made once** (item 124): each token statement's starts and stops (its `last`'s bits, or where
    its `through` run stops: none past it, or a start) are made once a block (`S5`, `s5_into`; by chunks, each
    chunk's once, as it needs no entry), and the tokens, their ends (`END_BY`, then a search of the stops) and the
    layout read them; before, each token's end and each block's grammar starts made the masks again. `Stage::Starts`
    stops after them.
16. **B reads the interpolations** (items 95, 104, 112): a block an interpolation is in is read in segments
    (`b_segments`), each by the three layers from the bit it starts at (the block's masks shifted down, the bytes past
    the block none, which leave every layer as it is). In strings, to the first interpolation's `{` in one of the
    flag (the string's region closes there, its hidden bytes through it). In the interpolation's code, its strings by
    the layers (a region opened there one deep, `d0`) and its brackets outside them by their level, to its `}` at
    level 0 (the tail: the string goes on as its tail's kind, its bits from the carry in) or its format spec's `:`
    (the spec to the byte before its `}`). B's carries hold where a block starts (`m`), the template's kind (`tk`),
    the code's level (`lv`) and whether the string open is a tail; the lanes add a tail of each kind, a spec of each
    and the code at each level below `MAX` (320 in all). What B leaves to variant A is each refused: an interpolation
    in an interpolation's code (the nesting), a comment in code, past `MAX` frames, a `{` or a line end in a spec.
    Over the corpus the maps read 230665 of 230843 chunks at 1 block a chunk (215933 before), 15134 of 15160 at 16
    (11676), 2055 of 2069 at 256 (1168); the waits left are a chunk left in code with a string open (136 at 1 block,
    none at 256), 10 interpolations left to A, 2 runs of four quotes, 2 guesses. Equal to the loop on the cases and
    the corpus.
17. **The masks stratum 5 reads, made once a block** (items 119, 120, 124): every mask a token's start or stop, a
    record's mark, an error or the layout names (36 for Python) is made once a block from strata 1 to 4
    (`derived_into`, `DERIVED`), by chunks each chunk's once, and stratum 5's code reads its word (`m.dw`), its
    neighbours' too, as it reads the carried masks'. Before, each read made the mask again: `m_t_open` alone was
    written 341 times into stratum 5's code, the block's and its neighbours'. A carried mask's arguments are made in
    its own pass, before these. Equal to the loop on the cases and the corpus.
18. **Each chunk's records on its own** (item 99): a run of tokens does to the records' writer what its `WalkRun`
    says whatever the writer's state before it (the byte past them all, past the last, whether a grammar token is
    among them, the token tests' bits after the last one), and two compose by `Walk::then`. By chunks, each chunk's
    tokens (no entry), its run (pass 1), its writer's state by look-back over the runs in waves (pass 3), its records
    from that state (pass 2); the tests' builds check each chunk's state out against the run's. A token's tests are
    one function (`tests`) the records and the runs both call.
19. **The hand-written strata removed**: with each item of 93 to 128 built here (the list above), `rerail-python-lean`'s
    `strata` (`strata.rs`, `strata/middle.rs`, `strata/starts.rs`: 6577 lines), its example `compare_strata`, its
    script `check_strata_branch_free.sh` and its dependency on `rerail-simd` are removed. The generated strata are
    tested against tier 1's token loop (`rerail_python_aot::lex`) and the reference evaluator, on the cases and the
    corpus (`rerail-python-parser`'s `strata_tests`).
20. **The levels in tier 1's records** (items 99, 111, 117, 123): each record's level, the `indented` levels open at
    it, and each extra's, beside the records (`Lexed::levels`, `Lexed::xlevels`, a byte each), made by tier 1 and
    read by tier 2 in place of the columns it asked of the bytes (`level()`; `m_dedent` is `level() < indent`, an
    `indented` level's indent its first token's level, `close_indented` keeps the comments whose level is within its
    own). A level opens at a line's first token after a header's last token, the tokens the grammar puts before the
    mark that enters an `indented` level (the generator finds `':'` in Python's, `header`); at any other line's first
    token the levels deeper than its column close, innermost first, as tier 2's levels end; an extra is within the
    levels open at it no deeper than its column. `lex` makes them in one pass over the records (`levels`, `laid`); the
    strata and the lexer from the middle (`lex_chunked`) by chunks, each on its own: its run is the least column it
    closes the entry's levels to and the levels it leaves open of its own (`LevelRun`), each record's level its own
    levels and the entry's within that least column; the chunks' entries by look-back (`level_then`), then each
    chunk's levels (`levels_by_chunks`). The generator is `bitlex_lex_rust/layout.rs`; a grammar without an
    `indented` level has none. Tested: the levels by chunks of 1, 2, 3, 16 and 256 blocks equal `lex`'s, and before
    each token the levels opened and closed equal the lean lexer's INDENTs and DEDENTs (`rerail_python_lean::layout`;
    62630 places on the corpus, 0 differ), and the corpus's 1642 tapes are the lean parser's.
21. **The strata padded** (item 109): each stratum's array (stratum 1's `B`, 2's `R`, 3's `C`, each carried mask's
    words, the masks made once a block) holds `PAD` zero blocks before the text's and `PAD` after, as `PADDING` is
    after the source. `PAD` is the farthest a read reaches from a block of the text: the generator keeps each read's
    offset (its `prev`s and `next`s) and each mask function's reach, added at each call (`Masks::read`, `reach`); for
    Python it is 5. `M::new` tests the arrays' lengths once, and every read after it is one load of block `q + PAD`
    (`M::at`), with no bounds check; a debug build asserts each is inside the padding. A mask function is made at
    every block it is read at, inside the padding too, and ANDed with whether the block is the text's (`inside`), in
    place of its test of `q`; the bits of a block inside the text (`lv`) are its bytes before the text's end clamped
    to 0 to 64 and shifted, with no branch. The writers write the text's blocks of the arrays (`text_mut`); the
    arrays are made begun and ended (`begun`, `ended`, `zeroed`), and each carried mask's pass writes its own array
    in place, reading the ones before it (one `M` a pass). Tested: every strata and chunked test, the corpus's
    included, with the debug build's assertions on every read; the code as measured in row 109.

# 0721: Kotlin's generated parser takes the lean parser's shape

Status: being built (the user, 2026-11-25: "We will need to make the code match more to get our performance back,
without making the Rerail or Json code match less", then "address all of these"). Follows 0681, 0685 and 0696.

## Intro

Kotlin's generated parser (`kotlin_aot`) is about 1.7 times the lean parser's CPU (`kotlin_lean`), its tier 2 1.4 to
1.65 times the lean parser's own work and its tier 1 about 6.5 times the lean lexer (8251c7bb7b). A count of the
two codes' shapes, tier by tier, found the rules themselves the lean parser's size (137 functions in 4,000 lines
against 151 in 3,522) and five differences, all Kotlin's but the last: rr's and JSON's generated code has none of
them.

- Tier 1 is the two-pass form: a whole-file stage 1 of 144 masks, then a token loop over them, then about 30 more
  whole-file passes for its refusals. rr and JSON get the lean lexer's one-pass form. Kotlin's strings and templates
  trip every condition that refuses it (`bitlex_lex_rust`, `fused`).
- Tier 1 works out ten marks a token (the line breaks, the semicolons, `as_open`, …) and tier 2 checks and tracks
  them in every rule (523 tests, 693 writes of `asks` and `marked`) and on every token (`open_mark`). The lean lexer
  gives a token one line-break flag, and the parser asks the automatic semicolon only where it reads one.
- The marks' lookahead is a function a state: 2,164 functions, 76% of tier 2. The lean parser asks the same with a
  test of a few tokens and, for the hard case, a trial read of its own expression, rewound.
- Precedence is ten functions, each its own copy of the operator loop. The lean parser has one loop with a
  minimum precedence. rr's lean parser has a function a level too (`term`, `product`): that shape stays where the
  grammar is written so.
- A name that is no hard keyword was tested against a list of 26 words, 673 times. The lean parser numbers its
  words hard keywords first and tests one compare (`ident_word`).

## Decisions

1. **A row's hard keywords are numbered together** (`bitlex_tier2::lower`: the keywords' strings hard before soft,
   row by row, each row's in the order of its kinds). A name's test against a row's hard keywords that are one run
   is one range test (`bitlex_rust::kind_test`), as the lean parser's `ident_word`; a row whose are not keeps its
   list. Kotlin's 673 lists are each `!(w::AS_1..=w::NULL_26).contains(&word)`, tier 2's Rust 1.74 MB to 1.52 MB. The
   runs of kinds that make a keyword's leaf one add (`word_kind`) are within a row, so they stay. rr's and JSON's code
   changes only in its word numbers.
2. **An operator ladder is one loop** (`G::ladders`, `G::ladder`). Three or more nested choices `H (op | …)*` of one
   head whose loops end alike (their exits, the marks after them) are one method, `H_ladder(set)`. It is the loop over
   every level's operators in one order that keeps each level's, each operator's tests guarded by its bit of `set` (an
   `unless` of the ladder's: a flag named `#i`, `flag_cond`), so an operator a level does not take falls through to the
   next arm as the level's own decision did. Each level keeps its head's call and its depth, then calls the ladder
   with its set. The lean parser's `expr(min)` takes a minimum, since its levels nest. Kotlin's do not (`gen_op` and
   `kw_infix_op` are some middle levels' only), so the set is a bit set. Kotlin's eleven levels of `unary_tight` are
   one ladder. rr's levels each have their own head (`term` over `product`, `product` over `primary`), as rr's lean
   parser has them, so it has no ladder, and neither does JSON. Their code is unchanged. Both of tier 2's Rust forms
   that call methods (`source`, `tier2_calls`) take the ladders; the one loop's form (rr's `tier2_loop`) has none.
   `RERAIL_BITLEX_LADDERS` prints the candidate groups.
3. **A token pays for the marks no rule takes only where one may hold** (`open_mark`). A mark each of whose
   definitions is a code bit at the token is asked behind one test of those bits of the token's code (with
   `tier1::ASKED` and `TESTED`, constants: where a bit is asked of the gap or the bytes, the test folds away). A mark
   each of whose definitions' runs starts with a kind is asked behind that kind's test, the marks of one kind together.
   Kotlin's plain token (the `_` arm) was five hold tests, each a `taken` bit and a function: now one code-bit test and
   two kind compares, as the lean parser asks a label only at a name. rr's arms keep their tests, its bits being asked of
   the gap; JSON has no such mark.
4. **The escapes after the token loop are passes over the words** (`one_pass_after`). Each escape made of `code`
   (`code_escape`) was its own pass over the file per mask, each a vector of the file's: 26 in Kotlin's tier 1, beside
   the test build's own. Now they are loops over the words, each mask a word: its `prev` its word and the word before's,
   a `fill` its carry, an `any` the word tested. A mask read past its word (`next`) starts a new loop before the read,
   and a mask a later loop reads is kept as a vector as well. Kotlin's are two loops, with one vector (`t108`, read two
   bytes ahead). rr and JSON have no escape made of `code`. A check's reason with a line break in it is written with
   `\n` in its comment.
5. **The gap marks of one mask are one bit** (`DERIVED`, `derived`, `carried`). Gap marks whose tests in tier 1 are
   one (one accumulator, mask or record test) have one carrier, the one of the lowest bit with no `unless after`, and
   tier 1 writes its bit alone. Tier 2 asks the others where a rule reads one: the carrier's bit at the token, and the
   word of the grammar token before for an `unless after` (`bit_at`, `marks_hold`). An extra keeps a derived mark of
   its own gap only where it keeps the carrier, so an extra's is its carrier's bit (`carried`, in `rec_marks_hold` and
   where the pending extras settle at a mark). A mark with token tests, an `else escape`, or one asked of the bytes is
   not derived. Kotlin's `head_ctor`, `by_lf`, `ann_lf` and `semi` (`lf & code`) are one bit, `head_ctor`'s: the lean
   lexer's `nl`, of which the lean parser asks `asi`. Kotlin's test of tier 1's records against the interpreter's
   checks each derived bit as tier 2 asks it. rr's marks are each their own (`DERIVED` 0), and JSON has none.
6. **Stage 1 is made as the token loop comes to its blocks** (`bitlex_lex_rust/interleave.rs`). The two-pass form's
   stage 1 is one pass over the blocks with carries. Its carries are now a state (`Stage1Run`), and the pass runs a
   step at a time from it (`stage1(src, st, o, upto)`, dispatched as before), writing its masks into `Stage1`. Each
   block of the token loop makes stage 1 through the next block, 16 blocks more at a time; a scan of a mask forward
   (`first_bit`, `run_last`) makes blocks as it comes to ones not made (`s1_first_bit`, `s1_run_last`); after the
   loop, stage 1 is made to the file's end, for its escapes (which now join the refusal there) and the passes after
   the loop. Every other read of the loop is at or before the token's last byte, which a scan found, or a few bytes
   past it. So tier 1 reads the bytes once, each block's masks made just before the loop reads them. (The lean
   lexer's `Blocks::of` makes its blocks' masks before its loop, for the whole file; it keeps 5 a block.) The test build's walk of the regions reads a stage 1 of its own, made whole. Kotlin's is the
   only tier 1 of the two-pass form; rr's and JSON's are unchanged. A check's reason with a carriage return in it is
   written with `\r`.
7. **The gap marks of the bytes before a token are asked by tier 2** (`SPANNED`, `spanned`). A gap mark that is a set
   of the skipped bytes since the record before, with a test of the bytes at the start (written from the bytes,
   `Bytes::at`, `text` now among them), or that holds at every skipped byte and every extra since the grammar token
   before (its `here` the extras' regions, which no grammar token reads), is written by no record. Tier 2 asks it
   where a rule reads one (`bit_at`, `marks_hold`, `open_mark`), as the lean parser asks `adjacent` and its scanner
   reads a gap back from a token. Read from the token back over the skipped bytes, and from the record before (the
   grammar token before, or the extra before) forward: a string's part between two grammar tokens is no record and
   carries the gap over, and a part is never ended by a skipped byte. Within a template of the grammar token before,
   only back. Tier 1's accumulators no mark it writes reads are gone. Kotlin's `own_line`, `nl_end` and `apart` are
   asked so, and `apart`'s accumulator is gone. Kotlin's test of the records asks them as tier 2 does, and a test reads
   the gaps around parts and comments. rr and JSON have no such mark (`SPANNED` 0).
8. **Stage 1 keeps only the masks the product reads** (`interleave::test_only`, `interleave::bit_reads`). A mask
   only the test build's walk of the regions reads is stored in a test build alone. A one-byte test of a mask that
   reads no region (`bit(&M, i)`), where `lex` reads `M` only so, is a test of the bytes at `i` (`Bytes::at`), as the
   lean lexer tests `c == b'/'`, and the mask is then one of the first kind. Kotlin's product stage 1 keeps 100 masks
   of 144: 29 were the walk's alone, and 15 are byte tests. The rest are read over a token's bytes (`any_in`,
   `last_in`, `count_in`), by the scans to a closer, after the loop, or by tier 2.
9. **A block's masks are kept together** (`interleave::together`), as the lean lexer keeps a block's in one
   (`Vec<Masks>`). Stage 1's masks the product reads are one `m: Vec<[u64; K]>`, each mask a column (`S1_*`, read as
   `Col`); the helpers that read masks take any words (`Words`: a vector's, a slice's, a column's). A mask tier 2
   takes, the loop writes, or only a test build keeps stays a vector of its own, and a scan that makes blocks of one
   has its vector's form (`_v`). Kotlin's are 95 masks a block together, and 5 vectors, the masks tier 2 reads a
   string's parts by.
10. **A level's call that keeps its caller's questions is a call** (`call_asks`). `asks` carries the questions a
   level that may end at a mark asks (Kotlin's: only `semi`'s, the lean parser's `stmt`). A call that keeps every
   one (`asks & keep | set` is `asks`) saves, sets and restores nothing. Kotlin's 16 such calls are plain calls; 94
   set it. rr and JSON have none.
11. **Stage 1's masks are read from the bytes where `lex` reads them** (`interleave::bit_reads`,
   `Bytes::partial_windows`), as the lean lexer reads its bytes: a test of one byte at the byte, a scan, a count, a
   forward mask's bits (`put`, now `wput`), a backward scan (`last_in`, `wlast_in`) and a pass's word (`M[i]`,
   `prev(&M, i, k)`) 64 bytes at a time from the bytes (`Bytes`' windows, the one pass's), `lex` generic over the SIMD
   backend (`generic_lex`). An escape's carry at a window is read back from the bytes: the parity of the run of its
   escaping bytes that ends before it (`esc_back`), simdjson's carry, so an escape reads from anywhere, not only from
   a token's start; `text` is its bytes' windows (`wbyte`). A mask with a read with no such form (a `fill`, whose
   carry is the state since the file's start) stays stage 1's. A scan of the bytes ends where stage 1 may not yet be
   made, so it is made through the scan's end (`s1_past`). A mask a comment names, or only the test build reads, is
   the test build's. Kotlin's stage 1 keeps 21 masks a block, the fills and the masks read with them, and the 5
   vectors tier 2 takes; tier 1's Rust is 304 KB to 782 KB, each mask's window a function of its own (`w_*`). rr's
   and JSON's code is unchanged.
12. **A fill is read from the bytes too** (`fill_back`). Its carry at a window is whether it holds at the byte
   before: read back over the bytes that continue it to the nearest one that starts it (it holds) or ends it (it
   does not), as the lean lexer reads a run. Kotlin's fills are all such runs (a word's, a number's, the gap after a
   `;` or a line break, an `as` type's), not a state from the file's start, as step 11 said. Each fill's and escape's
   window and test is written once (`wf_*`, `af_*`) and each grammar mask's (`d_*`, `at_*`), as the lean lexer writes
   a read once, not inlined into every mask that reads it. Kotlin's stage 1 keeps no mask a block: only the 5 vectors
   tier 2 reads a string's parts by. Tier 1's Rust is 607 KB (304 KB before step 11). rr's and JSON's code is
   unchanged.
13. **`marked` is cleared where a rule may end with it set, and `asks` is set where its context is** (`G::ends_as`,
   `bitlex_rust/asks.rs`). `marked` (a mark taken last, no token or rule's end since) is cleared at a rule's end
   only where its body may end on a mark or take nothing: one that ends on a token had it cleared by that token's
   take. Kotlin's clears are 9 of 191. Within a level `asks` is its entry's (each call restores it), so the values
   each level is entered with are a fixpoint over the calls (`settle`). A call whose setting leaves its caller's values
   as they are is a plain call; a level every caller sets alike sets it at its start; and a rule that sets it alike for
   every call that sets it, and reads none of it, nor do the levels it calls plainly, sets it once at its start, for
   the context (`contexts`), as the lean parser sets `stmt` where a statement or a parenthesis starts. Kotlin's 94
   settings at calls are 27, each a rule's one switch (an `if`'s or a `while`'s condition, a parameter's type, a
   template), and 22 levels and contexts set their own. rr's code changes only in an inlined block's indent; JSON has
   neither.
14. **A mark's mask is taken under its `unless after` one-byte tokens** (`under_unless`). In the gap since the
   grammar token before, no byte of such a token is code: a code byte of one is a grammar token, the one before,
   which the `unless` excludes. So `code & C`, `C` a class of those bytes, is none there, and what it empties goes
   (a `prev` or a `fill` of none). Kotlin's `semi_close` (`close_at unless after ";"`) is then `lf & code`, the line
   break's carrier: a derived mark (`DERIVED`), not tier 1's. A comment's own mark of such a mask holds its `unless`
   too, of the grammar token before it (`carried(before, bits)`, `before_x`), as the interpreter's mask gives it
   (after a `;`, none). Tier 1 writes three of the ten marks: the line break (the lean lexer's `nl`), `as_open` and
   `real`. rr's code changes in `carried`'s parameter and two blank lines; JSON's not.
15. **A gap mark of a fill is asked by tier 2 of the bytes, `code` of the records** (`code_at`, `Bytes::code_fn`).
   A byte is code where no extra holds it, nor a token of a region (a string's, a character's, a name in backticks:
   the rows that read a region, their kinds their own or their first bytes', none another row's). A gap mark whose
   accumulator reads a fill is tested at each byte since the grammar token before's second (`spanned`, given
   `code`), each mask's test written once (`ca_*`), its fills read back from the bytes. Kotlin's `as_open` is so:
   tier 1 keeps no `as_lt` over the gap. Tier 1 writes two of the ten marks, the line break (the lean lexer's `nl`)
   and `real` (its real literal's kind); tier 1's Rust is 573 KB. rr's tier 1 gains `code_at` (its regions none),
   and its calls of `spanned` the question; JSON's code is unchanged.
16. **Tier 2 reads a region token's parts of the bytes at the token** (`span_reads`, `Span`, `field`), as JSON's
   tier 2 reads a string's pieces: tier 1 keeps no mask of the file for them (`Masks`, its 37 vectors, and stage 1's
   vectors of their values outside the regions, are gone). Tier 1 gives a token's span of the bytes (`span`: its
   region by its opener's test, its closer by the region's search, its last byte), whether a region opens at a byte
   (`opens`), and each field's word of 64 bytes (`field`), written as tier 1 wrote it over the token (`field_lines`,
   one window, `win_put`). `bit_reads` reads their masks of the bytes as it reads `lex`'s. Tier 2 scans a field a word
   at a time (`ffirst`, `fbit`); a template's `}` is the first byte after the template's last token that opens the
   region its string resumes (`tail_at`), the regions of the strings open over templates a stack (`string_k`).
17. **The escapes made of `code` are tested in the token loop** (`code_pass_in_loop`), as the lean lexer refuses at
   the token it reads: word `i` of `code` is known once every token that starts before its end is read, so the passes
   over the words step to each block at its start (`code_pass!(b)`) and finish after the loop. A pass that reads an
   earlier one's mask past its word steps a word behind it, that mask in a ring of four words; `code` is the region
   tokens' spans not yet passed (`code_spans`), each word in a ring too. The test build keeps `code_l` and holds each
   word to it. The product's `lex` makes no vector of the file but its records (`lv` too is the test build's).
18. **A rule that is no level ends with the level it is in** (`follow_taken`, `exits_ending`): a mark that follows it
   only where the level it is in ends is that level's, so a call in it keeps the caller's `asks`; only a mark a
   caller takes after it sets them. The precedence ladder's operands no longer set `asks` (12 did): tier 2 switches
   it in 30 places, true where a statement or a class member starts (2) and false at a bracket, a condition, a
   parameter, an annotation or a template (28), as the lean parser switches `stmt` in 30 (true at 6, where its
   statements, a block, a class's or an enum's body, a lambda or a `when`'s body start).
19. **The ladder takes a minimum** (`ladders`, `flag_cond`), as the lean parser's `expr(min)`: each level its minimum
   (by how many operators it takes, the widest 0), each operator its precedence, binding where `p > min`. A generic
   call binds where `5 > min`, as the lean parser's where `min <= COMPARISON`; `as_kwi`, which only the comparison's
   operand takes, is tested of that level (`matches!(min, 4)`), as the lean parser tests a keyword as a name apart.
20. **Soft keywords are numbered by class** (`bitlex_tier2::lower`): in their row's order, as the lean parser lists
   its words (`w`), where they were numbered by their leaf kinds; Kotlin's row lists them by class, the modifiers by
   their nodes. A word set whose numbers run three or more is tested as ranges (`moves::word_pattern`), and the
   choice-of-tokens pass (`classes`) counts a set by its tests, a run one. A modifier is one range, where it was
   `SOFT_WORD[w] != 0 && !matches!(w, …)` of the 17 soft words that are none. The longest word tests left (15 to 17
   alternatives, ranges among them) are where an expression or a statement may start: punctuation, keywords and
   names, as the lean parser's `starts_expression` matches 17 token kinds and two word classes. rr's soft words are
   renumbered too; its code differs only in its numbers and in two tests now one range each
   (`PUNCTUATION[w] != 0 || w == LBRACE`, `TRUE | FALSE | NULL`).
   The words a declaration starts with are three runs (`VAL..=TYPEALIAS | AT | INIT..=CONSTRUCTOR`).
21. **Hard keywords and punctuation are numbered by class too** (`bitlex_tier2::lower`): every keyword row in its
   order (a leaf's kind is its word's, `word_kinds`, whatever its number), and a token mark's words printed as ranges
   (`moves::word_pattern`). Kotlin's rows list them by class: the hard keywords that start nothing, the expression's,
   the declaration's, the loops'; the punctuation's equality operators together and those that may start an
   expression last. `as_kwi` is `CLASS..=DO | PACKAGE`; the statement's start `THIS..=DO | LPAREN..=AT | BY..=OUT |
   SEALED..=ENUM`. No word test in tier 2 lists more than two keywords: the two that list four or more words are
   punctuation's (`IN | AT | LPAREN | FILE`, a postfix's `DOT | BANG_BANG | LPAREN | LBRACK | PLUS_PLUS..=COLON_COLON`).
   rr's code differs in its numbers and its ranges' ends.
22. **`asks` is set true where a body starts** (`asks::lift`), as the lean parser sets `stmt`: a level's own setting
   that ignores its caller's (`r_statement`'s, `class_member`'s) goes up through its callers that make no node (a
   list's loop, `member_ends`) to the one that makes the body's, which sets it for every level it calls; its own reads
   of its old value are constants there (`statements`' `ask_semi(true)` at its end, nothing at 0, is gone). Where that
   level's other callees read what it would set, the call is set instead (`source_file`'s statements: its file
   annotation's type arguments read the root's). Tier 2 sets `asks` true at `statements` (the lean parser's
   `statements`, a block's and a lambda's), `control_structure_body` (a `when` entry's body, as the lean parser's
   `when_expression`, and an `if`'s or a loop's), `class_body`, `enum_class_body` and the file's statements: the lean
   parser's six body starts, the block and the lambda one method here. The callees ignored their callers' value: the
   parse is the same.
23. **Kotlin's punctuation by class, a postfix's and a prefix's tokens runs**: `*` `/` `%` together, then the equality
   operators, then a postfix's tokens (`.` `!!` `(` `[` `::` `++` `--`), a prefix's (`++` `--` `+` `-` `!`), and the
   others an expression may start with (`{` `@`), each set one run. One word test lists four words, of three classes
   (`IN | AT | LPAREN | FILE`: a hard keyword, two punctuation's and a soft one), which no order of classes makes one.
24. **A word set of three classes stays a `matches!`**: `type_projection`'s start (`IN | AT | LPAREN | FILE`, a hard
   keyword, two punctuation's and a soft one) is no run under any order of classes. A table of it (`WORD_SET_0[w] !=
   0`, as the lean parser's `modifier(code)`) is a load, where the compiler makes the `matches!` of four words under
   128 a test of a constant mask; renumbering them into a run breaks the classes' runs that hotter tests are (a
   statement's start, a name's). Kept as the `matches!`.
25. **A token's window tests ask only its own bytes**: a test over a token's bytes (`count_in`, `first_in`, `any_in`)
   calls its window function with the token's range as a mask (`upto(p, l)`), ANDed into its first conjunct before the
   early exit, so a byte in the window past the token starts no fill. Measured alone on the corpus (491 files, 3.6
   MB, same run, best of 15): tier 1 743 ms against 735 ms before 0721, no change.
26. **An escape at a number's end is tested there, once**: an escape with a factor that is a run's last byte (`Y &
   ~next(Y)`, joined or narrowed), or `prev` of one, holds only at that byte or the next. It is tested by bytes at the
   token's end (`l`, `l + 1`) in the rows whose run is `Y`, as the lean lexer's number reader refuses at the number's
   end. Kotlin's three (a digit after a binary number, a word touching a real number, a number that ends in `_`) leave
   the name arm; the other rows assert, in a test build, that it holds at none of their bytes. rr and JSON have none.
   Measured (same run): tier 1 243 ms against 735 ms before 0721 (3.0×), the AOT parse 507 ms against 982 ms (1.9×).
27. **A character is decoded only at a byte past ASCII**: a window test's early exit counts a mask of the bytes
   (`d_`) or a fill (`wf_`) as many classes, so a name's "a byte above 0x7f, not a name's letter" reads `cls_high`
   first and `d_uni` only where it holds, as the lean lexer's `name_end` decodes only at a byte from 0x80.
28. **An escape at a row's start is tested at its token's first byte**: one with a row's `start` as a factor holds only
   at the first byte of that row's token. It is tested there, its other factors alone (the row holds its start), and
   the other rows assert in a test build that it holds at none of their bytes. The operator's "a triple's last byte
   starts a pair" is `at_two_start_three(s) && at_two_start_two(s + 2)`, its own bytes as the lean lexer's `match`
   reads them, no longer a scan of the pair masks over every operator's and number's bytes.
   Measured with 27 (same run, m1max, best of 15): tier 1 45 ms against 229 ms after 26, the AOT parse 278 ms against
   469 ms. rr and JSON are unchanged.
29. **An escape made of `code` is tested at its bytes, its context read back** (in place of step 17's masks over the
   words): its factors of the bytes alone (`semicolon`, `high`, `prev(gt)` and a blank, a `/` or a `\r`) are a word's
   window as the loop passes the word, and at each byte they hold at the whole escape is tested there
   (`rca_*`, `rcaf_*`), its fills read back from the byte and `code` of the region spans the loop has read (`code_of`),
   as the lean lexer looks at a `;`'s line only at the `;`. No fill is carried from word to word, and every span is
   kept. An escape with no factor of the bytes alone keeps step 17's form. Kotlin's three ("a name's letter past ASCII
   touching a number", "a `;` after a line break and a comment", "a blank, a comment or a `\r` after a type the lean
   parser may split", the last now with refusal tests of its own). Measured (same run, m1max, best of 15): tier 1
   34 ms against 45 ms after 28.
30. **The token loop reads a block's cheap masks from its word, and a pair set by tables**: in a row of code (and the
   loop's head), a read of a mask of four classes or fewer and no escape is its block's word (`k_M`, made once a block
   at the loop's head), then windows past the block (`brun_last`, `bfirst_in`), as the lean lexer's `lex_blocks`
   reads a name's run and a gap's line end of its block's `word` and `eol`. A mask of fills or more classes stays a
   window where a token asks it: made every block, the number's and the decoding's masks made tier 1 4.4 times
   slower. A set of four texts or more (a `pairs` mask, or one side of its `&`) is tested by a table a byte position,
   each byte's bits the texts with it there (`AT_TWO_START_2_0[src[q]] & AT_TWO_START_2_1[src[q + 1]]`), as the lean
   lexer's `ONE[c]` and `FOLLOW[next]`. Measured (same run, m1max, best of 15): tier 1 32.6 to 33.9 ms against 34.0 to
   34.8 ms after 29.
31. **Stage 1 runs only in a test build where the product reads none of it**: where every field of `Stage1` but
   `refused` is a test build's and no escape of stage 1's sets `refused`, its runs (at the loop's head, in `s1_past`,
   after the loop) are the test build's alone, its checks' masks. The token loop reads the bytes, as the lean lexer
   reads only the block masks its loop asks; Kotlin's stage 1 made every class and fill of the grammar a block, read by
   nothing. Measured (same run, m1max, best of 15): tier 1 22.9 to 23.7 ms against 32.0 ms after 30; the whole AOT
   parse 263 to 285 ms against 264 ms, unchanged.
32. **A number is read forward from its first byte, as the lean `number` reads it**: a token's run (`run_last` of a
   mask that is a union of fills and byte tests, such as `nb`) is read part by part from the token's first byte, where
   it was a window fill read back (`wf_9`, `wf_10`). A part's `prev` of another part is a bit of the parts that held at
   the byte before (`last`), so no fill is read back. A fill whose stop is a class's complement is that class's run
   at once (`wfirst_clear`, the lean lexer's `class_end`), where its byte and the one before are the class's and no
   other part can start in the class's run, which is proved from the bytes each part tests and their offsets. The
   lean lexer's `digits` and `exponent`: decimal digits, a `.` and the fraction's digits, `e`, a sign and the
   exponent's digits, `f`; hex and binary digits after `0x`, `0b`. Unlike the lean lexer, every part is tested at
   each byte where the number changes part, and the start's test is repeated there. A test build checks the run
   against the mask over the file. Measured (same run, m1max, best of 15): tier 1 15.6 to 16.3 ms against 24.4 ms
   after 31.
33. **A test at a number's end reads the terms its run ended in**: the run read forward (32) leaves the terms it
   ended in at the token's last byte (`end_last`). A test there (an escape anchored at a run's last byte, at `l` or
   `l + k`) takes what the run tells: its mask holds at `l`, neither it nor its terms at `l + 1`, its terms at `l` are
   those bits. The run's terms and the test's masks are compared in one form, each name in place down to the classes
   and a union's term that holds at no byte of the other side of an `&` left out. An `&`'s side that reads no fill is
   tested first. So `a word touching a real number` is `!(end_last >> 0 & 1 == 1) && w(l + 1)`, and `a number that
   ends in _` tests `src[l] == b'_'` first, as the lean lexer, whose `digits` ends on a digit, reads no fill at a
   number's end. The other numbers' masks (a hex fill in a decimal number's test, `nb` in a hex number's) stay, read
   after the bytes' tests. The token loop's reads of a fill back: 111, against 223 after 32. Measured (same run,
   m1max, best of 15): tier 1 15.7 to 15.9 ms against 16.3 ms.
34. **A number's end tests read one kind of number, as the grammar's assumptions say**: a test at a run's end (33)
   reads its masks as the token's kind's assumptions (`assume … in KIND m = e`) read them, as its run does: each
   assumed mask, made of the masks in place as the test is (`in_region`), is replaced where it is a part of the test,
   and each term of a union assumed empty is empty too. A test build checks the test so read against the rule's at
   that byte where an assumption is not proved. A fill whose start holds nowhere holds nowhere (`simplify`). The
   grammar says a number of one kind holds no other kind's mask (`in integer_literal hx = empty`, `in hex_literal
   nb = empty`, ...), as the lean lexer reads one kind of number at a time. Every test at a number's end is then the
   terms its run ended in and the bytes there: `a number that ends in _` is `(end_last >> 0 & 1 == 1 || …) && src[l]
   == b'_'`, a hex number's `end_last >> 1 & 1 == 1 && src[l] == b'_'`. The token loop's reads of a fill back: 29,
   against 111 after 33.
35. **Past a number's end, the byte is none of the class its last term stopped at**: a run read forward ends where no
   term holds; where it ended in a fill stopped by a class's complement (`fill(…, ~decd)`, `fill(…, ~hexd)`), that
   fill's stop held at the byte after, so the byte is none of the class. A test at the run's end that asks of that
   byte a class within it is empty (`past_run`), and a test so emptied is not written. The terms a run ended in are
   of no byte, so no `prev` or `next` reads them elsewhere. `a digit after a binary number` is then tested in the
   binary number's row alone, where a digit past `0`, `1` and `_` may follow; a decimal or hex number, whose digits
   hold every digit, ends at none, as the lean lexer's `digits`.
36. **A stop a scan found is told by its bytes**: a region's reader scans for its next stop (`first_bit` of a union of
   terms, its byte `c`, or `close` where a template's tail keeps it). A test at that byte, where it is one of the
   union's terms and each other term has a test of a byte that the term's tests of that byte hold none of, is the
   term's tests of the bytes alone (`at_found`); where it is no term and each term is so apart, it holds there at no
   byte. The string readers' `${` is then `src[c] == b'$' && src[c + 1] == b'{'`, with no scan back over
   backslashes (`escaped(bs)`), as the lean lexer's `string_end` matches the byte it stopped at; a one-`$` opener in a
   `$$` string holds at no stop, and its branch is not written (`drop_never`). The token loop reads a fill back once:
   `a ; after a line break and a comment`.
37. **A `;` after a line break and a comment is the loop's, as the lean lexer's gap**: the token loop keeps a fill as
   each token's last-byte value where its start `X` holds in no region, or at a region token's first byte alone; there
   `X` is read as the loop knows it at a token's start (`at_start`), with the region and its opener's bytes known
   (`opener_start`). So is a stop at a region token's first byte. A mask of the regions that a fill reads at the byte
   before (`prev(code)` in `r_first`) is kept as a fill's `X` is (`fill(prev(M), empty)`, its `X` alone: `xl_I` at a
   token's last byte, `xs_I = s > at || xl_I` before the next, where `M` holds at every skipped byte); a test over a
   token's bytes reads no such fill. A mask at a token's first or last byte tests no bound (`s`, `l` are in the
   file), and `X` at a token's last byte is of its bytes where it is the same at each. The grammar's escape is as it
   was: written of the region openers (`o_line | o_block`), the masks' prover proves none of the blank marks it proves
   with `r_first`. `fill(lf & code, …)` is the lean lexer's `nl` in `skip`, `fill(cmt_on_lf, …)` its comment after
   it: a comment's row sets `fill_13 = (xs_3 && fs_9) || fs_13` and keeps a line break through it (`fill_9 = !xs_3
   && fs_9`), a token of code clears both, and the `;` row tests `src[s] == b';' && fs_13`, where the code pass read
   the fill back (`rcaf_5`). What the code pass still reads back is two masks: `as_lt` (a fill) and `number`
   (`rca_as_lt`, `rca_number`).
38. **The code pass reads no mask back: `number` and `as_lt` are the loop's**: a mask of the regions that an escape
   reads at the byte before is kept as a fill's `X` is (step 37), and an escape that reads one is tested at a token's
   start and over its bytes after its first, read through the kind's assumptions (`kind_names`: a name's bytes are
   code and hold no number's bytes after its first; a hex or a binary number is a number; an operator's bytes are
   code and no number's). The name's escape is the lean lexer's `name_end` `wide` flag: `matches!(src[s],
   0x80..=0xff) && xs_5` at its first byte, and over its tail a fill the loop keeps (`fs_7`) and a scan for a
   letter past ASCII. Where an assumption is not proved, a test build checks the loop's value against the mask.
   An escape `prev(F) & prev(C) & R` that holds at skipped bytes, with `F` a kept fill and `C` a class no token's
   later byte meets where a byte of the token may be `R`, holds only at a gap's first byte (`at`), so it is tested
   there at each token's start and after the last token, as the lean parser asks what follows a `>`: `fill_13 &&
   src[at - 1] == b'>'` and `src[at]` a blank, `/` or `\r`. In a region after its start it is none where the byte
   before is in no fill the loop keeps at a region token's last byte. `rca_as_lt`, `rca_number` and `any_at` are
   gone. The loop keeps `as_run`, `as_dot` and `as_lt` per token for it, and their rows' values are written as scans
   over the token's bytes (`fill_11` in a name's row reads `wlast_in` and `wfirst_in`), where the lean parser reads
   the type's tokens (`as_split`).
39. **A kept fill's row reads its kind's assumptions and its bytes' classes**: in a token of code's row, a fill's
   `X` and `E` are read as the token's kind assumes them (`kind_read`; a test build checks the value against the
   mask where an assumption is not proved), a one-byte `text` is a class, and a class is tested at the token's
   first byte as one of the bytes it may be (`class_at`: `matches!(src[s], b'.' | b'<' | b'>' | b'?')`), and over
   an operator's bytes after its first byte by byte (`known_tail`: `l > s && src[s + 1] == b'.'`). Where nothing
   starts after the last stop, the value is `!stop && v`. A fill within a kept fill reads the row's `fill_J` as set,
   not its expression again, and `Known`'s `&&` and `||` name each operand once. A name's row keeps `as_run` as
   `fill_11 = (xs_11 || fs_11)` and `as_dot` as `((xs_11 || fs_11) && fs_12)`; an operator's reads its bytes. A
   number's row still scans its tail for a stop (a sign after `e`), as does the gap before a token for one.
40. **A token's fills read no scan: the gap, a run and an operator's bytes keep them**: step 39's name row still
   scanned its bytes for `as_kw` (`fill_11 = … || wfirst_in(n, s, l - 1, …)`), which it said it did not; now a
   `prev(X)` fill reads `X` before a token's last byte as none where the row's start allows it none, or where the
   grammar assumes it none at starts (`assume … at starts as_end = empty`, `as_end = prev(as_kw)`, proved), and the
   name's row is `fill_11 = (xs_11 || fs_11)`. Over the gap, a fill whose stop is every skipped byte is `s > at`
   (`fs_7 = fill_7 && s == at`), and a `prev(X)` fill reads the gap's last stop once a token (`gap_last_t90`, as the
   lean lexer's `skip` notes the gap): `match gap_last_t90 { None => xl_11 || fill_11, Some(q) => q == at && xl_11
   }`. A token's run read forward (a number's) keeps what is asked of its bytes after its first as it reads them, as
   the lean lexer's `number` knows it read an exponent: the classes (`seen`, `end_seen`: `fill_11 = … !(end_seen >> 0
   & 1 == 1) && (xs_11 || fs_11)`) and the fills (`run_fill`, `fills`, `end_fills`: `fill_7 = (end_fills >> 0 & 1 ==
   1)`), where no jump of the run passes a byte they read unread; else as before. `X` a part of the row's start
   holds at its first byte (`int_at = num_start & …`). A kind's assumptions are of its token's bytes: read through no
   call but a `prev` of one byte past the first byte (`replace_here`), so `fill(num_start, ~w)` in a name keeps the
   number before it (`xl_5 = fs_7`) under `assume … in simple_identifier num_start = empty`. Over an operator's bytes
   a stop that is no class is tested at each byte the pairs allow it (`l >= s + 2 && …src[s + 2]…`).
41. **A fill a run keeps reads the terms at the byte before, as the lean lexer's number**: in a run read forward, a
   byte after the first follows one of the run's bytes, and the run knows which terms held there (`last`). So a
   fill's `X` there is, for each term, `X` given that term at the byte before (`in_run_test`): a `prev(Y)` of it is
   decided by the bytes the term may hold at and what it states of the byte before it (`decide`), read of the ways
   it may hold (`ways`, as the generator's `cubes`: the exponent's digits `ex` start at a digit, never at its sign).
   The bytes at the byte itself are one class, what is left of the byte before a class of the term's bytes, and the
   run's own class tests are of the run's bytes. `num_start` in a number's run is `last >> 5 & 1 == 1 &&
   matches!(src[q], b'0'..=b'9')`, a digit after the exponent's sign, and its stop `matches!(src[q], b'+' | b'-' |
   b'.')`; the run notes a sign as `matches!(src[q], b'+' | b'-')`.
42. **A token's run is read once, and its check reads what it found**: an unproved run's check was
   `assert_eq!(run_last(&R, s), run_last(&V, s))`, so the byte form read `V`'s run a second time, in the test build's
   check, and the fills and notes a row reads (`end_seen`, `end_fills`, step 40) were that second run's. A build without
   `test-hooks` read them as none: the integer row's `fill_7` was false at any integer of more than one byte. The
   check is now `assert_eq!(run_last(&R, s), l)`, and a run in a check is never read forward. One run per number row,
   as the lean lexer's `number`; the file is 17 KB smaller. The tests build `kotlin_aot` without `test-hooks`, and no
   input read the fill: a name touching a number now has its cases (`suffixes_are_the_names_touching_a_number`), which
   fail with `fill_7` false.
43. **A run reads its first byte apart, and each byte after through the terms before it, as the lean lexer's
   `number`**: the terms at a byte that follows none are a closure (`first`), read at the token's first byte, and at
   the byte after where none holds there (the hex and binary runs, `prev(hex_at) | hx`, begin at the `0`, which no
   term holds). After it, a term's start that reads no term's bit is read as each term at the byte before tells it
   (`in_run_test`, step 41). So term 0 of a number is `last >> 5 & 1 == 1 && matches!(src[q], b'0'..=b'9') &&
   !(src[q] == b'0' && …)`: a digit again only after the exponent's sign. A test is written as the lean lexer writes
   one (`lean_at`):
   - one class per byte;
   - the terms' bits one mask (`last & 0b1001 != 0`);
   - a byte past `q` bounded by the file, a negated one before it true outside it (`q < 1 || …`);
   - `A & ~(A & B)` as `A & ~B`.

   A step is one `q = if … { class_end } else { q + 1 }`. Step 42 says the tests build `kotlin_aot` without
   `test-hooks`: they build it with them, and the check's second run set the values there. That no input read the fill
   stands: the tests passed with `fill_7` false.
44. **A run's first byte is its row's start, as the lean lexer's `number` is called where its first byte is one**:
   a row is chosen where its start holds, as the at-starts assumptions read it. So each row's start, read through its
   kind's assumptions as its run is (`RowArm::start_read`), is a fact at its token's first byte (`Bytes::row_start`,
   passed to the two-pass form, `bit_reads`). What a fact states is its factors at their offsets, held or not, and the
   bytes there (`facts_of`). A test is decided from facts (`decide_at`, `given_at`). This is step 41's reading of a
   term at the byte before, now with offsets: a `prev(Y, 2)` is decided through the term before it, and a fill's
   byte before is its start's or one of its own. So the runs read no byte before their token:
   - the integer run is `let mut now = 0b1u32;`;
   - the real run, which starts at a `.`, is `0b100`;
   - the hex and binary runs, which no term holds at the `0`, are `q += 1; let mut now = 0b1u32;`;
   - a hex digit's term is `hexd(q) && last & 0b11 != 0` (after the `x` or a digit), and the `x`'s term no longer
     follows a digit.

   An `|`'s branches that differ in a term's bit alone are one test of their bits. The row's start is checked as the
   rows' choice is: the run's end against the rule over the file, in a test build (`assert_eq!(run_last(&R, s), l)`).

45. **A digit after an exponent's sign starts no number, as the lean lexer's `exponent` reads it**: the grammar's
   `num_start` held at the `5` of `1e+5`, so the run's term 0 had to exclude a `0x` or `0b` starting there (`1e+0x`),
   which lean's `number` has no counterpart for. A digit after a sign after an `e` of code in no word now starts none
   (`~prev(sign & prev(w & e_letter & ~word_span))`). `word_span` is a word's bytes from its first letter, read over the
   bytes alone (stage 1's): a region's bytes at its start and end touch no word of code. The loop's `word_run` would
   not do, as a fill the loop keeps is no mask of stage 1 outside the regions (`in_region`), and every mask read of it
   would leave stage 1. `x1e+5` is `x1e + 5`, as in lean. Lean refuses `1e+5.5`, `1.5e+5.5`, `1e+5e5` and `1e-0x1`, and
   the grammar now does too. It also refuses `1e+5e+5`, which lean reads as a number, `e` and `+5`. That is safe: the
   file falls back (`tests::an_exponents_digits_start_no_number`).
   - The two decimal kinds assume their bytes are in no word (`in integer_literal word_span = empty`, and the same for
     `real_literal`), as they assume them code. A test build checks it.
   - A kind's assumptions hold at each byte of its token, so where a run's term is read from the terms at the byte
     before, they hold wherever the facts place a term of the run (`Facts::tok`): the term's own byte, and a `prev(T)`
     of a term `T` it states (`e_sign`'s `prev(e_at)`). There a mask the kind assumes is decided as its assumption
     (`decide_at`). So after the exponent's sign the `e` two bytes back is in no word, and no number starts: term 0
     in the loop is `decd(q) && last0`, as lean's `digits`. The fill a run keeps of `fill(num_start, ~w)` starts at
     no byte after the first and is cleared at a sign or a `.`. The `last >> 5` restart is gone.
   - A fill's note is made where it is read (`fill_note`), with its row's kind: a read is kept only with its note.
     Before, the note was made after every row was read, and one whose test was then not of the bytes was dropped
     while its read stayed (`end_fills`, never set).
   - A count of one byte over a run's token, of a union of the run's terms as the kind's assumptions read both
     (`run_terms`), is the run's note: it is set where one of those terms holds at a byte the run reads
     (`ever_in(&V, s, l, TERMS)`, `seen |= …` where `now & TERMS != 0`). So a decimal number's `real` is whether the
     run read a fraction, an exponent or an `f`, as lean's `number` knows it, and not a count of a mask over the
     token's bytes. A test build checks it against the count.
   - The shipped answers are blessed again (`RERAIL_BLESS_ANSWERS=1`): a cold compile of the new masks does not fit the
     default budget (decision 0646).

   What this costs: the masks read from the bytes that read `num_start` carry the `word_span` fill. These are the
   tests over a token's bytes of the escapes that read it (a `0x` or `0b` with no digit, at the integer and real rows;
   at a hex or binary row's first byte with `num_start` written out, as before) and their windows. The generated
   tier 1 has 42 KB more product code (646 KB against 604 KB) and 7 KB more checks.

46. **A `0x` or `0b` with no digit of its own is a decimal number and a name, as the lean lexer's `number` reads it**:
   lean takes the hex path only where `digits(s + 2, &HEX)` finds a digit, and `HEX` has no `_`; else the `0` is a
   decimal number and the `x…` a name after it, which its parser refuses. The grammar's `hex_at` and `bin_at` now
   ask for that digit (`next(hex_digit, 2)`, `next(bin_digit, 2)`), and so do their `at starts` assumptions and
   `int_at`'s. The escape "a `0x` or `0b` with no digit" is gone, with every reader of it: the test over the integer
   and real tokens' bytes, the one at a hex or binary row's first byte, and their windows. `0xg`, `0x` and `0b2`
   are refused by the integer's suffix rule, as `1x` is. The masks read `0x_1` and `0b_1` as hex and binary
   numbers (`hexd` and `bind` hold `_`), where lean reads `0` and a name: both are refused now
   (`tests::a_0x_with_no_digit_is_a_decimal_number`, which replaces `the_0x_escape_is_the_interpreters`).

   Against the merge before it (c4feb4d921), tier 1's product code is 12 KB less (494 KB against 507 KB, comments and
   test-build code left out) and its checks 6 KB less. The windows that read an exponent's `e` are 24 KB, against 33
   KB before and 21 KB at step 44: the rest of step 45's cost is the escapes after a number, which read `num_start`
   through `int_last`, `n_last` and `number`.

47. **A number's escapes at its end read the run, as the lean lexer refuses at the number's end**: the escapes after
   a number (a digit after a binary number, a word touching a real number, a number that ends in `_`) are tested at
   the token's last byte `l` or the byte after, where the run tells their masks (`at_run_end`): its mask holds at `l`,
   at `l + 1` neither it nor its terms hold, and its terms at `l` are those it ended in (`end_last`). The run's terms
   are read as the row's kind's assumptions read them, at every byte; an escape's masks were read with them at its
   own byte alone (`kind_read`), so a `di` or an `nb` inside `int_last` or `n_last` matched no term, and each was
   written out from the bytes, `num_start` and its `word_span` fill with it. A mask is now matched to a term as the
   kind's assumptions read it, and left as it is where it matches none (a test outside the token, as `code` at
   `l + 1`, is never read so). So the tests are:
   - a word touching a real number, at the integer and real rows: `!end0 && (word | high)(src[l + 1])`;
   - a number that ends in `_`: `(end0 | end3 | end6) && src[l] == '_'` at a decimal row, `end1 && src[l] == '_'`
     at a hex or binary row;
   - a digit after a binary number: `digit(src[l + 1]) && end1` at the binary row, and none at the decimal rows,
     where the run's stop at a byte no `decd` decides it.
   - The windows those tests read are no longer named: the generator drops a window function nothing names
     (`unread_windows_dropped`), with its doc and attributes.

   Against step 46, tier 1's product code is 423 KB against 494 KB (comments and test-build code left out), and its
   checks 171 KB against 189 KB. Of the 71 KB, 55 KB are window functions nothing called, some since before this
   step: rustc left them out of the program, so the program shrinks less than its source. The windows that read an
   exponent's `e` are 7 KB, against 24 KB at step 46 and 21 KB at step 44, before `word_span`. The other generated
   lexers (rr's, JSON's, Python's) are unchanged.

48. **Whether a run read a term of a union is told by the term it ended in, where its terms say so**: a decimal
   number's `real` was a note the run set at each byte where a fraction's `.`, an `e` or an `f` held (`seen`, step
   45), which lean's `number` has no counterpart for: it knows the number real by the path it read. Of a run's terms
   as a graph (each term's test after the first byte names the terms it may follow, `\0lastK`; a branch that names
   none, or names one under a `~`, may follow any), `A` is the terms reachable from the first byte's without a term
   of the union, and `B` those reachable from one. Where no term is of both, and no term of `A` may hold at a byte
   with one of `B` (their bytes meet, and the terms before them may, from the first byte's), a byte's terms are all
   of `A` until a term of the union and all of `B` from it on, so the run read one exactly where it ended in a term of
   `B` (`told_by_end`). So `real` is `end_last & 0b11111110 != 0`: the run ended in no term but the integer's digits.
   The note and its test at each byte are gone from both of the integer row's loops. A test build checks it against
   the count, as before. The run's other notes (a sign, a `.`, for the `as` type's fills) are of bytes, not of its
   terms, and stay.

49. **A run whose terms are a chain is read as the lean lexer reads a number: each term in turn**: the run was a loop
   over a set of terms, each tested at each byte against those at the byte before (`now`, `last`). Where one term
   holds at its first byte (or, none there, at the byte after), every term after the first follows given terms (none
   may follow any), the terms that may follow each start at bytes apart, and none follows one after it but itself,
   the run is written as the chain it is (`straight_run`): a term's run of its class jumped once (`class_end`), where
   its bytes are all of the class and none after the run goes on with it, else a byte read (`q += 1`); then the term
   its next byte starts, tested as that term reads the term before (`\0lastK` decided), in an `if` and `else if`, or
   none, and the run ends there (`last = 1 << K`). A term the facts decide follows with no test. Each term's notes are
   its own (`term_notes`): a note of a class its bytes are all of is set, one they are none of is gone, the others
   are tested. So Kotlin's decimal number is its digits, then a `.` and digits, an `e`, a sign and digits, and an
   `f`, each where its byte comes; a hex number is its `0`, its `x` and its digits.
   - A union of which one side alone agrees with the facts gathered is that side's facts (`facts_of`): `e_at`'s
     `next(digit) | next(sign) & next(digit, 2)` after its sign is a digit after the sign. So a `.` after the
     exponent's sign (term 2 after term 5, step 48) follows no term, and the terms are a chain.
   - A test build checks the run's end against the rule (`run_last`), its terms against the counts, and its fills
     against their masks, as before.

50. **A term two terms lead to is read once, as the lean lexer calls `exponent` from two places**: a straight-line run
   (step 49) wrote a term after each term it may follow, so Kotlin's exponent, its sign and its digits were written
   twice, after the digits and after the fraction. Each term now names itself the run's end where it is read
   (`last = 1 << K`), and the terms after it are `if`s. Where one of those, through terms that each always follow
   (the fraction's `.`, then its digits), reaches a term the others follow as they follow it, it is read in its `if`
   and the others once after it (`Chain::write`). A term read after either names the one before it as `last` holds
   it (`RUNTIME`).
   - The last of the terms after a byte is read with no test where the byte's own tests place the next byte among the
     tests' bytes (`Chain::arms`, `ways` at offset 1): an `e`'s lookahead is a digit, or a sign and a digit, so after
     the `e` a sign is tested, else the digits are read. The end at an `e` neither follows (`last = 1 << 4`) is gone.
   - The type after `as` or `is` (`as_run`) stops at a number's first byte, a digit or a `.` before one after no word
     byte, as the lean parser's `as_split` reads names, dots and angles. The four number kinds assume it
     (`in integer_literal as_run = empty`, and the others). A fill's value at a token's last byte is the kind's
     assumption where it states the fill's mask, and a test build checks it. So `as_run` and `as_dot` are false over
     a number's bytes, and the number run keeps no note for the `as` type.
   - A read of a mask at a row's first byte is the mask as the row's start and first bytes state it, where that
     reads less (`row_facts`, `given_at`): the `as` type's stop at a name's first byte has no digit's part.
   - `word_span` starts at a hex number's `0x` and digit too: the `e` of `0x1e` is a hex digit, and `0x1e+5` is
     `0x1e + 5`, as in lean. Step 45 had refused it.
   - The names of stage 1 in a string are left as they are (`prefixed`): a test build's message showed a mask's text,
     and its names became reads of the blocks, braces in a format string.
   - `tests::a_number_after_a_type_ends_it`; `0x1e+5` and `0x1E-0b1` in `tests::an_exponents_digits_start_no_number`.

   Kotlin's decimal number is now lean's `number`: its digits, a `.` and digits, then one exponent (an `e`, a sign or
   none, digits), then an `f`. What stays unlike it: one note, `number`'s own fill (`fill(num_start, ~w)`), cleared at
   the number's `.` and sign. A `number` that runs over them sends the escape of a letter past ASCII touching a number
   to a test over the file (`code_escape`), and the token loop then loses its form from the middle (0715). The
   generated tier 1 has 4 KB more product code than at step 49 (426 KB against 422 KB) and 1 KB fewer checks.

51. **A number's fill runs over its own `.` and sign, so the number run keeps no note**: `number`'s fill
   (`fill(num_start, ~w)`) stopped at a number's fraction `.` and exponent sign, so the number run noted where (step
   50's one note). It now runs over them: `fill(num_start, ~(w | e_sign | frac_dot))`, the number's own terms. Over a
   decimal number's bytes the fill then holds throughout, which each term's facts decide, and the run keeps no note
   (`seen` and `fills` are never set). The lexer from the middle (0715) is kept.
   - A fill the loop does not keep is read outside the regions where, at each region token's end, its stop holds
     (`shift_before`'s `stops`): of the stop's exact bytes, as before, or for a `~X`, where no way `X` may hold meets
     the bytes there. The new stop has no exact bytes, and without this the escape of a letter past ASCII touching a
     number went to a test over the file (`code_escape`), which the token loop from the middle has no form of.
   - An operator holds no number's bytes (`in punct number = empty`), as it holds none of `nb`: the new stop holds at
     an operator's byte, but the generator could not tell it at an operator pair's last byte. A test build checks it.
   - Tried and not kept: a stop of the bytes around a `.` and a sign (`prev`, `next`) is refused in the regions where
     not gated by `code`, and costs 14 KB; a stop of `nb`, of fills the loop does not keep, sends the escape over the
     file; a fill named apart from `number`, or one starting at `dot_at`, likewise.

   The generated tier 1 has 8 KB more product code than at step 50 (434 KB against 426 KB), mostly windows and
   their functions for the new stop over a token's bytes after its first, and 2 KB more checks.

52. **What a number's fill is over a decimal number is assumed, as at a hex number, so the stop costs no code**: step
   51's stop was read over each decimal number's bytes after its first by windows and their functions, 8 KB. The fill
   is now `fill(num_from, ~num_byte)`, with `num_byte = w | e_sign | frac_dot` and `num_from` the number's first
   digit (`num_start`), each read only by the fill.
   - A decimal number's bytes are all `num_byte` (`in integer_literal num_byte = ~empty`, and in `real_literal`),
     so the fill holds over an integer to its end (`fill_7 = true`, as at a hex number).
   - A real number from its `.` (`.5`) holds no `num_from` (`in real_literal num_from = empty`): its digits follow a
     `.`, a word byte or its exponent's sign. So the fill holds nowhere in one. Stated of `num_start`, which most of a
     number's masks read, it was taken into each of them and cost 14 KB.
   - A stop `~X` is known at a token's bytes where no way `X` may hold meets them (`known_over`), as `stops` reads it
     (step 51): a string prefix's `$` stops the fill, and its read is none, not a window over the token.
   - A test build checks each assumption.

   The generated tier 1's product code is as at step 50 (426.5 KB against 426.4 KB), with 1 KB more checks.

53. **A string's region closes over its template's `{`, so no token's end is assumed**: a string's or a tail's region
   closed at its template's `$` (`or t_dollar`), and the `{` after it was outside every region. The nest would have
   counted it as a brace of the template's code, so the grammar took it out of `code` (`t_brace`) and assumed it the
   last byte of the string's token (`assume … at ends t_brace`). An assumption at a token's end keeps the token loop
   from the one pass (`fused`), as Python's string reader's is.
   - The region now closes over the `{` (`or t_dollar bytes 2`, `or t2_dollar bytes 3`), as Python's reader closes
     at its interpolation's `{` (`or i_open`). The `{` is hidden, so the nest does not count it, and `code` is
     `~region`. `t_brace`, `t_lex` and the assumption are gone.
   - The records are the same: the `{` was the last byte of the string's token already, and the closer's piece
     (`interpolation_expression_start`, 2 or 3 bytes) is as it was.

   The generated tier 1's product code is 425.9 KB against 426.5 KB, with 5 KB fewer checks.

54. **Kotlin's strings are one string reader (`read string { … sigil dollar max 2 … }`)**: the grammar wrote its
   strings by hand: the masks before the regions (`esc0`, `bs`, `dq_close`, `t_dollar`, …), eight regions, about
   forty masks of their pieces, and two tokens in parts. Python's strings are one block (`read string`, decision
   0698). Kotlin's are now one too, of a reader with a sigil (`StringReader::sigil`, `sigil_reader` in bitlex's
   syntax):
   - `sigil D max 2`: a template opens at `D`s and its `{`, as many as before the quote (`$"…"`, `$$"…"`, decision
     0699); `name K = F .. J = W`, a template's name; `lead K`, a raw closer's quotes before its last three;
     `quote escape K else L`, a `\$` and a quote (decision 0636); `escape E` with no check, a byte that passes the
     next. With a sigil every string interpolates, and a triple reads no escape.
   - It makes what the grammar wrote, under the reader's names: `dq_c`, `dq3_c`, `i_open`, `i_open2` for
     `dq_close`, `rclose`, `t_dollar`, `t2_dollar`; the kinds `d1`, `d3`, `d1_2`, `d3_2` and their tails `td1`, …
     for `str`, `rstr`, `str2`, `rstr2`, `tail`, …; `o_t` and `f_t` the tails' unions. Its pieces' masks are as they
     were, with the name's bytes the grammar's masks (`name_first`, `name_byte`).
   - Its refusals stay the grammar's escapes, each with its why, over the reader's masks: the reader brings no
     language's words.
   - Its templates nest by the regions' nest (decision 0621), which the lanes of lexing from the middle read
     (decision 0715); a level (0698) would drop them. So a sigil's reader takes the regions' nest, or a level of its
     own.
   - Its kinds are regions as any other, not a reader's arms (`reader.rs`): a string is one record from its opener
     to its last closer, each tail extending it, and its pieces are tier 2's (`field_on`), as the lean lexer reads a
     string as one token and the lean parser's `string_literal` reads its pieces. Python's reader writes its pieces
     as records, as Python's lean lexer pushes them; Kotlin's records stay as they were.

   The generated tier 1's product code is 414.2 KB against 425.9 KB, its windows 12 KB fewer (the region kinds in
   another order, the openers' union shorter); its string rows and fields are as they were, renamed. Generated by
   the bless only.

55. **One token loop: the serial lexer is the loop from the middle run from the file's first byte**: tier 1 wrote the
   token loop twice, `lex_on` (the serial lexer, which `lex` runs) and `lex_range` (the same loop with its lanes'
   notes, for lexing from the middle, decision 0715). The lean lexer has one loop. `lex_on` is now `lex_range` from
   `Entry::START` to the file's end, then `finish` (`chunked::one_loop`), so a parse runs the loop that lexing from
   the middle runs.
   - A test build keeps the loop with its checks of the regions' walk (`lex_walked`, the old `lex_on`), and asserts
     that it writes the loop's records, extras and refusal.
   - The serial run kept the lanes' notes of the nest (`reads`), written only where a template or a brace opens or
     closes; step 56 takes them out.
   - Step 54's commit brought back tier 1 without tier 2 (`tier2.rs`, which names tier 1's fields and regions), so
     `kotlin_aot` did not compile at it. Tier 2 is here, the fields and regions renamed and the character's pieces'
     kinds renumbered (its region is now before the strings').

   The figures of product code at steps 47 to 54 were low by about 73 KB each: the measure took a test build's
   statement in `lex_on` to run on for some 2,500 lines, its braces miscounted. Their differences hold (step 54: 11.6 KB
   fewer, against 11.7). By a measure that reads Rust's strings, characters and labels: 499.6 KB at step 52, 499.2 at
   53, 487.7 at 54. With one loop, 421.1 KB: the loop is in the product once (`lex_range`, 86 KB), and the walked
   loop (154 KB) is a test build's.

56. **The lanes' notes of the nest are a const parameter**: `lex_range` takes `NOTE`, and its notes of what it read
   of the nest below its entry (`reads`: the bottom, a level's kind, the lowest and highest depth) are written only
   where it is set. The lanes set it (`chunk_ends`, `lanes_from`, the forced first token); the serial run, the entries
   (`serial_entries`) and pass 2 of `lex_chunked` do not, so the serial loop writes none (step 55 kept them).

57. **A string's closer is found from stop to stop, as the lean lexer's `string_end`**: a sigil's reader's string and
   tail (`d1`, `d3`, `d1_2`, `d3_2`, `td1`, …) found its closer as the first bit of a window of its closers' masks
   (`dq_c | i_open`, each built from the escapes' masks 64 bytes at a time). It is now `sclose`: from one stop byte
   (`"`, `\`, `$`, by `sstop`, 64 bytes at a time) to the next, the escapes' state kept over adjacent stops. A quote
   closes where the run of escaping backslashes before it is even (in a triple, the last three of a run of three or
   more, which no escape escapes); a sigil (two, at two sigils) before the template's `{` closes where it is not
   escaped and follows no escaped sigil. Those are the masks' answers: `bs` is a backslash not after an escaped
   sigil, and the window search started at the same byte with no escape carried in.
   - The bytes pass knows the byte `sclose` finds holds the region's closers (`found`, from the reader's regions in
     the grammar), so the tests at `c` are the bytes' alone, as at `first_bit`.
   - Tier 2's fields over a region that does not nest wrote its closers' mask over `s + opens ..= c - 1`, where it
     holds nowhere: they now clear it, and the closers' windows are gone with the search.
   - Product code: 421.7 KB, against 421.9 at step 56. The three escape checks over a string's body
     (`l_t107`, `l_t108`, `l_t112`) still read it in windows: they are the grammar's `escape` masks.

58. **Stage 1 makes only what the product reads, as the lean lexer's makes its block's masks**: the product's stage 1
   made 77 classes and 23 masks and kept their carries in `Stage1Run`, though it reads three of them. Only their
   stores were a test build's. A pass over the text (`interleave::stage1_live`) now keeps an assignment of `stage1`'s
   in the product only where something the product reads depends on it, through every assignment it feeds
   (one-line ones and those of a block's value, `X = { … };`):
   - The roots: the fields of `Stage1` a product line reads through a run (`s1.F`, `o.F`), not in a test build's
     statement, a comment or a function no product line calls; of the blocks' columns (`m`), those the product
     names (`S1_K`); and what stage 1's other lines read (its control).
   - Every other assignment, `Stage1Run`'s fields only they touch (in the struct and in `new`), `Stage1`'s unread
     fields and an uncalled function that reads one are a test build's.
   - Three of the four columns (`t118`, `t120`, `t203`) were read only by the test build's checks: their writes are
     the test build's now. The block row keeps its four slots.

   The product's stage 1 makes `word`, `high` and `name_byte` (the column the identifier's run reads, as the lean
   lexer's `word_end` reads `word`): 1.6 KB, against 66.7 KB. Product code: 360.5 KB, against 421.7 at step 57. Both
   builds compile (the bless's test build, and a check of `rerail-kotlin-aot` without `test-hooks`).

59. **A function no product code calls is a test build's**: `interleave::unread_fns_for_tests` marks each private
   function no product line names (outside test builds' statements and comments) a test build's, to a fixed point
   through the functions only such functions call. `pub` functions, those a macro names and `main` stay. The windows
   only the walked loop (`lex_walked`) and the test build's checks read are no product code now: 303.5 KB, against
   360.5 at step 58. Both builds compile.

60. **Tier 2 splits a sigil's string from stop to stop, as the lean parser's `string_literal`**: `split_0` and
   `resume_1` asked each of a string's twelve parts for its first byte after `at` (`ffirst`), and each ask built the
   part's field over 64 bytes (`field_on`), the body's windows with it. A sigil's string's parts start only where the
   piece before ends or at a stop byte (`"`, `\`, `$`), so a reader of a sigil's regions (`Reader::stops`) now walks
   `at`, then each stop to the closer (`sstop`), and tests each part's start at that byte (`fat`); the first byte a
   part starts at is the piece, the shortest at one byte, as before. Its closers' and templates' kinds are tests at the
   byte too.
   - `field_at` is each field's writes of `field_on` read at one byte (`at_form`): a write over `a..=b` covering it
     gives its bit there. Each field is written only into the form tier 2 asks of it: the parts' last bytes and the
     closer stay `field_on`'s (windows); the starts of a stop reader's parts are `field_at`'s alone.
   - The regions whose writes of a field are the same are one arm (`4 | 5 | 8 | 9`), in both forms.
   - The char literal's split (`split_2`) is no sigil's: it keeps the windows.

   Product code: 268.5 KB, against 303.5 at step 59 (`field_on` 10.6 KB and `field_at` 19.2, against `field_on`'s
   35.0; the windows 41.4 KB, against 72.7). The answers are the same, and both builds compile.

61. **A sigil's string's escapes are read in one walk from stop to stop, as the lean parser's `string_literal`**: the
   token loop tested each escape over a string's body (`a \`\$\` after a \`\$\` and backslashes`, `a template's name
   with a byte past ASCII`, `a run of five \`$\`s`; in a raw string, `a \`\$\` before a quote or a \`$\``) with a
   window scan of its own over `s + 1 .. c` (`l_t105`, `l_t107`, `l_t108`, `l_t112`). Where the string is a sigil's
   (`sclose`), `region_tests` now joins the whole-body escapes into one walk over the body's stop bytes (`sany`,
   from `sstop` to `sstop`):
   - An escape that holds only at a stop byte (its bytes at its own byte, of `bytes_at`, among `"`, `\`, `$`) is its
     test at the stop.
   - An escape that is a fill's bytes and a test (`fill(A, E) & X`), `A` holding only at stop bytes and `X` at none
     of `A`'s bytes, is a read of the fill at a stop where `A` holds: its bytes to before `E`, `X` tested at each.
     The template's name is that: from its `$` through its name's bytes, as the lean lexer's `name_end` reads it,
     a byte past ASCII not a letter's refusing.

   The four window functions and the name's fill window (`wf_14`) are no product code. Product code: 267.5 KB,
   against 268.5 at step 60: the walk's tests are each a few bytes' tests, where the windows were whole-mask
   functions shared with other reads. The answers are the same, and both builds compile.

62. **A mark's runs are one tree, each rest one function, as the lean parser's `as_split` reads the names and angles
   once**: tier 2 compiled each `before` run of a token mark (decision 0633) as a chain of its own, a function an
   element, so the four definitions of `as_split` and `is_split` (`as`, `as?`, `is`, `!is`), 18 runs each, re-read
   the same prefix (`as` name `.` … `>`) and the same trial-read patterns after it in 1,798 functions: 970 KB of
   tier 2's 1,417. `runs` now compiles a mark's runs of a kind (`before`, `unless before`) as one tree:
   - At a node, the runs whose next element is the same are one branch: a token's test, then the node of their
     rests from the next token; a run `(C)*`, its loop trying the node of their rests at each token where every
     depth is 0. Any run's holding is the node's (a loop's ends do not hang on what follows it, so trying the rests
     together at each token is trying each run).
   - A node's function (`nx_K`) is keyed by the runs from it on, over every mark: the same rest after `as` and
     after `!is` is one function.

   The marks' runs are 78 KB in 164 functions. Tier 2's product code: 351.4 KB, against 1,416.8 at step 61. The
   answers are the same, and both builds compile.

63. **A split's next line is read by the trial read itself, as the lean parser's `split_operand_reads`** (the user,
   2026-11-28: "implement the correct shape", in place of 0633's token patterns; how each executor reads the trial
   is Claude's approach, not the user's choice). 0633 and 0634 decided a split `as` or `is` type by token patterns
   that approximate the lean parser's trial read: masks over the next line (`as_kwn`, `as_kwi`, `nl_end`), keyword
   escapes, and refusals where a pattern could not tell. The grammar now says what the lean parser does:
   - A token mark's element `C reads R`: its token one of `C`'s, and from it rule `R` read as a trial, its tree
     dropped; a refusal in it is the element's failure, and the run goes on at the token `R` stopped at. The split's
     definitions (`as`, `as?`, `is`, `!is`) are each a call run (`(` or `{`) and two trial runs: `reads
     split_operand` then `;`, `}` or the end, or a token on a new line (`nl`, a mask mark: `lf & code`).
   - `split_operand` is the lean parser's `expr(prec::COMPARISON)` after a split: an operand, or a keyword taken as a
     name (`kw_name`), then the operators above comparison. `cmp_op`'s `>` takes it where the split holds
     (`as_open`, now a plain mask mark).
   - The program (`Words::trials`) names each trial's entry: a `TOKEN` of its own in the rule's words, then on past
     the rule's start's `TOKEN`. `merge_words` and `lay_out` keep it as a root and renumber it; the phases start
     there as at the program's start.

   Each executor reads the trial in its own run of its own machine:
   - The interpreter (`stream::run_in` from a `Trial`): a fresh run from the entry at the token, with the caller's
     flags, indent and depth; held where the rule returns at depth 0.
   - Tier 2 as Rust (`bitlex_rust`'s `trial_reads`): `reads_R(j)`, a fresh `P` at record `j` with a scratch writer
     and the caller's flags, depth, strings and `asks` (the lean parser's `stmt`); the stop is its `i`.
   - Tier 2 in Cranelift: the mark's code calls the rule's function at the trial's entry (an entry of that
     function), the state saved and given back after it, the statement's mark cleared for the trial. Its nodes lie
     past the table's end and are taken back with the state.
   - The Bitlex reference evaluator refuses a grammar with a trial read: it reads no rule.

   Tier 2's product code: 296.3 KB, against 351.4 at step 62 (141 pattern functions, against 252). Tier 1's: 263.5 KB,
   against 267.5 (three token marks fewer). The kotlin-parser library's tests pass (97, 13 ignored), each text read by
   the interpreter, Cranelift and the Rust the same as the lean parser reads it, and the product build compiles.

64. **A trial read is read in place and rewound, as the lean parser's `split_operand_reads`** (the user, 2026-11-28:
   "go ahead and do that", of moving the Rust's trial to lean's save-and-rewind form). Step 63's Rust made a parser
   of its own for each trial (`trial_at`), a writer of its own allocated each time. `trial` now saves the parser's
   state (its fields as `P::new` lists them; the writer's checkpoint; the lists' lengths; the pieces of the token's
   record, taken aside), sets it as a read starts at token `j` (the caller's flags, depth, strings and `asks` kept),
   reads the rule, then rewinds the writer (`Writer::rewind`, as the lean parser's `t.rewind`), truncates the lists
   and gives the state back. `reads_R(j)` is `self.trial(j, Self::R)`. The token marks' functions on a way to a trial
   take the parser `mut` (10 of them), and so do the marks' `h_` and `held`'s. Tier 2's product code: 297.1 KB,
   against 296.3 at step 63. The kotlin-parser library's tests pass (97, 13 ignored), and the product build
   compiles.

65. **A string is read in one arm, as the lean lexer's `string_end` reads one** (the user, 2026-11-28: "go ahead", of
   making one arm of the token loop's string rows). The walk's string kinds stay one for each of a string's quotes
   (one or three) and its sigils (one or two: `d1`, `d3`, `d1_2`, `d3_2`, and their tails), as decision 0699 made them,
   and the token loop kept a row for each, with an arm for each: eight arms that differ only in those, the template a
   close at a sigil opens, the closer's last byte, and which escapes hold. They are now two arms, the strings' and the
   tails', `7 | 8 | 9 | 10`, which read the string's `triple`, `two` and template kind (`tk`) from its row, as
   `sclose` reads them from its arguments:
   - The closer's last byte is told by `sclose`'s contract, as `string_end` tells it: at its stop a template's sigil
     (`template_at`, its `{` one or two bytes on) or the quote (a triple's last three): `c + 1 + two`, else `c + 2`
     in a triple, else `c`. A template's test is `template_at` too, in the arm and where a tail resumes.
   - The escapes at the string's stops are one walk (`sany`), each test once, those of only some kinds behind
     `triple`, `!triple` or `!two`, as `string_literal` tells each at its byte.

   The merge is the last pass (`sigil_arms`): the passes before it read each row's arm by its row (the middle's
   entries) and each `sclose`'s flags (its stops' closers). The test build's walk (`lex_walked`) keeps its arms, which
   write each kind's masks. The token loop's product code (`lex_range`): 48.1 KB, against 67.3; tier 1's: 250.4 KB,
   against 270.8 (the figure of step 63 counted only part of the file). The kotlin-parser library's tests pass (97, 13
   ignored), Python's, rr's and JSON's generated Rust is as it was, and the product build compiles.

66. **A token's start is never a pair's second, as the lean lexer reads from the token before's end** (the user,
   2026-11-28, of the row pick's test of `p_start`: "do these"). The token loop picked an operator's row by the
   `assume` of `p_start` at a start, whose right side still asked whether the byte is a pair's second
   (`prev(two_start) | prev(two_start_three, 2)`), in each of the six byte groups that may start one. At a start of
   the loop it never is: the token before read its pair whole, as the assumption's own words say. The right side is
   now `punct` but a real number's `.`. One start was a pair's second by the masks and not by the interpreter or
   the lean lexer: a `=` right after a block comment's `*/`, where the pairs read `/=` over the comment's last
   byte, so the Rust refused `a /* c */= 1`, which the interpreter and the lean parser read. `second` no longer
   counts a pair whose first byte is a block comment's last (`block_end`), so the assumption holds there too, and
   the test build's check of it holds. The test `a_start_after_a_pairs_first_byte` reads `-->`, `*/=` and `*/==`
   as the lean parser does. The token loop's product code: 47.6 KB, against 48.1; tier 1's: 249.8 KB, against
   250.4. The kotlin-parser library's tests pass (98, 13 ignored), and the product build compiles.

67. **The place a split decided is kept by the mark that decided it, as the lean parser's `kw_at`** (the user,
   2026-11-28, of the punctuation arm's `as` masks: "do these"; of the kept mark proposed for them: "I agree, please
   go ahead"). Tier 1 found the type after `as` or `is` by masks over its bytes (`as_kw`, `as_end`, `as_run`,
   `as_dot`, `as_lt`), so that `as_open` held at the next line's first token, which `cmp_op` and `generic_suffix`
   take. The token loop's punctuation arm and a name's row kept them per token. The lean parser decides at `as`
   (`as_split`) and keeps the place (`split_type`: `self.kw_at = at`), which its operator loop asks at the operand.
   - Bitlex: a token mark's element `E keeps M`: where the mark is taken, mark `M` (`mark M = empty`) holds at the
     token that element took, and at no other, until a mark keeps it again. Not at the mark's own token, before it,
     or in a run (the syntax refuses them). The reference evaluator refuses a grammar with one, as it does trial
     reads: the tree decides where its keeper is taken.
   - Program: `TokenElem::keeps` (its mark's order plus one; rir `keepsN`); `program::kept`, the marks kept, one a
     grammar (`Mem::Kept`, the record plus one). A grammar with one has no any-mark mask at `TOKEN`.
   - Interpreter: the records the elements that held keep (`token_mark_holds`'s `kept`), written where the mark is
     taken; the kept mark holds at its record. A trial's run starts with none.
   - Cranelift: a variable a pattern defines where its keeping element holds, so its value where the pattern holds
     is that path's (the last entry that held, as `patterns_hold`); written to `Mem::Kept` where the mark is taken.
     The kept mark: its `Live` bit (live at every token) and `Mem::Kept == Next`. A trial starts it at 0.
   - Tier 2 as Rust: the keeping element sets `keep_at` (`{ self.keep_at = j + 1; … }`), the keeper's `take_`
     `self.kept = self.keep_at`, and the kept mark's test is `self.kept == self.i + 1`; each of a keeper's patterns
     keeps (else the generator refuses it). The functions that set it take the parser `mut`; a trial saves both
     fields and starts them at 0.
   - The grammar: `as_split` and `is_split` ask lean's shape of the tokens: a dotted name with no line break before
     its dots, `<`, names and dots, `>`, then the next line's token (`with nl`), which they keep (`keeps as_open`).
     A run's marks are its every token's, so the head's run asks no line break before its names too: lean's reads
     `a.\nB<C>` as a split and this does not. `as_open` is `mark as_open = empty`. The `as` masks, `kw_start`, their
     assumptions and the escape of a blank, a comment or a `\r` after the `>` are gone: that escape sent the file to
     the lean parser because a mask over the bytes could not read past them, and `nl` does, so the six texts the
     tests refused for it are read as the lean parser reads them (`as_splits_are_the_lean_parsers`).

   Stage 1's blocks of masks are now a test build's alone in the product (`stage1_live`): the product reads none of
   them, so their columns' items (`Col`, `Stage1::col`, `S1_*`) are the test build's too. The token loop's product
   code: 39.1 KB, against 47.6; tier 1's: 229.2 KB, against 249.8; tier 2's: 307.0 KB, against 297.6 (the patterns' fuller shape and the kept
   mark). The kotlin-parser library's tests pass (98, 13 ignored), Python's, rr's and JSON's generated Rust is as it
   was, and the product build compiles.

68. **A kind's test with its hard keywords is one helper, as the lean parser's `is_ident_at`** (the user, 2026-11-28,
   of the comparison of the generated Rust with the lean code: "do all of these", the fifth item "The name-test
   helper and the smaller repeats"). Tier 2 wrote `self.kind_at(j) == t::SIMPLE_IDENTIFIER &&
   !(w::AS_1..=w::DO_26).contains(&self.word_at(j))` at each of its 159 tests of a name. A last pass over tier 2's
   text (`kind_helpers`, after the passes that read a test's text) writes each such test as `self.is_K_at(j)` or
   `self.is_K()`, and the two helpers once. Kotlin's tier 2: 299.6 KB, against 307.0; Python's 3.9 KB smaller; rr's
   one helper (46 bytes more); JSON's as it was.

   The figures of tier 1 from step 63 on counted the test build's fields that a struct's making names on one line
   (`#[cfg(feature = "test-hooks")] f: 0,`, 22 KB in `Stage1::new` and `Stage1Run::new`): tier 1's product code after
   step 67 is 207.8 KB, not 229.2. The token loop's figures did not count them.

   The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the four AOT crates' product
   builds compile.

69. **A decision's widest way is its `else`, and a test asked at two places is one predicate, as the lean parser's
   `starts_expression()`** (the user, 2026-11-28: "do all of these", the second item "Decisions that test only what
   tells ways apart, plus suffix factoring"). Two parts:
   - Where no way passing refuses (a choice with no empty way), the way of the most tests (words, kinds, and marks
     that are peeks, not questions) is the `else`, untested: its code refuses where its first tokens are not. Only
     where no other way's test may hold at its tokens (`apart`): there the test after it took the token before. A
     token every test refused before now goes in, and its code refuses it.
   - Tier 2's tests, each its top-level `||` parts: the set of parts that tests (and parenthesized tests inside them)
     share that saves the most bytes is one helper, in the place of its first part; again until none saves
     (`shared_tests`). A mark's test is held (`held`), so the parts' order is no answer's. A helper is named
     `starts_R` where each test that is it alone goes on to call rule `R`, else `ahead_N`. A test that reads a
     local stays.

   Kotlin's tier 2: 262.6 KB of product code, against 299.6; Python's 124.9 (139.0); rr's 67.4 (69.3). The
   expression's first test, 761 bytes written 11 times, is now a few calls.

   The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the four AOT crates' product
   builds compile.

70. **The moves every way that goes on ends with, once after the decision** (the same item: "plus suffix factoring").
   `common_tails`: an `if` chain's or a `match`'s arms that do not refuse, break or return, each keeping a move of
   its own, lose the moves they all end with, written once after the decision; `when_entry`'s `->`, body and
   statement end are now written once, as the lean parser's. Kotlin's tier 2: 261.6 KB (262.6); Python's 124.7
   (124.9); rr's 67.4. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

71. **A token pattern is one function, as the lean parser's `as_split`** (the user, 2026-11-28: "do all of these",
   the third item "Token patterns as single functions"). A mark's run was a function an element, each calling the
   next (106 `pat_*`), and its `before`s' tree a function a node (61 `nx_*`, 51 of one caller). Now:
   - A run is one function (`run_block`): a token's test returns where it fails (`if self.word_at(j) != w::AS_1
     { return false; }`), `j += 1` after it; a run `(C)*` a loop that tries the rest at each token in a block of its
     own that it leaves where the rest fails (`break 'rK`), the loop then taking one more token. `prev` is kept
     only where an `ending` reads it.
   - A tree is a function a root (`trie_block`): each branch but the last a block that it leaves where it fails,
     the next branch tried from the same token; a branch of one test `if X { return true; }`. A rest two branches
     reach (of one mark's tree or of two marks') is its own function (`trie_fns`, once every mark's tree is
     known), called as `X && self.nx_K(j + 1, j)`.
   Kotlin's 29 `pat_*` and 26 `nx_*`; tier 2 258.3 KB (261.6); Python's 124.1 (124.7); rr's as it was. The
   kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

72. **The rows' pick decides an assumed start's parts by the group's bytes, as the lean lexer's `match` on the first
   byte** (the same message, the fourth item "The token loop's row pick and number reading"). An assumed start
   (`assume … at starts p_start = punct & ~(…)`) was written whole at each group that may take it, its byte's class
   tested again inside a group of that class's bytes alone (Kotlin's ten groups of punctuation). In the pick, the
   assumption's parts that hold at none of the group's bytes are none, those that hold at all of them every byte
   (`fold_start`); a name stays a name, as the assumption writes it (a region opener's name expanded changes the
   arms' shapes the passes after read). Kotlin's tier 1: 205.3 KB (207.8); Python's 157.9 (163.2); rr's and
   JSON's as they were. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the
   product builds compile.

73. **A sigil's string is read by tier 2 from its bytes, as the lean parser's `string_literal`** (the same message,
   the first item "String parts written by sclose"). Tier 2 read a string's pieces through fields tier 1 wrote over
   the token (`field`, `field_at`: `field_on`, `field_at_on` and the `w_t*`, `af_*`, `d_*` and `cls_*` they reach,
   about 80 KB of tier 1), at each stop byte. Now a reader with a sigil (`Reader::stops`) is read in tier 2 as lean
   reads one: from stop to stop (`sstop`), a piece at each `$` (its run against the string's prefix: text, a
   template's name, its `{`), `\` (the byte after it text; `\$` before the quote the end, its text the piece `drop`
   takes) and quote (a triple's closer the last three of a run, the quotes before it `lead`s). Its bytes are the
   reader's masks' (`at_byte`, each one byte; the names' a class), its pieces' kinds its parts' and closers' as
   before. Tier 1 writes no field of it; `field_at`, its tier 2 reader `fat` and the generator's `at_form` are
   removed, no reader reading at a byte. Kotlin's tier 1: 130.4 KB (205.3); its tier 2 256.7 (258.3); Python's, rr's
   and JSON's as they were. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62);
   the product builds compile.

74. **A pick whose test is true after a test build's checks is its row** (the same message, the fourth item). An
   assumed start not proved left its pick `if { checks; true } { 18 } else { usize::MAX }`; now the checks are
   statements in the arm and its value the row, `{ checks; 18 }`, as lean's `match` arm is its token (`if_chain`).
   Kotlin's tier 1: 130.0 KB (130.4); Python's 157.7 (157.9); rr's and JSON's as they were. The kotlin-parser
   library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

75. **A level's end is one test, `at_semi_or_semi_close`, and a decision has no empty arm, as the lean parser's
   `if !self.ended() && self.starts_expression()`** (the user, 2026-11-28, of tier 2 "still twice lean's size":
   "address these"). The test of a level's end marks (`self.asks >> 3 & 1 != 0 && !self.marked && self.m_semi() ||
   !self.marked && self.m_semi_close()`) was written 41 times, under the shared tests' 100 bytes: a set of two parts
   or more is shared from 60 bytes, and one of marks alone (one or two) is named by them (`at_X_or_Y`, Python's
   `at_newline_or_dedent`). `if A {} else if B { … }` (B's arm the last) is `if !A && B { … }`, `if A {} else { … }`
   is `if !A { … }` (both test A, then B, as before), an empty `else` and a last `else if A {}` of tokens and marks
   alone are none (`empty_arms`). Kotlin's tier 2: 252.9 KB (256.7); Python's 123.2 (124.1); rr's as it was. The
   kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

76. **A string's walk is one function, its opener's and its tails', as the lean parser's one `string_literal`**
   (the same message). Step 73 wrote the walk twice, from the opener (`split_0`) and from a template's `}`
   (`resume_1`), the same but for the string's level: the opener's template opens it, a tail's closer ends it. Now
   both call `string_parts(i, k, triple, prefix, resumes)`, its three ends one `break 'string`, as lean's. Kotlin's
   tier 2: 249.0 KB (252.9); Python's, rr's and JSON's as they were. The kotlin-parser library's tests pass (98, 13
   ignored); the product builds compile.

77. **A mark's runs are one tree, its `tokens` run with its `before`s and its definitions together, as the lean
   parser's `as_split` reads `as`, `as?` and the type after them once** (the same message). A mark's `tokens` run
   was a function of its own (`pat_as_split_0`), beside the tree of its `before`s (`nx_6`), each definition its own
   pair: the type walk `a.b.C<T>` written five times for `as_split` and `is_split`. Now a `tokens` run with no token
   before it to test is a root of its definition's tree, and the definitions that are runs alone (no other test, no
   `unless`) one tree, by the token before their first: `h_as_split` is `self.nx_10(self.i, self.n)`, `as` then the
   type or `?` and the type, the walk one function both marks call. Kotlin's 13 `pat_*` (29); tier 2 238.1 KB
   (249.0); Python's 123.2 (its `m_stmt` run a tree's root); rr's and JSON's as they were. The kotlin-parser
   library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

78. **A test asked at a pattern's token is a helper of the token, `ahead_K(j)`, and a set of words one `matches!`,
   as the lean parser's `starts_expression` and its `matches!(t.kind, …)`** (the same message). The tokens an
   operand starts with were written in full at `j` in the trees (`nx_*`, about 900 bytes a time), the shared tests
   leaving out any test of a local. Now a test whose one local is `j` is shared too, its helper taking `j` (`&self`
   where every method it calls is, as the trees' functions are), and a `return` line's test is read as an `if`'s.
   The parts of a test that compare one word or kind are one `matches!` where the first is (`word_sets`). Kotlin's
   tier 2: 231.7 KB (238.1); Python's 123.2; rr's 67.2 (67.4). The kotlin-parser library's tests pass (98, 13
   ignored), Python's (32) and rr's (62); the product builds compile.

79. **A letter past ASCII is tested at its byte, as the lean lexer's `letter` decodes one** (the same message, of
   tier 1's `lex_range`). The escape "a byte above 0x7f outside a comment, not a name's letter" read `uni` (its
   UTF-8 byte patterns, `u_lead2`, `u_lead3`) as a window of 64 bytes where a byte past ASCII was: `d_uni`,
   `d_u_lead2`, `d_u_lead3` and their 30 classes `cls_u*`, about 13 KB. Now a gate of the bytes past ASCII before a
   mask of the bytes (or its complement) is a test at each byte the gate holds (`at_bits(a, p, |q| !at_uni(src, n,
   q))`), the mask's scalar form, which the string's checks read already; its window is not written. Kotlin's tier
   1: 116.7 KB (130.0); Python's, rr's and JSON's as they were. The kotlin-parser library's tests pass (98, 13
   ignored); the product builds compile.

80. **A match arm's guard is a test the passes read, and a level's questions are set as a value** (the same
   message). A guard (`_ if self.kind() == A || self.kind() == B => {`) is now a test slot, its parts of one kind one
   `matches!` and a shared test where one fits it. A level's questions that keep none of the caller's or set none,
   `self.asks = asks & 0x0 | 0x8;`, are written last as `self.asks = 0x8;` (`asks_values`; the passes before read the
   whole form). Kotlin's tier 2: 230.7 KB (231.7); Python's 122.4 (123.2); rr's 66.9 (67.2). The kotlin-parser
   library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

81. **Python's and rr's serial lexers are their token loop from the middle run from the first byte, as the lean
   lexers have one loop** ("um python and rr have lean parsers too...": each grammar's tiers against its own lean
   parser, `python_lean`'s `lex.rs` and `parse.rs`, `rr_syntax`'s `lean.rs`). Kotlin's `lex_on` was already
   `lex_range` from byte 0 (`one_loop`); Python's and rr's wrote the loop twice. Python's `lex_on(src, n)`, the
   form that reads its blocks' bytes, is now `lex_range` from byte 0 as Kotlin's, its old loop a test build's
   `lex_walked` checked against it. rr's `lex_on` calls `lex_range` (`lex_block` a block at a time) from block 0
   (`lean_one_loop`). Python's tier 1: 120.5 KB (157.7; lean `lex.rs` 28.4); rr's: 44.5 (51.9; `lean.rs`'s lexer
   14.3); Kotlin's as it was. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62);
   the product builds compile.

82. **A set of texts tested at a byte is a `matches!` of the bytes there, as the lean lexer's operator match** (the
   same message). A mask that is a set of texts (`pairs two_start = "**" "//" …`, a `text(T) | …` or the pair bytes
   `pair_byte_2a & next(pair_byte_2a)`) tested at one byte was each text's bytes compared one at a time, joined by
   `||`: Python's refusal "a triple's last byte starts a pair" was one test of 5.8 KB. Now it is, for each length,
   `(s + 3 <= n && matches!(&src[s..s + 3], b"**=" | b"//=" | …))` (`texts_at`, `texts_of` the set
   `texts_table` reads). Python's tier 1: 115.6 KB (120.5); Kotlin's 115.3 (116.7); rr's and JSON's as they were.
   The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

83. **A string's flags are its prefix's letters, as the lean lexer's `string` reads its prefix** (the same message).
   A reader with a prefix (`prefix pfx max 2 after word`, Python's) read each flag as its mask at the quote
   (`raw_q`, …), which in the form that reads its blocks' bytes is the prefix's every shape tested at the quote's
   bytes: one line of 7.2 KB. Now its flags are its letters, the token's bytes before its quote, each its class's
   flag: `src[s..q].iter().fold(0u8, |f, &c| f | u8::from(matches!(c, b'r' | b'R')) | …)`. A reader with no prefix
   reads its masks as before. Python's tier 1: 108.9 KB (115.6); Kotlin's, rr's and JSON's as they were. The
   kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

84. **A long test of the bytes is a function of the byte, named by its mask, as the lean lexer names a test it asks
   in more than one place** ("address Python's long token loop"). The token loop's tests of a byte are of each mask
   in place, down to its classes, so a mask asked at several rows was written out at each: Python's prefix shapes
   (`p1`, `p2`: one or two prefix letters not after a word, then a quote) at both quotes' rows, the letters' rows
   and a refusal. Now a test of 240 bytes or more is written once (`is_M(src, n, q)` where it is mask `M`'s
   definition, else `at_eK`) and called where it is read: `is_pw`, `is_p2`, `is_two_start_three`, `is_eq_end`, ….
   Not where the loop's rows are picked by their guards' bytes as text (`one_pick`, a grammar with no string reader:
   rr's). Python's tier 1: 106.6 KB (108.9); Kotlin's, rr's and JSON's as they were. The kotlin-parser library's
   tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

85. **An interpolation's end's refusals are written once, as the lean lexer's `interpolation` asks them where its
   code ends** (the same message). Each row of an end at a template's level 0 (its `}`, its spec's `:`, its
   conversion's `!`) wrote the end's refusals (an interpolation's `=`) and, but the conversion's, the code's since
   its `{` (an empty interpolation, a comment in it). Now the pick writes them once, `rd_end_bad` and `rd_code_bad`
   (closures of the end's byte), and each row asks them. Python's tier 1: 106.0 KB (106.6); its token loop
   (`lex_range`) 24.4 KB (25.0; 41.8 at step 81). Kotlin's, rr's and JSON's as they were. The kotlin-parser
   library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds compile.

86. **A block's masks read the bytes past it through one helper, and the rows' pick is the lean lexer's `match` of
   the first byte** ("do the 8 KB of block masks at the loop's head and Kotlin's tier 2"). The masks a block makes
   from its classes (`k_M`, `blk`) read a class's bytes past the block or before it each as its own test
   (`u64::from(base + 64 < n && matches!(src[base + 64], …)) << 63`, one a byte); now `bits_after(src, n, base, k,
   |c| …)` and `bits_before(src, base, k, |c| …)`, as the lean lexer's `shift_in`, written where a mask reads them
   (`EDGES`). And a last pass over the loop's picks (`picks_tidied`): in a chain of tests, one that is the negation
   of one before it is the chain's `else` (the `.` row's ellipsis after its not-an-ellipsis); and the arms of the
   same value one arm (`11 | 13`, the two quotes; `17 | 23`). Python's token loop (`lex_range`): 22.9 KB (24.4); its
   tier 1 105.0 KB (106.0). Kotlin's, rr's and JSON's as they were. The kotlin-parser library's tests pass (98, 13
   ignored), Python's (32) and rr's (62); the product builds compile.

87. **Tier 2 allows its lints once for the file, as the lean parser's file does** (the same message). Each
   look-ahead (`nx_K`, `pat_K`), test helper and helper `impl` carried its own `#[allow(unused_variables,
   unused_assignments, unused_mut, unused_parens, unused_labels)]`: 70 in Kotlin's tier 2, 4.9 KB. They are now one
   `#![allow(…)]` after the file's header, of the lints any of them allowed (`hoisted_allows`). Kotlin's tier 2:
   225.9 KB (230.7); Python's 121.8 (122.4); rr's 66.6 (66.9). The kotlin-parser library's tests pass (98, 13
   ignored), Python's (32) and rr's (62); the product builds compile, with no warning.

88. **A held mark's bracket is one scan, every mark's, as the lean parser's `type_args_end`** (the same message).
   Where a held mark's tokens are an opening token, the run of a bracket's tokens and its closing token, what follows
   the run can start only at that closing token where every depth is 0, where the run stops: the tree of the marks'
   runs (`trie_code`) calls the bracket's scan (`scan_fn`, `past_lt`, `past_lparen_1`), written once however many
   marks ask it, and tests what follows from the token after the close, as the peeks did already. `generic` and
   `gen_nav` share `past_lt`; each was its own loop (1.3 KB). The scan takes a depth's contents whole where its run
   does (`whole`), as the run's loop.
89. **A property's accessor is asked as the lean parser's `accessor_ahead`, once.** `acc` was three entries of the
   same four tests, after a line break, after a visibility word's line, and after an annotation on the line. The
   grammar asks it where a declaration's rest comes, after its modifiers and annotations (`declaration_rest`), as the
   lean parser's `declaration_ahead` asks `accessor_ahead` after it has read past them: one entry, with no test of
   what comes before the `get` or `set`. The kotlin-parser library's tests pass (98, 13 ignored), each against the
   lean parser's trees; Python's (32) and rr's (62); the product builds compile. Kotlin's tier 2: 221.9 KB (225.9).

90. **A run that nothing it takes follows is a scan to its end, as the lean parser's lookaheads read** (the same
   message). A held mark's run `(C)*` was a loop that tried what follows it at each of its tokens. Where no token
   `C` takes is one the next element takes (`disjoint`: its words are none of `C`'s, punctuation where `C` is a
   kind, or all among a `~(…)`'s), what follows can start only where the run stops: the run's tree writes a
   `while` to there, its depths counted (a closer whose depth is 0 is one the run takes, so it fails there), asks
   the `ending` of its last token once, then what follows. `as_split`'s path `a.b.C<D>` reads as the lean parser's
   `as_split` (`while . name`); `head_ctor`'s annotations before `constructor` as its
   `annotation_then_constructor`. `ann_expr`'s run stays a search: a name it takes may start what follows it.
91. **An accessor alone where its line ends is asked of any token after the line break, as the lean parser's
   `accessor_ahead` asks `next.nl`.** `acc`'s, and `ann_expr`'s `unless` of an annotated accessor, listed the 40
   tokens that may start a statement after the line break; the line break that ends the statement (`with semi`)
   already says the token goes on no line before it: `~";" with semi` (a `;` is the first test's). The
   kotlin-parser library's tests pass (98, 13 ignored), each against the lean parser's trees; Python's (32) and
   rr's (62); the product builds compile. Kotlin's tier 2: 218.9 KB (221.9).

92. **A mark is taken by one function of every mark's, as the lean parser goes on past what it decided** (the user:
   "do all of these", of the mark plumbing, the peeks' loops, `word_in` and the semicolon questions). Each mark had
   four functions: `m_M` (whether it holds, cached), `h_M` (its test), `take_M` and `mark_M`. A mark whose taking only
   passes it and the marks before it is now `self.mark(Self::m_M, order)`, one `mark` for all; another's taking is
   written in its `mark_M`; a test only its `m_M` asks is the closure `held` caches, and one that is a single call of
   a look-ahead is that call where `open_mark` asks it afresh (`marks_folded`, the file's last pass but the lints').
   Kotlin's 81 such functions are 27: 20 `m_M`, 5 `mark_M` and 2 `h_M`.
93. **The peeks' runs are scans where nothing they take follows them** (`run_block`, the `pat_K` functions), as the
   marks' tree's (step 90): one `scanned_run` writes both. The kotlin-parser library's tests pass (98, 13 ignored),
   Python's (32) and rr's (62); the product builds compile. Kotlin's tier 2: 213.3 KB (218.9).

94. **A piece's word is tier 1's word of its bytes, as the lean lexer finds a word once** (the same message). Tier 2
   found the word of a piece of a record it splits (`word_in`) by a `match` of each of its kind's keywords' bytes: in
   Kotlin's tier 2, 7.8 KB. It is now tier 1's `word_at` (the lean lexer's `word_code`, one hash into `WORDS`) and a
   test that the word is one of the piece's kind's (`matches!(word, w::COMMA_27..=w::AT_70)`), so that a piece of a
   string is never a keyword. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62);
   the product builds compile. Kotlin's tier 2: 206.9 KB (213.3); Python's 120.1 (121.5); rr's 64.2 (66.6).

95. **A gap question reads as the lean lexer's `asi` asks of the records around a line break** (the same message).
   Each place's test was `({ match self.back(here, 1) { Some((x, j)) => ((x && …)), None => false } })`, and each word
   of a place a test of its own (`(!x && code == w::A) || (!x && code == w::B) || …`). A place is now
   `self.back(here, 1).is_some_and(|(x, j)| …)` (`is_none_or` where the place's test is negated), a place's words one
   `matches!`, its comments' kinds another, a word negated `x || word != W`, and a comment since the token before at
   `x0 + i`. The kotlin-parser library's tests pass (98, 13 ignored), Python's (32) and rr's (62); the product builds
   compile. Kotlin's tier 2: 205.7 KB (206.9); its questions (`loses_`, `drops_`, `moves_`, `refuses_`) 6.3 KB (7.0).

What stays: tier 1 computes two marks into the token's code, as the lean lexer does: `head_ctor`'s line break (its
`nl`) and `real` (its real literal's kind, told by the term the run ended in since step 48). The lookahead of `as_split` and `is_split`
stays a function a state (`next_*`).

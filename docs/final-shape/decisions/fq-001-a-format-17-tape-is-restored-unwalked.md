# FQ-001: A format 17 tape is restored unwalked, for now

Status: built. Decided (2026-12-04), by the user: "please turn off the validation for now. We will need to design a
system which can guarantee security without paying such a cost, probably by applying tighter memory access bounds to
reads". Extends what 0463 did for 16z to format 17, the run's default (AD-010), until that design is made.

## Measured

On m3, a whole cold run of the corpus (xctrace): `validated::visit` was about 390 samples (1.6%), the walk 258 and its
SHA-256 of the source 77, under `kept_tape` → `TapeDoc::restore_tree`. Counted (a print per restore, removed): 6,146
documents found in the store and 3,071 parsed. Of the restores walked, 6,112 were tapes read back from the store
(`from_home`: no digest, no writer's record); 377 and 34 small ones were restored over another copy of their text or
had neither. Warm runs read every tape from the store, so they paid the same.

## What is checked

`validated::restorable`, for the restore (`restore_tree`) and the facts read off an image (`core::from_image`):

- **Nothing**, where this process wrote the tape from these very bytes (`written_as` carries the writer's record to a
  copy placed in a room) or the store found it by the SHA-256 of these very bytes (`keyed_by`, the wave's key in
  `build_in_wave_as`): the source's digest is the one in hand, not taken again.
- **The tape as a whole** for any other format 17 tape (`validated::admitted`): its grammar, its source's length, and
  its source's digest where it holds one. Its header and regions are checked where it is read in (`Head17::of`).
- **Every node** (`validated::visit`) for format 16. 16z is not walked (0463).

## What is given up

The walk checked each node: codes in the grammar, spans within the source and on UTF-8 boundaries, subtrees within
their parents, siblings in order. A format 17 tape wrong in those ways is no longer refused on restore; its reads
give wrong answers instead, or a Rust read's bounds check panics. Format 17's CLIF and device reads are not yet audited
against 0463's bounds. A tape read from bytes holds no digest of its source, so one restored over another text of
the same length is not refused; the store finds tapes by that digest.

## Open

The design the user asked for: memory safety from bounds applied where tapes are read, not a walk on restore.

## How it is checked

`a_format_17_tape_restores_unwalked_and_its_whole_tape_checks_hold` (tests_tape): a format 17 tape read from bytes
restores with no writer's record; another grammar or another source's length is refused.
`a_parse_and_its_placed_copy_restore_unwalked_over_their_own_source`: the writer's record. The walk's refusals are
shown on format 16 (the tests pin it).

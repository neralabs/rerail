# AD-007: Format 17 names a wide family's parent once a group; spans read in order

Status: decided (2026-12-01), by the user: "please do address the json side list issue", then, on the tapes agent's
steer and my plan for it, "go ahead with your plan ... we need to be really parsimonious with memory and to only
explore steep parts of the performance-per-byte space".

## Wide families (JSON's arrays)

A wide array's elements past the 254th each escaped their parent step and their place: two side entries of 8 bytes a
node (JSON: steps 1.37 and places 1.27 bytes a node). Now a node whose step or place would escape names an earlier node
of its group with the same parent (`STEP_SAME`):

- its step byte, 240 to 250: the node 1 to 11 before it, whose step is a step; its parent is that node's;
- its place byte, 240 to 254: that node's place and `b - 240`.

Direct steps and places are below 240 (at 240 and up they escape). A place or a parent read tests its own byte against
240 once; the rest is a cold path.

JSON's home: 32.06 MB against 37.0 (format 16: 24.4), +51% to +31%. Go's +47% to +43%; C's unchanged.

## A home's bytes held in the reader

`F17` called `Tape17::bytes` (not inlined across crates) on every read: in a span scan, 79 samples against the scan's
own 130. The reader holds the slice now. Format 17's in-order scan (`scan_spans`) went from 1.30–1.36 times format
16's (AD-005's M3 run) to 0.88–0.90 (this Mac, C and Python).

## The views read spans in order

`view_reads::Tape::spans(from, to, f)`: nodes' spans in order, each start from the one before (16 and 17; 16z's by
point reads), as `start` and `end` answer. A scan of a view's rows reads no checkpoint or group start a row. The lab's
`view_span_scan` reads through it: 10.8 to 2.3 ns a row (C; both formats).

The joins' own scans (`units`, the facts' views) are to read through it; they are not on this branch.

`f16::tests::format_17_groups_read_as_format_16` holds every read as before; its 2,500-child family takes the named
parents and places.

// A view's rows read in place (decisions 0353 steps 4c to 5, 0706 step 0, 0724 §9), written by hand once for every
// kernel that reads them: the join program's stages (`join_stages.uglykl`) and the join classes (`parts.uglykl`). Each
// takes the view's directory (`ViewDir`, reached by reference through the kernel's bound blocks, decision 0740) and
// the walk's scalars its own record holds: a stage's (`Stage::v_dir`, `r_view`, `v_set`, ...) or a class part's. A
// row is a view's row number (its documents' rows in the directory's order); `NONE` is none.
//
// Before it a kernel defines `CLIF_VIEW_SPACE` and includes the views' reads (`<ukl/reads/view.h>`) and the
// relation's (`<ukl/reads/relation.h>`).

#pragma once
#include <ukl/blocks.h>

#define VW_NONE 0xffffffffu
// `def_unit`'s slot (`views::UNIT_VIEW`, the last; `join_program::UNIT_VIEW`, held to it by `metal_join::UNIT_VIEW`).
#define VW_UNIT_VIEW 20u
// A walked axis's kind, in its set size's top two bits (`Stage::v_nset`, `metal_join::HAS_AXIS`): `has` (0), `inside`
// (1), `nearest` (2), every kind (3: containment, `within(n, a)`, whose walks read no kind).
#define VW_HAS_AXIS 30u

// The directory reference `r` names, through the kernel's bound blocks: none for 0.
UKL_INLINE UKL_GLOBAL const ViewDir* vw_dir(ViewBases JB, uint64_t r) { return (UKL_GLOBAL const ViewDir*)ukl_ref(JB, r); }

// A place relation where a program reads spans (Q216, `places::Places`): the `Loc` view's rows, then the places of
// the spans the batch made, a relation in its block (`tail` its block's base, `at` its descriptor's offset there).
// `rows`: the view's. The directory and the block are references (decision 0740), resolved through the bound blocks.
typedef struct {
    uint64_t dir;
    uint64_t tail;
    uint32_t at;
    uint32_t rows;
} PlacedDir;
UKL_STATIC_ASSERT(sizeof(PlacedDir) == 24, "PlacedDir: size");
// A kind with this bit is a placed relation's: `d` is its `PlacedDir`, the rest of the kind its view's.
#define VIEW_PLACED 256u

// A view's row `r`'s value in column `col` (decision 0353 step 4d): the document whose rows hold it (the
// directory's search written once, `clif_dir_doc_of_row`, the caller's `memo` tried first and set to it), then the
// view's read written once, over the document's entry, tape and view where they lie. `kind`: 1 + `device_chunk::VIEW_*`.
UKL_COLD int64_t vread_dir(ViewBases JB, uint32_t kind, UKL_GLOBAL const ViewDir* d, uint32_t r, uint32_t col, UKL_PRIVATE uint32_t* memo) {
    // A placed relation's (`VIEW_PLACED`): its view's rows, then its spans' relation. Resolved here, once, not at each
    // read's site: `vread` is inlined at a dozen, and with the two references resolved in each the M3 hung its GPU on
    // the kernel's shape (decision 0740, item 8).
    if ((kind & VIEW_PLACED) != 0u) {
        UKL_GLOBAL const PlacedDir* p = (UKL_GLOBAL const PlacedDir*)d;
        // The tail, one relation in its own block: no far base.
        if (r >= p->rows) return (int64_t)clif_rel_get((CLIF_BLOCK_SPACE const uint8_t*)ukl_ref(JB, p->tail), p->at, r - p->rows, col, 0ul);
        d = vw_dir(JB, p->dir);
        kind &= ~VIEW_PLACED;
    }
    UKL_GLOBAL const ViewRow* rows = view_rows(d);
    uint32_t k = kind - 1u;
    uint32_t lo = clif_dir_doc_of_row(view_block(d), d->at, k, r, *memo);
    *memo = lo;
    UKL_GLOBAL const ViewRow* e = &rows[lo];
    uint32_t i = r - e->rows[k];
    UKL_GLOBAL const uint32_t* v = e->view;
    UKL_GLOBAL const uint8_t* c = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* l = view_lines_base(JB, d, e);
    uint64_t la = e->lines;
    switch (k) {
        case 0u: return (int64_t)clif_view_node(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 1u: return (int64_t)clif_view_child(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 2u: return (int64_t)clif_view_field(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 3u: return (int64_t)clif_view_core(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 4u: return (int64_t)clif_view_line(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        // A token's `Loc` views (13 to 16, decision 0724 §3) read as a node's: a row is its position, its first rows
        // its own (`e->rows[k]`).
        case 5u: case 13u: return (int64_t)clif_view_loc_line(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 6u: case 14u: return (int64_t)clif_view_loc_end(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 7u: case 15u: return (int64_t)clif_view_loc_col(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 8u: case 16u: return (int64_t)clif_view_loc_docof(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 9u: return (int64_t)clif_view_tape(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 10u: return (int64_t)clif_view_depth(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 11u: return (int64_t)clif_view_order(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 12u: return (int64_t)clif_view_op(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 17u: return (int64_t)clif_view_doc(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 18u: return (int64_t)clif_view_visit(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        case 19u: return (int64_t)clif_view_text(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
        default: return (int64_t)clif_view_unit(c, e->entry, t, v, view_zcache(JB, d), l, la, view_codes(JB, d), i, col);
    }
}

// `kind`'s row `r` in column `col`: the view's read, or a placed relation's row (`vread_dir`'s).
UKL_COLD int64_t vread(ViewBases JB, uint32_t kind, UKL_GLOBAL const ViewDir* d, uint32_t r, uint32_t col, UKL_PRIVATE uint32_t* memo) {
    return vread_dir(JB, kind, d, r, col, memo);
}

// Node v's preorder key (`@rr_node_order`, `ARITH_NODE_ORDER`): its document by key in node view `d`
// (`clif_dir_doc_of_cell`), its numbered node (`clif_view_number`), its order there (`clif_view_order`'s key). False
// where the view numbers no node v, as the host's read has none.
UKL_INLINE bool vw_node_order(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t v, UKL_PRIVATE int64_t* out) {
    if (d == 0 || v < 0) return false;
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)v, VW_NONE);
    if (a == VW_NONE) return false;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)v));
    if (l == VW_NONE) return false;
    *out = (int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l, 1u);
    return true;
}

// Whether node v has a text node view `d` reads (`ARITH_NODE_TEXT` as a test reads it, `vw_node_span`'s): its
// document by its cell (a based cell's page, a keyed span's key: `clif_dir_doc_of_cell`, decision 0724 §9), a line's
// span there (`rr_node_text_any`'s), or its numbered node. None where the view holds no node v.
UKL_INLINE bool vw_node_has_text(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t v) {
    if (d == 0 || v < 0 || d->ndocs == 0u) return false;
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)v, VW_NONE);
    if (a == VW_NONE) return false;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t low = clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)v);
    if (clif_view_line_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != ~(uint64_t)0) return true;
    return clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != VW_NONE;
}

// A parent `key`'s children in view `d` (`view` 1 + its number: `child`, or `field` 3; `nr` the view's rows): its
// document by the directory's read of its cell (`clif_dir_doc_of_cell`; the batch's documents are in key order), its
// numbered node (`clif_view_number`), then its first child. The root's children are also the nodes under unnumbered
// ones (a narrowed projection): its probe walks its document's rows, which the caller's match tests.
UKL_INLINE void vw_by_parent(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t view, uint32_t nr, int64_t key, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi,
                             UKL_PRIVATE uint32_t* how) {
    *lo = 0u; *hi = 0u; *how = 0u;
    if (key < 0 || d->ndocs == 0u) return;
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (a == VW_NONE) return;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint64_t la = e->lines;
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key));
    if (l == VW_NONE) return;
    // `field` by its parent (`join_program::St::probe`): its fielded tape children's rows (`clif_view_field_first`,
    // walk 6); the root's, its document's rows, each tested (a node under an unnumbered one is the root's).
    if (view == 3u) {
        uint32_t f0 = e->rows[2];
        // The root's rows where a numbered node's parent is left out (`ViewDoc::parented` 0): its document's rows,
        // which the match tests. Else a field row's parent column is its tape parent's id, the root's only for its own
        // fielded tape children: walked as any parent's (a module-level scope bound as the parent scanned its
        // document's every field row for each binding).
        if (l == 0u && ((UKL_GLOBAL const ViewDoc*)(ch + e->entry))->parented == 0u) { *lo = f0; *hi = a + 1u < d->ndocs ? view_rows(d)[a + 1u].rows[2] : nr; return; }
        if ((int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l, 0u) != key) return;
        uint32_t f = clif_view_field_first(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
        if (f == VW_NONE) return;
        *lo = f0 + f; *hi = VW_NONE; *how = 6u;
        return;
    }
    uint32_t first = e->rows[1];
    // The root's children where a numbered node's parent is left out (`ViewDoc::parented` 0): its document's rows,
    // which the match tests; else its numbered tape children, as any parent's.
    if (l == 0u && ((UKL_GLOBAL const ViewDoc*)(ch + e->entry))->parented == 0u) { *lo = first; *hi = view_rows_end(d, e, 1u, nr); return; }
    // Its children's parent column is its id (`parent_known`): the key is checked here once, not at each child.
    if ((int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l, 0u) != key) return;
    uint32_t c = clif_view_child_first(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
    if (c == VW_NONE) return;
    *lo = first + c; *hi = VW_NONE; *how = 2u;
}

// Whether view `k` is a `Loc` view (`line`, `end_line`, `col`, `docof`): its rows the document's positions (a node, a
// token, a span), its id column 0.
UKL_INLINE bool loc_view(uint32_t k) { return k >= 5u && k <= 8u; }

// The column holding a row's own id in view `view` (1 + its number) probed by it (`vw_by_own`): a `field` row's is its
// child's (column 2); a `Loc` view's and `def_unit`'s, their first; the others' column 1.
UKL_INLINE uint32_t vw_own_col(uint32_t view) {
    uint32_t k = view - 1u;
    return loc_view(k) || k == VW_UNIT_VIEW ? 0u : (k == 2u ? 2u : 1u);
}

// The `node`, `child` or `def_unit` view probed by its id `key` (`Stage::v_parent` 2, `join_program::St::by_own`): the
// id's document and numbered node (`clif_view_number`), its id checked (as a parent's, `vw_by_parent`), and its one row
// there; none where no node has the id (a `child` row: the root has none). A `Loc` view's (`docof`'s): the id's
// position (`clif_view_loc_number`), within the document's rows, its id read back. The other keys are the caller's to
// check.
UKL_INLINE void vw_by_own(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t view, int64_t key, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi) {
    *lo = 0u; *hi = 0u;
    uint32_t k = view - 1u;
    if (key < 0 || d->ndocs == 0u) return;
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (a == VW_NONE) return;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint64_t la = e->lines;
    if (loc_view(k)) {
        uint32_t p = clif_view_loc_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key));
        uint32_t past = a + 1u < d->ndocs ? view_rows(d)[a + 1u].rows[k] : d->ends[k];
        if (p == VW_NONE || p >= past - e->rows[k] || (int64_t)clif_view_loc_line(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), p, 0u) != key) return;
        *lo = e->rows[k] + p;
        *hi = *lo + 1u;
        return;
    }
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key));
    if (l == VW_NONE) return;
    if ((int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l, 0u) != key || (k == 1u && l == 0u)) return;
    // A `field` row by its child: the child's one field row, where it is under a field (`clif_view_field_row`).
    if (k == 2u) {
        uint32_t f = clif_view_field_row(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
        if (f == VW_NONE) return;
        *lo = e->rows[2] + f;
        *hi = *lo + 1u;
        return;
    }
    // A `child` row's node is its number past the root's; a `node` or `def_unit` row's, its number.
    *lo = e->rows[k] + (k == 1u ? l - 1u : l);
    *hi = *lo + 1u;
}

// `field` by its parent (walk 6): field row `r`'s next fielded tape sibling's row, or `VW_NONE`
// (`clif_view_field_next`).
UKL_INLINE uint32_t vw_field_next(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t r) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, 2u, r, VW_NONE)];
    uint32_t n = clif_view_field_next(view_block(d), e->entry, view_tape(JB, d, e), e->view, view_zcache(JB, d), view_lines_base(JB, d, e), e->lines, view_codes(JB, d), r - e->rows[2]);
    return n == VW_NONE ? VW_NONE : e->rows[2] + n;
}

// The next sibling's row of `child` row `r`, or `VW_NONE`: its document as `vread` finds it, then the read.
UKL_INLINE uint32_t vw_child_next(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t r) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, 1u, r, VW_NONE)];
    uint32_t n = clif_view_child_next(view_block(d), e->entry, view_tape(JB, d, e), e->view, view_zcache(JB, d), view_lines_base(JB, d, e), e->lines, view_codes(JB, d), r - e->rows[1]);
    return n == VW_NONE ? VW_NONE : e->rows[1] + n;
}

// `has` probed off the tape (decision 0353 step 5), with no rows or index of its own: a candidate is a node's row in
// the `node` view `d` (its document's first row there and its number). Probed by its node (`has` 1), its rows are the
// node's numbered ancestors, by a climb (`clif_view_up`), where the node is in the set; by its ancestor (2), the
// numbered nodes of its subtree (`clif_view_end`), those in the set (`vw_has_admits`). As the host's
// `Within::containers_on` and `contained_on`. Its set: `set`, its kind atoms ascending, and `nset`, their count with
// its axis in the top bits (`VW_HAS_AXIS`).

UKL_INLINE uint32_t vw_has_axis(uint32_t nset) { return nset >> VW_HAS_AXIS; }

// Whether node row `q`'s kind atom is in the set, by bisection; every node where the set is every kind.
UKL_INLINE bool vw_has_member(ViewBases JB, UKL_GLOBAL const ViewDir* d, CLIF_BLOCK_SPACE const int64_t* set, uint32_t nset, uint32_t q) {
    if (vw_has_axis(nset) == 3u) return true;
    uint32_t memo = VW_NONE;
    int64_t k = vread(JB, 1u, d, q, 2u, &memo);
    uint32_t n = nset & ((1u << VW_HAS_AXIS) - 1u);
    uint32_t lo = 0u, hi = n;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        if (set[m] < k) lo = m + 1u; else hi = m;
    }
    return lo < n && set[lo] == k;
}

// Whether a walk's candidate `r` is a row of the axis: of a climb (`has` 1), `inside`'s where it is in the set (the
// others' are theirs by the probe); of a subtree (2), `has`'s where it is in the set.
UKL_INLINE bool vw_has_admits(ViewBases JB, UKL_GLOBAL const ViewDir* d, CLIF_BLOCK_SPACE const int64_t* set, uint32_t nset, uint32_t has, uint32_t r) {
    uint32_t a = vw_has_axis(nset);
    return (has == 1u && a == 1u) || (has == 2u && a == 0u) ? vw_has_member(JB, d, set, nset, r) : true;
}

// The candidates of node `key`: its document by the directory's read of its cell (`clif_dir_doc_of_cell`), its
// number, then its walk. With `both`, the other column bound to `other` (the ancestor of a climb).
UKL_INLINE void vw_by_has(ViewBases JB, UKL_GLOBAL const ViewDir* d, CLIF_BLOCK_SPACE const int64_t* set, uint32_t nset, uint32_t has, int64_t key, bool both,
                          int64_t other, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi, UKL_PRIVATE uint32_t* how) {
    *lo = 0u; *hi = 0u; *how = 0u;
    if (key < 0 || d->ndocs == 0u) return;
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (a == VW_NONE) return;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint64_t la = e->lines;
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key));
    if (l == VW_NONE) return;
    uint32_t first = e->rows[0];
    uint32_t axis = vw_has_axis(nset);
    if (has == 1u) {
        // `has`: the node in the set, every ancestor; `nearest`: the first ancestor in the set, alone.
        if (axis == 0u && !vw_has_member(JB, d, set, nset, first + l)) return;
        // The ancestor bound too, every ancestor admitted (not `nearest`'s first in the set): whether it contains the
        // node is one comparison in the document's numbering (preorder), not a climb (`within(n, b)`, both bound;
        // `join_program::St::probe`'s). Its one row, which the caller's match checks as a climb's.
        if (both && axis != 2u) {
            if (other < 0 || clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)other, a) != a) return;
            uint32_t m = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)other));
            if (m == VW_NONE || m >= l || l >= clif_view_end(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), m)) return;
            *lo = first + m; *hi = *lo + 1u;
            return;
        }
        uint32_t u = clif_view_up(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
        if (axis == 2u) {
            while (u != VW_NONE && !vw_has_member(JB, d, set, nset, first + u)) u = clif_view_up(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), u);
            if (u == VW_NONE) return;
            *lo = first + u; *hi = *lo + 1u;
            return;
        }
        if (u == VW_NONE) return;
        *lo = first + u; *hi = VW_NONE; *how = 3u;
        return;
    }
    // `inside` and `nearest`: the ancestor in the set; `nearest`'s subtree less what lies below a nearer member (4).
    if ((axis == 1u || axis == 2u) && !vw_has_member(JB, d, set, nset, first + l)) return;
    *lo = first + l + 1u;
    *hi = first + clif_view_end(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
    *how = axis == 2u ? 4u : 0u;
}

// The row past node row `q`'s subtree: `nearest`'s walk of a subtree steps past a nearer member's.
UKL_INLINE uint32_t vw_has_skip(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t q) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, 0u, q, VW_NONE)];
    return e->rows[0] + clif_view_end(view_block(d), e->entry, view_tape(JB, d, e), e->view, view_zcache(JB, d), view_lines_base(JB, d, e), e->lines, view_codes(JB, d), q - e->rows[0]);
}

// The next numbered ancestor's row of node row `q`, or `VW_NONE`: its document as `vread` finds it, then the climb.
UKL_INLINE uint32_t vw_has_up(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t q) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, 0u, q, VW_NONE)];
    uint32_t u = clif_view_up(view_block(d), e->entry, view_tape(JB, d, e), e->view, view_zcache(JB, d), view_lines_base(JB, d, e), e->lines, view_codes(JB, d), q - e->rows[0]);
    return u == VW_NONE ? VW_NONE : e->rows[0] + u;
}

// `def_unit` probed by its unit `key` (`Stage::v_parent` 4, `join_program::St::by_unit`), with no index of the view: the
// unit's nodes, walked on the tape from its root's next while below its root's end (how 8), each step from the
// candidate and the unit alone (`vw_unit_next`), the walk's root's own children left out; their key is theirs by the
// walk. As the host's probe by a unit (`units::each_of_unit`). Unit -1, the roots', is the caller's: every row.
UKL_INLINE void vw_by_unit(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t key, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi, UKL_PRIVATE uint32_t* how) {
    *lo = 0u; *hi = 0u; *how = 0u;
    if (key < 0 || d->ndocs == 0u) return;
    // The unit's root by its cell: its document by its page, its tape position (decision 0724 §9), as `vw_node_order`.
    uint32_t a = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (a == VW_NONE) return;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[a];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint64_t la = e->lines;
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key));
    if (l == VW_NONE || (int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l, 0u) != key) return;
    uint32_t root = clif_view_unit_root(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), l);
    if (root == VW_NONE) return;
    uint32_t first = e->rows[VW_UNIT_VIEW];
    *lo = first + root + 1u;
    *hi = first + clif_view_end(ch, e->entry, t, e->view, view_zcache(JB, d), ls, la, view_codes(JB, d), root);
    *how = 8u;
}

// Where `def_unit` row `q`'s parent is a wrapper rooting a unit, whether that unit is `key`'s (the walk's root's own
// children, left out) (`units::unit_skipped`); `found` set where it is a wrapper's at all.
UKL_INLINE bool vw_unit_wrapped_is(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t q, int64_t key, UKL_PRIVATE bool* found) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, VW_UNIT_VIEW, q, VW_NONE)];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t w = clif_view_unit_wrapped(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), q - e->rows[VW_UNIT_VIEW]);
    *found = w != VW_NONE;
    return w != VW_NONE && (int64_t)clif_view_order(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), w, 0u) == key;
}

// The next candidate's row of unit `key`'s walk after `def_unit` row `q` (`units::unit_next`): into `q`'s subtree
// where `q` is one of the walk's root's own children, past it where one of a nested wrapper's, else the step
// (`clif_view_unit_step`: past a nested unit, into a wrapper's own children).
UKL_INLINE uint32_t vw_unit_next(ViewBases JB, UKL_GLOBAL const ViewDir* d, uint32_t q, int64_t key) {
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[clif_dir_doc_of_row(view_block(d), d->at, VW_UNIT_VIEW, q, VW_NONE)];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t first = e->rows[VW_UNIT_VIEW], l = q - first;
    bool wrapped = false;
    bool own = vw_unit_wrapped_is(JB, d, q, key, &wrapped);
    if (wrapped) return own ? q + 1u : first + clif_view_end(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
    return first + clif_view_unit_step(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
}

// The `node` view's rows by kind (`Stage::v_parent` 3, `metal_join::Batch::by_kind`, `rerail_reads::views::KindTable`),
// in the directory's block: its kinds, ascending, each kind's candidates `vstart[k]..vstart[k + 1]`, and the segments
// they lie in (each a run of one batch's list, `KindRows`: its first candidate, its batch's first document of the
// directory, its first entry), ascending by first candidate (decision 0706 step 0).
typedef struct { uint32_t nkinds; uint32_t nsegs; uint32_t kinds; uint32_t vstart; uint32_t segs; } KindTable;
typedef struct { uint32_t v; uint32_t doc_base; uint32_t at; } KindSeg;

// Kind `key`'s candidates in table `t` of node view `d`: none for a kind the directory has no node of.
UKL_INLINE void vw_by_kind(UKL_GLOBAL const ViewDir* d, UKL_GLOBAL const KindTable* t, int64_t key, UKL_PRIVATE uint32_t* lo, UKL_PRIVATE uint32_t* hi) {
    *lo = 0u; *hi = 0u;
    UKL_GLOBAL const uint8_t* c = view_block(d);
    UKL_GLOBAL const int64_t* kinds = (UKL_GLOBAL const int64_t*)(c + t->kinds);
    uint32_t a = 0u, b = t->nkinds;
    while (a < b) { uint32_t m = (a + b) >> 1; if (kinds[m] < key) a = m + 1u; else b = m; }
    if (a >= t->nkinds || kinds[a] != key) return;
    UKL_GLOBAL const uint32_t* vstart = (UKL_GLOBAL const uint32_t*)(c + t->vstart);
    *lo = vstart[a]; *hi = vstart[a + 1u];
}

// Candidate `q` of a walk by kind: its node's row, its segment's entry `q - v` (its batch's `node` row).
UKL_INLINE uint32_t vw_kind_row(UKL_GLOBAL const ViewDir* d, UKL_GLOBAL const KindTable* t, uint32_t q) {
    UKL_GLOBAL const uint8_t* c = view_block(d);
    UKL_GLOBAL const KindSeg* segs = (UKL_GLOBAL const KindSeg*)(c + t->segs);
    uint32_t a = 0u, b = t->nsegs;
    while (b - a > 1u) { uint32_t m = (a + b) >> 1; if (segs[m].v <= q) a = m; else b = m; }
    UKL_GLOBAL const uint32_t* at = (UKL_GLOBAL const uint32_t*)(c + segs[a].at) + (q - segs[a].v);
    return view_rows(d)[segs[a].doc_base].rows[0] + at[0];
}

// A node's text's bytes in node view `d`, where its document's source lies (decision 0287 §2): its document by the
// directory's search on its key (`clif_dir_doc_of_cell`), its numbered node (`clif_view_number`), its bytes' range in its
// own source (`clif_view_text_span`), read at the source's home (`view_source`). With `lines` (`rr_node_text_any`'s), a
// document's `source` span or a `src_line` span (decision 0353 row 7) is its line's bytes there (without, `none`: no
// row) (`clif_view_line_span`), its terminator's length read off the source's bytes where it has one
// (`clif_view_line_terminated`, `clif_lines_terminator_length`). A node the directory does not hold (another batch's,
// a comment span, a match's span, no node) sets `unheld`: the caller's work runs on the host. Its length in `len`;
// `0` and the length 0 where it has none.
UKL_INLINE UKL_GLOBAL const uint8_t* vw_node_span(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t key, bool lines, UKL_PRIVATE uint32_t* len, UKL_PRIVATE bool* unheld,
                                                  UKL_PRIVATE bool* none) {
    *len = 0u;
    if (key < 0 || d == 0 || d->ndocs == 0u) { *unheld = true; return 0; }
    uint32_t m = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (m == VW_NONE) { *unheld = true; return 0; }
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[m];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t low = clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key);
    uint64_t line = clif_view_line_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low);
    // `rr_node_text_any`'s alone: the long-text twin (`rr_node_text`) has no row of a line, as the host's `long_text`.
    if (line != ~(uint64_t)0 && !lines) { *none = true; return 0; }
    if (line != ~(uint64_t)0) {
        uint32_t from = (uint32_t)(line >> 32), to = (uint32_t)line;
        if (clif_view_line_terminated(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != 0u) {
            to -= clif_lines_terminator_length(view_home(JB, d, e->homes[2], 0), e->source, to - 1u);
        }
        *len = to >= from ? to - from : 0u;
        return view_source(JB, d, e) + from;
    }
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low);
    if (l == VW_NONE) { *unheld = true; return 0; }
    uint64_t span = clif_view_text_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
    uint32_t from = (uint32_t)(span >> 32), to = (uint32_t)span;
    *len = to >= from ? to - from : 0u;
    return view_source(JB, d, e) + from;
}

// `views::KIND_NAME`, `KIND_VARIABLE`, `KIND_UNHELD` (`view_kind_flags`' answers; `metal_join`'s asserts hold them).
#define KIND_NAME 64u
#define KIND_VARIABLE 128u
#define KIND_UNHELD 0x10000u

// Node `key`'s text as `@rr_node_name` reads it (`TEXTFN_NODE_NAME`, `join_program::node_name_txt`): as
// `vw_node_span`'s, with its kind's flags (`clif_view_kind_flags`): `whole` for a `KIND_VARIABLE` kind's; `none` (no row)
// for a line's span or a kind of no name; `unheld` (the host's) for a node the directory does not hold or whose kind's
// flags its entry has none of.
UKL_INLINE UKL_GLOBAL const uint8_t* vw_node_name_span(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t key, UKL_PRIVATE uint32_t* len, UKL_PRIVATE bool* whole,
                                                       UKL_PRIVATE bool* unheld, UKL_PRIVATE bool* none) {
    *len = 0u;
    if (key < 0 || d == 0 || d->ndocs == 0u) { *unheld = true; return 0; }
    uint32_t m = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (m == VW_NONE) { *unheld = true; return 0; }
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[m];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t low = clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key);
    if (clif_view_line_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != ~(uint64_t)0) { *none = true; return 0; }
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low);
    if (l == VW_NONE) { *unheld = true; return 0; }
    uint32_t f = clif_view_kind_flags(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
    if (f == KIND_UNHELD) { *unheld = true; return 0; }
    if ((f & (KIND_NAME | KIND_VARIABLE)) == 0u) { *none = true; return 0; }
    *whole = (f & KIND_VARIABLE) != 0u;
    uint64_t span = clif_view_text_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
    uint32_t from = (uint32_t)(span >> 32), to = (uint32_t)span;
    *len = to >= from ? to - from : 0u;
    return view_source(JB, d, e) + from;
}

// `views::OP_UNHELD`, `VALUE_UNHELD` (`view_op_at`'s and `view_value`'s answers).
#define OP_UNHELD 0xfffffffeu
#define VALUE_UNHELD 0xfffffffeu

// Node `key`'s operator at place `i` as `@rr_node_op_at` reads it (`TEXTFN_NODE_OP_AT`, `join_program::node_op_txt`):
// its name's atom (`clif_view_op_at`'s), `VW_NONE` past its last (or at a place below 0), the host's ""; `none` (no row)
// for a line's span; `unheld` (the host's) for a node the directory does not hold or an entry with no flags or names.
UKL_INLINE uint32_t vw_node_op_atom(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t key, int64_t i, UKL_PRIVATE bool* unheld, UKL_PRIVATE bool* none) {
    if (key < 0 || d == 0 || d->ndocs == 0u) { *unheld = true; return VW_NONE; }
    uint32_t m = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (m == VW_NONE) { *unheld = true; return VW_NONE; }
    if (i < 0 || i > (int64_t)0xffffffffu) return VW_NONE;
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[m];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t low = clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key);
    if (clif_view_line_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != ~(uint64_t)0) { *none = true; return VW_NONE; }
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low);
    if (l == VW_NONE) { *unheld = true; return VW_NONE; }
    uint32_t atom = clif_view_op_at(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l, (uint32_t)i);
    if (atom == OP_UNHELD) { *unheld = true; return VW_NONE; }
    return atom;
}

// Node `key`'s value as `@rr_node_value` reads it (`TEXTFN_NODE_VALUE`, `join_program::node_value_txt`): its atom
// (`clif_view_value`); `none` (no row) for a line's span or a node with no value, as the host's none; `unheld` (the
// host's) for a node the directory does not hold or an entry with no values.
UKL_INLINE uint32_t vw_node_value_atom(ViewBases JB, UKL_GLOBAL const ViewDir* d, int64_t key, UKL_PRIVATE bool* unheld, UKL_PRIVATE bool* none) {
    if (key < 0 || d == 0 || d->ndocs == 0u) { *unheld = true; return VW_NONE; }
    uint32_t m = clif_dir_doc_of_cell(view_block(d), d->at, (uint64_t)key, VW_NONE);
    if (m == VW_NONE) { *unheld = true; return VW_NONE; }
    UKL_GLOBAL const ViewRow* e = &view_rows(d)[m];
    UKL_GLOBAL const uint8_t* ch = view_block(d);
    UKL_GLOBAL const uint8_t* t = view_tape(JB, d, e);
    UKL_GLOBAL const uint8_t* ls = view_lines_base(JB, d, e);
    uint32_t low = clif_dir_pos_of_cell(view_block(d), d->at, (uint64_t)key);
    if (clif_view_line_span(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low) != ~(uint64_t)0) { *none = true; return VW_NONE; }
    uint32_t l = clif_view_number(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), low);
    if (l == VW_NONE) { *unheld = true; return VW_NONE; }
    uint32_t atom = clif_view_value(ch, e->entry, t, e->view, view_zcache(JB, d), ls, e->lines, view_codes(JB, d), l);
    if (atom == VALUE_UNHELD) { *unheld = true; return VW_NONE; }
    if (atom == VW_NONE) { *none = true; return VW_NONE; }
    return atom;
}

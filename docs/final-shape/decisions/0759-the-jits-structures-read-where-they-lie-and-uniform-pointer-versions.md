# 0759: The JIT's structures read where they lie, and its functions' uniform-pointer versions

Status: accepted (2026-12-02).

After decision 0758, `label_parents` on the M3 at w8 was about 273 instructions a node in the JIT, against the AOT's
89. Two causes remained. The kernel copied a 136-byte view (`DocView`) from its buffer into each lane's frame, and
copied it again into an inlined function's parameter. And it passed the view's and the tape's addresses to
`clif_f16_get` and `tape_parent` as 64-bit lanes, so each read of a view field was an 8-lane gather. The AOT's Rust
reads the view in place (`aliasable`, `only_read`), and takes one load when the lanes share a row (`At::same`). An
experiment that forced every pointer argument uniform (correct only for one document a batch) gave 256 at w8 and 199
at w32: the target.

## A structure copied whole from a buffer is read where it lies (`ssa::Fb::aliasable`)

A frame variable is aliasable when:

- every write of it is a copy of the whole of it, from a kernel buffer's bytes or from another aliasable variable
  (never from a call's result);
- its address is otherwise only read through (a load's address, a copy's source, plus offsets) or passed to a call.

Such a copy writes no bytes: the variable's reads go to the copy's source (`alias_var`, `local_addr`). An inlined
call's structure parameter whose argument is such an address is read there too, unless the callee writes it
(`escaped`). A uniform version's unwritten structure parameter (below) is read where its argument points, as the
kernel's own are.

`build` then checks that no function writes a byte of the buffers read so (`unwritten`, through each call, by what
each value's address may be: `roots_of`). Where one may, or where an aliasable variable turns out to be copied from
other bytes (`NOT_ALIASED`), it builds the kernel again with no aliases.

## A function's version with its pointers uniform (`ssa::build`'s `uniform`)

Each function with a pointer or structure parameter in lanes gets a second version with those parameters uniform
(`Ssa::versions` names each version's original). A call whose pointers are uniform at the call calls the version. A
call whose pointers are in lanes tests whether every running lane's pointers equal the first running lane's
(`First`, `Eq`, the running mask, `Any`). Then it calls the version with the first lane's, else the general function.
`rs.rs` narrows only the tape's own functions, not the versions.

## Tests

- `tests::a_structure_copied_from_a_buffer_is_read_where_it_lies`: a 48-byte row copied from a read-only buffer,
  read directly, by value in an inlined function, and through a never-inlined one. With one row for every lane, one
  for each 16 lanes, and each lane's own of 8, it runs as interpreted at each width, with no copy and with a uniform
  version.
- `tests::a_structure_copied_from_a_buffer_the_kernel_writes_is_copied`: the same where the kernel writes the
  buffer. The row is copied, and the kernel runs as interpreted.

## Measured

`label_parents`, records / numbers / random, from `paths::the_label_parents_on_each_cpu_path`:

| | before (0758) | now |
|---|---|---|
| M3, instructions a node, w8 | 273 / 307 / 311 | 259 / 290 / 294 |
| M3, instructions a node, w32 | 238 / 257 / 351 | 208 / 224 / 312 |
| Zen 5, JIT w32, ns a node | 14.3 / 14.5 / 23.0 | 12.5 / 12.6 / 20.2 |

The AOT on the M3 is 89 / 111 / 95 instructions a node. Each half alone was neutral or worse: the aliases alone
gave 278 / 313 / 317 at w8, and the versions alone, while each version still copied the view per lane, 287 / 321 /
326. Together, at w32, they come within 5% of the forced-uniform experiment's 199 / 216 / 303.

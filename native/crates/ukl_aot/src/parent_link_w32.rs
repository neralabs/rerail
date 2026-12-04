//! `parent_link` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
struct Cx<'a> {
	l: &'a Launch,
	lid0: u32,
	fp: *mut u8,
	tg: *mut u8,
	argv: *const *const u8,
}

/// `parent_link`'s chunk of some lanes.
unsafe fn b0_parent_link_p(cx: Cx, k: R<8>) {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: bool;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: bool;
	let mut v51: R<16>;
	let mut v52: R<16>;
	let mut v53: R<16>;
	let mut v54: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: bool;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v62: R<8>;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v83: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: R<8>;
	let mut v91: u32;
	let mut v92: R<8>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v102: R<8>;
	let mut v103: R<8>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v6 = 4u64;
		v7 = 1u32;
		v8 = 2u32;
		v9 = 0u32;
		v10 = 7u32;
		v11 = 4294967295u32;
		v12 = 2147483648u32;
		v13 = (((v3 as u64)) as *const u32).read_unaligned();
		v14 = (v4 != 0);
		if v14 {
			v16 = (if (v9 as usize) < 3 { cx.l.group[(v9 as usize)] } else { 0 }) as u32;
			v17 = (v5 as u64);
			v18 = v17.wrapping_mul(v6);
			v19 = v4.wrapping_add(v18);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (v16 >= v20);
			if v21 {
				return;
			} else {
				v25 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
				v26 = v5.wrapping_add(v7);
				v27 = (v26 as u64);
				v28 = v27.wrapping_mul(v6);
				v29 = v4.wrapping_add(v28);
				v30 = (((v29 as u64)) as *const u32).read_unaligned();
				v31 = (v25 >= v30);
				if v31 {
					return;
				} else {
					v34 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
					v35 = v5.wrapping_add(v8);
					v36 = (v35 as u64);
					v37 = v36.wrapping_mul(v6);
					v38 = v4.wrapping_add(v37);
					v39 = (((v38 as u64)) as *const u32).read_unaligned();
					v40 = (v34 >= v39);
					if v40 {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v44, splat(v13 as u32));
	v46 = v45;
	v47 = and_r(v0, v46);
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		v51 = cat_w(v44, R([vdupq_n_u32(0); 8]));
		v52 = mul64(v51, splat64(v6 as u64));
		v53 = add64(splat64(v1 as u64), v52);
		v54 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v48, v44), 4);
		(v57, v58, v59) = (v48, splat(v9 as u32), v54);
		'l12: loop {
			'b17: {
				v60 = any(&v57);
				if v60 {
					'b18: {
						v75 = clt_r(v58, splat(v10 as u32));
						v76 = (words8(v75)[first(&v57)] != 0);
						if v76 {
							v79 = cne_r(v59, splat(v11 as u32));
							v80 = bsl_r(v57, v79, splat(if v76 { u32::MAX } else { 0 }));
							v83 = v80;
							break 'b18;
						} else {
							v83 = splat(if v76 { u32::MAX } else { 0 });
							break 'b18;
						}
					}
					v84 = and_r(v59, splat(v12 as u32));
					v85 = cne_r(v84, splat(v9 as u32));
					v86 = and_r(v83, v85);
					v87 = v86;
					v88 = and_r(v57, v87);
					v89 = any(&v88);
					if v89 {
						v91 = v12.wrapping_sub(v7);
						v92 = and_r(v59, splat(v91 as u32));
						v93 = cat_w(v92, R([vdupq_n_u32(0); 8]));
						v94 = mul64(v93, splat64(v6 as u64));
						v95 = add64(splat64(v1 as u64), v94);
						v96 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v88, v92), 4);
						v97 = bsl_r(v88, v96, v59);
						v98 = bic_r(v88, v47);
						v99 = any(&v98);
						if v99 {
							v102 = add_r(v58, splat(v7 as u32));
							v103 = bsl_r(v98, v102, v58);
							(v57, v58, v59) = (v98, v103, v97);
							continue 'l12;
						} else {
							v62 = v97;
							break 'b17;
						}
					} else {
						v62 = v59;
						break 'b17;
					}
				} else {
					v62 = v59;
					break 'b17;
				}
			}
			v63 = cne_r(v62, splat(v11 as u32));
			v64 = and_r(v62, splat(v12 as u32));
			v65 = cne_r(v64, splat(v9 as u32));
			v66 = and_r(v63, v65);
			v67 = add64(splat64(v2 as u64), v52);
			v68 = v66;
			v69 = bic_r(v48, v68);
			v70 = bsl_r(v69, v62, splat(v11 as u32));
			{ let i = words8(v44); stj_u32(v48, v70, |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v72 = and_r(v48, v68);
			v73 = any(&v72);
			if v73 {
				v106 = (v13 as u64);
				v107 = v106.wrapping_mul(v6);
				v108 = v2.wrapping_add(v107);
				v109 = add_r(v44, splat(v7 as u32));
				(((v108 as u64)) as *mut u32).write_unaligned((words8(v109)[last(&v72)] as u32));
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// `parent_link`'s chunk of every lane.
unsafe fn b0_parent_link_f(cx: Cx) {
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: bool;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: bool;
	let mut v50: R<16>;
	let mut v51: R<16>;
	let mut v52: R<16>;
	let mut v53: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v61: R<8>;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v82: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: R<8>;
	let mut v72: bool;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: R<8>;
	let mut v90: u32;
	let mut v91: R<8>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v101: R<8>;
	let mut v102: R<8>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 8]);
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v6 = 4u64;
		v7 = 1u32;
		v8 = 2u32;
		v9 = 0u32;
		v10 = 7u32;
		v11 = 4294967295u32;
		v12 = 2147483648u32;
		v13 = (((v3 as u64)) as *const u32).read_unaligned();
		v14 = (v4 != 0);
		if v14 {
			v16 = (if (v9 as usize) < 3 { cx.l.group[(v9 as usize)] } else { 0 }) as u32;
			v17 = (v5 as u64);
			v18 = v17.wrapping_mul(v6);
			v19 = v4.wrapping_add(v18);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (v16 >= v20);
			if v21 {
				return;
			} else {
				v25 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
				v26 = v5.wrapping_add(v7);
				v27 = (v26 as u64);
				v28 = v27.wrapping_mul(v6);
				v29 = v4.wrapping_add(v28);
				v30 = (((v29 as u64)) as *const u32).read_unaligned();
				v31 = (v25 >= v30);
				if v31 {
					return;
				} else {
					v34 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
					v35 = v5.wrapping_add(v8);
					v36 = (v35 as u64);
					v37 = v36.wrapping_mul(v6);
					v38 = v4.wrapping_add(v37);
					v39 = (((v38 as u64)) as *const u32).read_unaligned();
					v40 = (v34 >= v39);
					if v40 {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v44, splat(v13 as u32));
	v46 = v45;
	v47 = bic_r(v0, v46);
	v48 = any(&v47);
	if v48 {
		v50 = cat_w(v44, R([vdupq_n_u32(0); 8]));
		v51 = mul64(v50, splat64(v6 as u64));
		v52 = add64(splat64(v1 as u64), v51);
		v53 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v47, v44), 4);
		(v56, v57, v58) = (v47, splat(v9 as u32), v53);
		'l12: loop {
			'b17: {
				v59 = any(&v56);
				if v59 {
					'b18: {
						v74 = clt_r(v57, splat(v10 as u32));
						v75 = (words8(v74)[first(&v56)] != 0);
						if v75 {
							v78 = cne_r(v58, splat(v11 as u32));
							v79 = bsl_r(v56, v78, splat(if v75 { u32::MAX } else { 0 }));
							v82 = v79;
							break 'b18;
						} else {
							v82 = splat(if v75 { u32::MAX } else { 0 });
							break 'b18;
						}
					}
					v83 = and_r(v58, splat(v12 as u32));
					v84 = cne_r(v83, splat(v9 as u32));
					v85 = and_r(v82, v84);
					v86 = v85;
					v87 = and_r(v56, v86);
					v88 = any(&v87);
					if v88 {
						v90 = v12.wrapping_sub(v7);
						v91 = and_r(v58, splat(v90 as u32));
						v92 = cat_w(v91, R([vdupq_n_u32(0); 8]));
						v93 = mul64(v92, splat64(v6 as u64));
						v94 = add64(splat64(v1 as u64), v93);
						v95 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v87, v91), 4);
						v96 = bsl_r(v87, v95, v58);
						v97 = bic_r(v87, v46);
						v98 = any(&v97);
						if v98 {
							v101 = add_r(v57, splat(v7 as u32));
							v102 = bsl_r(v97, v101, v57);
							(v56, v57, v58) = (v97, v102, v96);
							continue 'l12;
						} else {
							v61 = v96;
							break 'b17;
						}
					} else {
						v61 = v58;
						break 'b17;
					}
				} else {
					v61 = v58;
					break 'b17;
				}
			}
			v62 = cne_r(v61, splat(v11 as u32));
			v63 = and_r(v61, splat(v12 as u32));
			v64 = cne_r(v63, splat(v9 as u32));
			v65 = and_r(v62, v64);
			v66 = add64(splat64(v2 as u64), v51);
			v67 = v65;
			v68 = bic_r(v47, v67);
			v69 = bsl_r(v68, v61, splat(v11 as u32));
			{ let i = words8(v44); stj_u32(v47, v69, |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v71 = and_r(v47, v67);
			v72 = any(&v71);
			if v72 {
				v105 = (v13 as u64);
				v106 = v105.wrapping_mul(v6);
				v107 = v2.wrapping_add(v106);
				v108 = add_r(v44, splat(v7 as u32));
				(((v107 as u64)) as *mut u32).write_unaligned((words8(v108)[last(&v71)] as u32));
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_link_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 4096;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_link_f(cx);
		} else {
			b0_parent_link_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

//! `slots_chain` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<4>) -> [u64; 8] {
	let x = words4(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 8] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 8]) -> R<4> {
	regs4(core::array::from_fn(|j| if j < 8 { a[j] as u32 } else { (a[j - 8] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<2>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<2>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<2>, b: u64) -> *const u8 {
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

/// `slots_chain`'s chunk of some lanes.
unsafe fn b0_slots_chain_p(cx: Cx, k: R<2>) {
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as u64);
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v5 = 4u64;
		v6 = 1u32;
		v7 = 2u32;
		v8 = 0u32;
		v9 = 8u64;
		v10 = 12u64;
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = v2.wrapping_add(v5);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		v14 = v2.wrapping_add(v9);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = v2.wrapping_add(v10);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = (v3 != 0);
		if v18 {
			v20 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
			v21 = (v4 as u64);
			v22 = v21.wrapping_mul(v5);
			v23 = v3.wrapping_add(v22);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (v20 >= v24);
			if v25 {
				return;
			} else {
				v29 = (if (v6 as usize) < 3 { cx.l.group[(v6 as usize)] } else { 0 }) as u32;
				v30 = v4.wrapping_add(v6);
				v31 = (v30 as u64);
				v32 = v31.wrapping_mul(v5);
				v33 = v3.wrapping_add(v32);
				v34 = (((v33 as u64)) as *const u32).read_unaligned();
				v35 = (v29 >= v34);
				if v35 {
					return;
				} else {
					v38 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
					v39 = v4.wrapping_add(v7);
					v40 = (v39 as u64);
					v41 = v40.wrapping_mul(v5);
					v42 = v3.wrapping_add(v41);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v38 >= v43);
					if v44 {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v49 = cge_r(v48, splat(v11 as u32));
	v50 = v49;
	v51 = and_r(v0, v50);
	v52 = bic_r(v0, v51);
	v53 = any(&v52);
	if v53 {
		'b14: {
			v55 = v13.wrapping_shr(v8 as u32);
			v56 = (v55 & v6);
			v57 = (v56 != v8);
			if v57 {
				v60 = v15.wrapping_add(v6);
				v61 = (v60 as u64);
				v62 = v61.wrapping_mul(v5);
				v63 = v1.wrapping_add(v62);
				v64 = (((v63 as u64)) as *const u32).read_unaligned();
				v67 = v64;
				break 'b14;
			} else {
				v67 = v8;
				break 'b14;
			}
		}
		'b17: {
			v68 = v8.wrapping_add(v67);
			v69 = v13.wrapping_shr(v6 as u32);
			v70 = (v69 & v6);
			v71 = (v70 != v8);
			if v71 {
				v73 = v17.wrapping_add(v6);
				v74 = (v73 as u64);
				v75 = v74.wrapping_mul(v5);
				v76 = v1.wrapping_add(v75);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v80 = v77;
				break 'b17;
			} else {
				v80 = v8;
				break 'b17;
			}
		}
		'b20: {
			v81 = v68.wrapping_add(v80);
			v82 = clt_r(v48, splat(v68 as u32));
			v83 = v82;
			v84 = and_r(v52, v83);
			v85 = bic_r(v52, v83);
			v86 = any(&v84);
			if v86 {
				v88 = (v15 as u64);
				v89 = v88.wrapping_mul(v5);
				v90 = v1.wrapping_add(v89);
				v91 = (((v90 as u64)) as *const u32).read_unaligned();
				v92 = sub_r(v48, splat(v8 as u32));
				v93 = add_r(splat(v91 as u32), v92);
				v94 = cat_w(v93, R([vdupq_n_u32(0); 2]));
				v95 = mul64(v94, splat64(v5 as u64));
				v96 = add64(splat64(v1 as u64), v95);
				{ let i = words2(v93); stj_u32(v84, splat(v8 as u32), |j| ((0u64.wrapping_add((v1 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v100 = any(&v85);
		if v100 {
			v102 = clt_r(v48, splat(v81 as u32));
			v103 = v102;
			v104 = and_r(v85, v103);
			v105 = any(&v104);
			if v105 {
				v108 = (v17 as u64);
				v109 = v108.wrapping_mul(v5);
				v110 = v1.wrapping_add(v109);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = sub_r(v48, splat(v68 as u32));
				v113 = add_r(splat(v111 as u32), v112);
				v114 = cat_w(v113, R([vdupq_n_u32(0); 2]));
				v115 = mul64(v114, splat64(v5 as u64));
				v116 = add64(splat64(v1 as u64), v115);
				{ let i = words2(v113); stj_u32(v104, splat(v8 as u32), |j| ((0u64.wrapping_add((v1 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `slots_chain`'s chunk of every lane.
unsafe fn b0_slots_chain_f(cx: Cx) {
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u32;
	let mut v7: u32;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: bool;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as u64);
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v5 = 4u64;
		v6 = 1u32;
		v7 = 2u32;
		v8 = 0u32;
		v9 = 8u64;
		v10 = 12u64;
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = v2.wrapping_add(v5);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		v14 = v2.wrapping_add(v9);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = v2.wrapping_add(v10);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = (v3 != 0);
		if v18 {
			v20 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
			v21 = (v4 as u64);
			v22 = v21.wrapping_mul(v5);
			v23 = v3.wrapping_add(v22);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (v20 >= v24);
			if v25 {
				return;
			} else {
				v29 = (if (v6 as usize) < 3 { cx.l.group[(v6 as usize)] } else { 0 }) as u32;
				v30 = v4.wrapping_add(v6);
				v31 = (v30 as u64);
				v32 = v31.wrapping_mul(v5);
				v33 = v3.wrapping_add(v32);
				v34 = (((v33 as u64)) as *const u32).read_unaligned();
				v35 = (v29 >= v34);
				if v35 {
					return;
				} else {
					v38 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
					v39 = v4.wrapping_add(v7);
					v40 = (v39 as u64);
					v41 = v40.wrapping_mul(v5);
					v42 = v3.wrapping_add(v41);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v38 >= v43);
					if v44 {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v49 = cge_r(v48, splat(v11 as u32));
	v50 = v49;
	v51 = bic_r(v0, v50);
	v52 = any(&v51);
	if v52 {
		'b14: {
			v54 = v13.wrapping_shr(v8 as u32);
			v55 = (v54 & v6);
			v56 = (v55 != v8);
			if v56 {
				v59 = v15.wrapping_add(v6);
				v60 = (v59 as u64);
				v61 = v60.wrapping_mul(v5);
				v62 = v1.wrapping_add(v61);
				v63 = (((v62 as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b14;
			} else {
				v66 = v8;
				break 'b14;
			}
		}
		'b17: {
			v67 = v8.wrapping_add(v66);
			v68 = v13.wrapping_shr(v6 as u32);
			v69 = (v68 & v6);
			v70 = (v69 != v8);
			if v70 {
				v72 = v17.wrapping_add(v6);
				v73 = (v72 as u64);
				v74 = v73.wrapping_mul(v5);
				v75 = v1.wrapping_add(v74);
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				v79 = v76;
				break 'b17;
			} else {
				v79 = v8;
				break 'b17;
			}
		}
		'b20: {
			v80 = v67.wrapping_add(v79);
			v81 = clt_r(v48, splat(v67 as u32));
			v82 = v81;
			v83 = and_r(v51, v82);
			v84 = bic_r(v51, v82);
			v85 = any(&v83);
			if v85 {
				v87 = (v15 as u64);
				v88 = v87.wrapping_mul(v5);
				v89 = v1.wrapping_add(v88);
				v90 = (((v89 as u64)) as *const u32).read_unaligned();
				v91 = sub_r(v48, splat(v8 as u32));
				v92 = add_r(splat(v90 as u32), v91);
				v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
				v94 = mul64(v93, splat64(v5 as u64));
				v95 = add64(splat64(v1 as u64), v94);
				{ let i = words2(v92); stj_u32(v83, splat(v8 as u32), |j| ((0u64.wrapping_add((v1 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v99 = any(&v84);
		if v99 {
			v101 = clt_r(v48, splat(v80 as u32));
			v102 = v101;
			v103 = and_r(v84, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (v17 as u64);
				v108 = v107.wrapping_mul(v5);
				v109 = v1.wrapping_add(v108);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = sub_r(v48, splat(v67 as u32));
				v112 = add_r(splat(v110 as u32), v111);
				v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
				v114 = mul64(v113, splat64(v5 as u64));
				v115 = add64(splat64(v1 as u64), v114);
				{ let i = words2(v112); stj_u32(v103, splat(v8 as u32), |j| ((0u64.wrapping_add((v1 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn slots_chain_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(8) as usize * 0 + 5632;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(8) as usize {
		let lid0 = (c * 8) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 8 <= n {
			b0_slots_chain_f(cx);
		} else {
			b0_slots_chain_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

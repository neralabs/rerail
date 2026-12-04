//! `mix_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `mix_lanes`'s chunk of some lanes.
unsafe fn b0_mix_lanes_p(cx: Cx, k: R<8>) {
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
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: bool;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v56: R<16>;
	let mut v57: R<16>;
	let mut v58: R<16>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v80: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: R<8>;
	let mut v90: bool;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v92: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v122: bool;
	let mut v117: R<8>;
	let mut v112: R<8>;
	let mut v113: u32;
	let mut v118: R<16>;
	let mut v119: R<8>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v127: u32;
	let mut v130: bool;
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
		v9 = 3u32;
		v10 = 4026531840u32;
		v11 = 0u32;
		v12 = 57005u32;
		v13 = 7u32;
		v14 = 15u32;
		v15 = 31u32;
		v16 = (((v3 as u64)) as *const u32).read_unaligned();
		v17 = v3.wrapping_add(v6);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v4 != 0);
		if v19 {
			v21 = (if (v11 as usize) < 3 { cx.l.group[(v11 as usize)] } else { 0 }) as u32;
			v22 = (v5 as u64);
			v23 = v22.wrapping_mul(v6);
			v24 = v4.wrapping_add(v23);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (v21 >= v25);
			if v26 {
				return;
			} else {
				v30 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
				v31 = v5.wrapping_add(v7);
				v32 = (v31 as u64);
				v33 = v32.wrapping_mul(v6);
				v34 = v4.wrapping_add(v33);
				v35 = (((v34 as u64)) as *const u32).read_unaligned();
				v36 = (v30 >= v35);
				if v36 {
					return;
				} else {
					v39 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
					v40 = v5.wrapping_add(v8);
					v41 = (v40 as u64);
					v42 = v41.wrapping_mul(v6);
					v43 = v4.wrapping_add(v42);
					v44 = (((v43 as u64)) as *const u32).read_unaligned();
					v45 = (v39 >= v44);
					if v45 {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v49, splat(v16 as u32));
	v51 = v50;
	v52 = and_r(v0, v51);
	v53 = bic_r(v0, v52);
	v54 = any(&v53);
	if v54 {
		'b14: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 8]));
			v57 = mul64(v56, splat64(v6 as u64));
			v58 = add64(splat64(v1 as u64), v57);
			v59 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v53, v49), 4);
			v60 = and_r(v59, splat(v7 as u32));
			v61 = cne_r(v60, R([vdupq_n_u32(0); 8]));
			v62 = v61;
			v63 = bic_r(v53, v62);
			v64 = mul_r(v59, splat(v9 as u32));
			v65 = add_r(v64, splat(v7 as u32));
			v66 = R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
			v67 = bsl_r(v63, v66, v65);
			v68 = clt_r(v59, splat(v10 as u32));
			v69 = v68;
			v70 = and_r(v53, v69);
			v71 = add_r(v67, v59);
			v72 = bsl_r(v70, v71, v67);
			v73 = ceq_r(v59, splat(v11 as u32));
			v74 = v73;
			v75 = and_r(v53, v74);
			v76 = bic_r(v53, v74);
			v77 = any(&v75);
			if v77 {
				v80 = bsl_r(v75, splat(v12 as u32), v72);
				v83 = v80;
				break 'b14;
			} else {
				v83 = v72;
				break 'b14;
			}
		}
		v84 = eor_r(v83, splat(v13 as u32));
		v85 = bsl_r(v76, v84, v83);
		(v87, v88, v89) = (v53, splat(v11 as u32), splat(v11 as u32));
		'l15: loop {
			'b20: {
				v90 = any(&v87);
				if v90 {
					v94 = and_r(v59, splat(v14 as u32));
					v95 = clt_r(v88, v94);
					v96 = v95;
					v97 = and_r(v87, v96);
					v98 = any(&v97);
					if v98 {
						v101 = mul_r(v88, v85);
						v102 = add_r(v89, v101);
						v103 = bsl_r(v97, v102, v89);
						v104 = bic_r(v97, v52);
						v105 = any(&v104);
						if v105 {
							v108 = add_r(v88, splat(v7 as u32));
							v109 = bsl_r(v104, v108, v88);
							(v87, v88, v89) = (v104, v109, v103);
							continue 'l15;
						} else {
							v92 = v103;
							break 'b20;
						}
					} else {
						v92 = v89;
						break 'b20;
					}
				} else {
					v92 = v89;
					break 'b20;
				}
			}
			'b27: {
				if v54 {
					v122 = (v11 < v18);
					if v122 {
						(v112, v113) = (v92, v11);
						'l28: loop {
							v114 = mul_r(v112, splat(v15 as u32));
							v115 = add_r(v114, splat(v113 as u32));
							if v54 {
								v127 = v113.wrapping_add(v7);
								if v54 {
									v130 = (v127 < v18);
									if v130 {
										(v112, v113) = (v115, v127);
										continue 'l28;
									} else {
										v117 = v115;
										break 'b27;
									}
								} else {
									v117 = v115;
									break 'b27;
								}
							} else {
								v117 = v115;
								break 'b27;
							}
						}
					} else {
						v117 = v92;
						break 'b27;
					}
				} else {
					v117 = v92;
					break 'b27;
				}
			}
			v118 = add64(splat64(v2 as u64), v57);
			v119 = add_r(v85, v117);
			{ let i = words8(v49); stj_u32(v53, v119, |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		}
	} else {
		return;
	}
}

/// `mix_lanes`'s chunk of every lane.
unsafe fn b0_mix_lanes_f(cx: Cx) {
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
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: bool;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v55: R<16>;
	let mut v56: R<16>;
	let mut v57: R<16>;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v79: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v91: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v121: bool;
	let mut v116: R<8>;
	let mut v111: R<8>;
	let mut v112: u32;
	let mut v117: R<16>;
	let mut v118: R<8>;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v126: u32;
	let mut v129: bool;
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
		v9 = 3u32;
		v10 = 4026531840u32;
		v11 = 0u32;
		v12 = 57005u32;
		v13 = 7u32;
		v14 = 15u32;
		v15 = 31u32;
		v16 = (((v3 as u64)) as *const u32).read_unaligned();
		v17 = v3.wrapping_add(v6);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v4 != 0);
		if v19 {
			v21 = (if (v11 as usize) < 3 { cx.l.group[(v11 as usize)] } else { 0 }) as u32;
			v22 = (v5 as u64);
			v23 = v22.wrapping_mul(v6);
			v24 = v4.wrapping_add(v23);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (v21 >= v25);
			if v26 {
				return;
			} else {
				v30 = (if (v7 as usize) < 3 { cx.l.group[(v7 as usize)] } else { 0 }) as u32;
				v31 = v5.wrapping_add(v7);
				v32 = (v31 as u64);
				v33 = v32.wrapping_mul(v6);
				v34 = v4.wrapping_add(v33);
				v35 = (((v34 as u64)) as *const u32).read_unaligned();
				v36 = (v30 >= v35);
				if v36 {
					return;
				} else {
					v39 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
					v40 = v5.wrapping_add(v8);
					v41 = (v40 as u64);
					v42 = v41.wrapping_mul(v6);
					v43 = v4.wrapping_add(v42);
					v44 = (((v43 as u64)) as *const u32).read_unaligned();
					v45 = (v39 >= v44);
					if v45 {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v49, splat(v16 as u32));
	v51 = v50;
	v52 = bic_r(v0, v51);
	v53 = any(&v52);
	if v53 {
		'b14: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 8]));
			v56 = mul64(v55, splat64(v6 as u64));
			v57 = add64(splat64(v1 as u64), v56);
			v58 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v52, v49), 4);
			v59 = and_r(v58, splat(v7 as u32));
			v60 = cne_r(v59, R([vdupq_n_u32(0); 8]));
			v61 = v60;
			v62 = bic_r(v52, v61);
			v63 = mul_r(v58, splat(v9 as u32));
			v64 = add_r(v63, splat(v7 as u32));
			v65 = R(core::array::from_fn(|r| vshlq_u32(v58.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
			v66 = bsl_r(v62, v65, v64);
			v67 = clt_r(v58, splat(v10 as u32));
			v68 = v67;
			v69 = and_r(v52, v68);
			v70 = add_r(v66, v58);
			v71 = bsl_r(v69, v70, v66);
			v72 = ceq_r(v58, splat(v11 as u32));
			v73 = v72;
			v74 = and_r(v52, v73);
			v75 = bic_r(v52, v73);
			v76 = any(&v74);
			if v76 {
				v79 = bsl_r(v74, splat(v12 as u32), v71);
				v82 = v79;
				break 'b14;
			} else {
				v82 = v71;
				break 'b14;
			}
		}
		v83 = eor_r(v82, splat(v13 as u32));
		v84 = bsl_r(v75, v83, v82);
		(v86, v87, v88) = (v52, splat(v11 as u32), splat(v11 as u32));
		'l15: loop {
			'b20: {
				v89 = any(&v86);
				if v89 {
					v93 = and_r(v58, splat(v14 as u32));
					v94 = clt_r(v87, v93);
					v95 = v94;
					v96 = and_r(v86, v95);
					v97 = any(&v96);
					if v97 {
						v100 = mul_r(v87, v84);
						v101 = add_r(v88, v100);
						v102 = bsl_r(v96, v101, v88);
						v103 = bic_r(v96, v51);
						v104 = any(&v103);
						if v104 {
							v107 = add_r(v87, splat(v7 as u32));
							v108 = bsl_r(v103, v107, v87);
							(v86, v87, v88) = (v103, v108, v102);
							continue 'l15;
						} else {
							v91 = v102;
							break 'b20;
						}
					} else {
						v91 = v88;
						break 'b20;
					}
				} else {
					v91 = v88;
					break 'b20;
				}
			}
			'b27: {
				if v53 {
					v121 = (v11 < v18);
					if v121 {
						(v111, v112) = (v91, v11);
						'l28: loop {
							v113 = mul_r(v111, splat(v15 as u32));
							v114 = add_r(v113, splat(v112 as u32));
							if v53 {
								v126 = v112.wrapping_add(v7);
								if v53 {
									v129 = (v126 < v18);
									if v129 {
										(v111, v112) = (v114, v126);
										continue 'l28;
									} else {
										v116 = v114;
										break 'b27;
									}
								} else {
									v116 = v114;
									break 'b27;
								}
							} else {
								v116 = v114;
								break 'b27;
							}
						}
					} else {
						v116 = v91;
						break 'b27;
					}
				} else {
					v116 = v91;
					break 'b27;
				}
			}
			v117 = add64(splat64(v2 as u64), v56);
			v118 = add_r(v84, v116);
			{ let i = words8(v49); stj_u32(v52, v118, |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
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
pub unsafe fn mix_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 4608;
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
			b0_mix_lanes_f(cx);
		} else {
			b0_mix_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

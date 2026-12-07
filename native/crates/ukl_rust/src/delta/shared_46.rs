//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `src_item`, called.
pub(super) unsafe extern "C" fn i92968ae49ecfe331(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v9: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v83: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	'b3: {
		v2 = k;
		v138 = fla((fp as u64).wrapping_add(0), 4);
		v139 = (fp as u64).wrapping_add(0);
		v140 = a2.wrapping_sub(v139);
		v141 = add64(v138, splat64(v140 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(7680), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			v27 = (fp as u64).wrapping_add(7680);
			v28 = (fp as u64).wrapping_add(27648);
			i6098d306b71ec322(cx, fp.wrapping_add(18944), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], v27.wrapping_sub(v28));
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(7680);
			v33 = (fp as u64).wrapping_add(27648);
			i0cbfdec812daf0ed(cx, fp.wrapping_add(18944), v2[0], v2[1], v21, v19[0], v19[1], v32.wrapping_sub(v33));
			break 'b3;
		}
	}
	v37 = add64(v20, splat64(16u64 as u64));
	v38 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = add64(v20, splat64(44u64 as u64));
	v40 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = add64(v20, splat64(48u64 as u64));
	v42 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = add64(v20, splat64(52u64 as u64));
	v44 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v46, v47, v48, v49, v50, v51, v52, v53) = (v2, v42, v40, a1, 0u32, v38, v9, v44);
	'l4: loop {
		'b9: {
			v54 = sub_r(v47, v48);
			v55 = i8fce8e98a657fe2b(cx, fp.wrapping_add(18944), v46[0], v46[1], v20[0], v20[1], v20[2], v20[3]);
			v56 = add_r(v54, v55);
			v57 = clt_r(v49, v56);
			v58 = v57;
			v59 = bic_r(v46, v58);
			v60 = v50.wrapping_add(1u32);
			v62 = lda_u32(add64(a0, splat64(204u64 as u64)), v59);
			v65 = orr_r(v57, ceq_r(splat(v60 as u32), v62));
			v66 = and_r(v46, v65);
			v67 = any(&v66);
			if v67 {
				'b10: {
					sta_u8(a3, v66, and_r(cge_r(v49, v54), splat(1)));
					v71 = cne_r(lda_u8(a3, v66), R([vdupq_n_u32(0); 2]));
					v72 = v71;
					v73 = and_r(v66, v72);
					v74 = bic_r(v66, v72);
					v75 = any(&v73);
					if v75 {
						v83 = lda_u32(add64(v51, splat64(8u64 as u64)), v73);
						v86 = { let c0: R<2> = sub_r(add_r(v83, v49), v54); let c1: R<2> = splat(1u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(20480), v73[0], v73[1], v51[0], v51[1], v51[2], v51[3], 0u32, c0[0], c0[1], c1[0], c1[1], 0u64) };
						v88 = lo::<2, 4>(v86);
						v91 = v88;
						break 'b10;
					} else {
						v91 = splat(v17 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v74, add_r(v48, v49), v91); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v66, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v140 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v95 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(7680), &v66, 80);
				v98 = orr_r(v52, v66);
				v78 = v98;
				break 'b9;
			} else {
				v78 = v52;
				break 'b9;
			}
		}
		'b15: {
			v79 = bic_r(v46, v78);
			v80 = any(&v79);
			if v80 {
				'b16: {
					v101 = bsl_r(v79, sub_r(v49, v56), v49);
					v102 = (l64(a0)[first(&v79) & 7] as u64);
					v104 = eq64(a0, splat64(v102 as u64));
					v105 = bic_r(v79, v104);
					v106 = any(&v105);
					if v106 {
						v115 = (fp as u64).wrapping_add(7680);
						v116 = (fp as u64).wrapping_add(27648);
						i6098d306b71ec322(cx, fp.wrapping_add(18944), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v53[0], v53[1], v115.wrapping_sub(v116));
						break 'b16;
					} else {
						v120 = (fp as u64).wrapping_add(7680);
						v121 = (fp as u64).wrapping_add(27648);
						i0cbfdec812daf0ed(cx, fp.wrapping_add(18944), v79[0], v79[1], v102, v53[0], v53[1], v120.wrapping_sub(v121));
						break 'b16;
					}
				}
				v125 = ld_u64(((fp as u64).wrapping_add(7680).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v127 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v129 = bsl_w(v79, v125, v51);
				v130 = bsl_r(v79, v126, v48);
				v131 = bsl_r(v79, v127, v47);
				v132 = bsl_r(v79, v128, v53);
				(v109, v110, v111, v112, v113) = (v131, v130, v101, v129, v132);
				break 'b15;
			} else {
				(v109, v110, v111, v112, v113) = (v47, v48, v49, v51, v53);
				break 'b15;
			}
		}
		if v80 {
			if v80 {
				(v46, v47, v48, v49, v50, v51, v52, v53) = (v79, v109, v110, v111, v60, v112, v78, v113);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_writer`, called.
pub(super) unsafe extern "C" fn i929a0eb17fb9d7a5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = ied76e7fcb0b59a9d(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `ord_a0`, called.
pub(super) unsafe extern "C" fn i929e59b8a57ec5cd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `consolidate_enc_inner`, called.
pub(super) unsafe extern "C" fn i92b4e9d17db280a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i5eb1e57870d622e9(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i7489e3539928ab5c(cx, fp.wrapping_add(56832), v98[0], v98[1], v110, v107[0], v107[1], v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				{ let c0: R<4> = splat64(v119 as u64); if90de104be2fec94(cx, fp.wrapping_add(56832), v98[0], v98[1], c0[0], c0[1], c0[2], c0[3], v101[0], v101[1], v101[2], v101[3], v125[0], v125[1], v126.wrapping_sub(v127)) };
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				{ let c0: R<4> = splat64(v116 as u64); id3055f5aec733f41(cx, fp.wrapping_add(56832), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v120[0], v120[1], v120[2], v120[3], c0[0], c0[1], c0[2], c0[3], v130[0], v130[1], v130[2], v130[3], v132.wrapping_sub(v133)) };
				i79453eadf1cd7087(cx, fp.wrapping_add(56832), v98[0], v98[1], v131[0], v131[1], v131[2], v131[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_bloom_mask`, called.
pub(super) unsafe extern "C" fn i9305318ad65b0a5d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ic8942f42a3753fd5(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `wave_source_write`'s chunk of every lane.
pub(super) unsafe fn i936534cb1332b3f2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i77da0f7bfb0a1571(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `po_price_into`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i9371dc4a79bebc52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	'b3: {
		v0 = k;
		v6 = fla((fp as u64).wrapping_add(9728), 48);
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = (fp as u64).wrapping_add(9728);
			v19 = (fp as u64).wrapping_add(26112);
			iec3ab044b51e586c(cx, fp.wrapping_add(11776), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v18.wrapping_sub(v19));
			break 'b3;
		} else {
			v23 = (fp as u64).wrapping_add(9728);
			v24 = (fp as u64).wrapping_add(26112);
			iaf80ea53a6d32867(cx, fp.wrapping_add(11776), v0[0], v0[1], v7, v11, a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v23.wrapping_sub(v24));
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(9728), iota(0), 48), &v0, 48);
	return ;
}

/// `wv_row_hash`, called.
pub(super) unsafe extern "C" fn i9379eda2aa3e9901(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v1: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v26: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v33 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v21);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = ifd7b75a324242cd4(cx, fp.wrapping_add(10752), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn i9393b3756c33c21a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v34: u64;
	let mut v40: R<4>;
	let mut v41: i64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v24: R<2>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = iea4c20f9dae0ace5(cx, fp.wrapping_add(4608), v29[0], v29[1], a1, a2[0], a2[1], ((((v34.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v41 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v29[0], v29[1], a0, v17);
					v43 = ne64(v40, splat64(v41 as u64));
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, splat64(v41 as u64));
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `clif_f16_end_stated`, called.
pub(super) unsafe extern "C" fn i93a61322907866f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i847294dca23df8ab(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v23 = i07e2febf9a8e2eb6(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, a3[0], a3[1]);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = i3b253b11409e553a(cx, fp.wrapping_add(0), v0[0], v0[1], v6, v10, v15, a3[0], a3[1]);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `k0_args`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i93e4c1ab6c7ddfcd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i63d3066ababa10ee(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a4[0], a4[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i282ceef37d438baa(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = splat64(v54 as u64); let c1: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); i1db6571f4fddd4ae(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3], c1[0], c1[1], c1[2], c1[3]) };
							v60 = i62fee17bd8afe519(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a5[0], a5[1], a5[2], a5[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = id51de71e2d537073(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `cache_index_room`, called.
pub(super) unsafe extern "C" fn i93ef9db115f65b45(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i941aa7cf90b2bc34(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i466e80cf7e2555f7(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1]);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						v29 = (fp as u64).wrapping_add(6400);
						v30 = (fp as u64).wrapping_add(18432);
						i6098d306b71ec322(cx, fp.wrapping_add(9728), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], v11[0], v11[1], v29.wrapping_sub(v30));
						break 'b8;
					} else {
						v34 = (fp as u64).wrapping_add(6400);
						v35 = (fp as u64).wrapping_add(18432);
						i0cbfdec812daf0ed(cx, fp.wrapping_add(9728), v14[0], v14[1], v22, v11[0], v11[1], v34.wrapping_sub(v35));
						break 'b8;
					}
				}
				v39 = i9cbcbf20b989c89f(cx, fp.wrapping_add(9728), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v11[0], v11[1], v21[0], v21[1], v21[2], v21[3], a2[0], a2[1]);
				v40 = bsl_r(v14, v39, v12);
				v19 = v40;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i91678efe9d29c12c(cx, fp.wrapping_add(0), v0[0], v0[1], v5, a1[0], a1[1], a2[0], a2[1]);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `k0_pass_count_inner`, called.
pub(super) unsafe extern "C" fn i9470bb5b7b8c10ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v188: u64;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(37376), v10[0], v10[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(37376), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(37376), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = { let c0: R<4> = splat64(v56 as u64); i6f96822863796fa9(cx, fp.wrapping_add(37376), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v71, v74, v97[0], v97[1], v111[0], v111[1], v111[2], v111[3], v188) };
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = ifd29308106a3d236(cx, fp.wrapping_add(37376), v106[0], v106[1], v111[0], v111[1], v111[2], v111[3], v114[0], v114[1], v114[2], v114[3], v113[0], v113[1], v109[0], v109[1], v109[2], v109[3]);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = ifb64803d849ff25c(cx, fp.wrapping_add(44032), v106[0], v106[1], v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words2(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `k0_index_one`, called.
pub(super) unsafe extern "C" fn i9479519f78a7656a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = id8b520fa8fea28e1(cx, fp.wrapping_add(2560), v1[0], v1[1], v36[0], v36[1], 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let _ix = words2(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `intern_hash_items_inner`, called.
pub(super) unsafe extern "C" fn i951f517330fa3441(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<2>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: R<4>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u32;
	let mut v162: u32;
	let mut v165: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(7680), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v45 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i8de33ad058794304(cx, fp.wrapping_add(27136), v62[0], v62[1], v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v47)) {
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v62, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v62, ceq_r(v122, R([vdupq_n_u32(0); 2])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v62, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v62, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v144 as u64) as *mut u8, 176);
								v146 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v143 as u64); 8], &v113, 32);
								v149 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v150 = ifb64803d849ff25c(cx, fp.wrapping_add(29696), v113[0], v113[1], v144, v149);
								v151 = fla((fp as u64).wrapping_add(27920), 32);
								v152 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v153 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v113) as u64 * 32)) as *const u64).read_unaligned();
								v157 = (((v150.wrapping_add(((v153 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v160 = v157;
								break 'b25;
							} else {
								v160 = v44;
								break 'b25;
							}
						}
						v162 = (words2(bsl_r(v135, splat(0u32 as u32), splat(v160 as u32)))[first(&v62) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v62[0], v62[1], v90, v162);
						if v63 {
							v165 = v83.wrapping_add(1u32);
							if v63 {
								if ((v165 < v47)) {
									v83 = v165;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v62[0], v62[1]);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn i9526c81c7b511c5f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i65016690df3e4019(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_group_work`, called.
pub(super) unsafe extern "C" fn i9539078a80e4080c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v93: u64;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b8: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			'b9: {
				v54 = fla((fp as u64).wrapping_add(8704), 4);
				v93 = (fp as u64).wrapping_add(8704);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v51, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v56 = fla((fp as u64).wrapping_add(8960), 4);
				{ let p = ((fp as u64).wrapping_add(8960)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
				v58 = fla((fp as u64).wrapping_add(27136), 280);
				v59 = (l64(a0)[first(&v51) & 7] as u64);
				v61 = eq64(a0, splat64(v59 as u64));
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v68 = (fp as u64).wrapping_add(27136);
					v69 = (fp as u64).wrapping_add(64512);
					{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); let c2: R<4> = splat64(a4 as u64); let c3: R<4> = splat64(a3 as u64); let c4: R<2> = splat(4294967295u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); let c6: R<2> = splat(0u32 as u32); let c7: R<2> = splat(0u32 as u32); let c8: R<2> = splat(0u32 as u32); let c9: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(45568), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c5[0], c5[1], c6[0], c6[1], c7[0], c7[1], c8[0], c8[1], c9[0], c9[1], v68.wrapping_sub(v69)) };
					break 'b9;
				} else {
					v73 = (fp as u64).wrapping_add(27136);
					v74 = (fp as u64).wrapping_add(64512);
					id0a79889cfb5e777(cx, fp.wrapping_add(45568), v51[0], v51[1], v59, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v73.wrapping_sub(v74));
					break 'b9;
				}
			}
			v78 = fla((fp as u64).wrapping_add(36352), 4);
			v80 = fla((fp as u64).wrapping_add(9472), 280);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(27136), &v51, 280);
			v82 = i5ec4add41dd0d5fa(cx, fp.wrapping_add(18944), v51[0], v51[1], v80[0], v80[1], v80[2], v80[3], a5[0], a5[1], a6[0], a6[1], v93, v56[0], v56[1], v56[2], v56[3]);
			v83 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v85 = cne_r(v82, splat(4294967295u32 as u32));
			v86 = and_r(v51, v85);
			v87 = bic_r(v51, v85);
			v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v91 = bsl_r(v51, add_r(v83, bsl_r(v87, splat(0u32 as u32), v88)), splat(0u32 as u32));
			v66 = v91;
			break 'b8;
		} else {
			v66 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v66;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn i9561afe9d339cb2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32_o(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
pub(super) unsafe extern "C" fn i958c5bda1bee2885(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = { let c0: R<2> = add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4); id7b3e245c1b726b4(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a3[0], a3[1], c0[0], c0[1], 1u32) };
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ibdfec9902d14ba94(cx, fp.wrapping_add(3072), v43[0], v43[1], a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i95a04fffa1e878f8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `phase_encwords`, called.
pub(super) unsafe extern "C" fn i95cd618c979c5e33(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v89 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v90 = and_r(v29, v89);
				v91 = any(&v90);
				if v91 {
					v95 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v96 = lda_u64(v21, v90);
					v97 = lda_u32(v23, v90);
					v98 = add_r(v97, splat(64u32 as u32));
					v104 = lda_u32(add64(v96, cat_w(add_r(add_r(v98, mul_r(v95, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
					v106 = cle_r(v104, a2);
					v107 = and_r(v90, v106);
					v108 = bic_r(v90, v106);
					v109 = bsl_r(v107, v95, v31);
					v110 = bsl_r(v108, v95, v30);
					(v29, v30, v31) = (v90, v110, v109);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v74 = ceq_r(v51, splat(1u32 as u32));
			v75 = bic_r(v2, v74);
			v76 = bsl_r(v75, v56, splat(0u32 as u32));
			v78 = ceq_r(v51, splat(2u32 as u32));
			v79 = bic_r(v2, v78);
			v80 = bsl_r(v79, v61, splat(0u32 as u32));
			v81 = (l64(v21)[first(&v2) & 7] as u64);
			v83 = eq64(v21, splat64(v81 as u64));
			v84 = bic_r(v2, v83);
			v85 = any(&v84);
			if v85 {
				v113 = (fp as u64).wrapping_add(14592);
				v114 = (fp as u64).wrapping_add(23552);
				i11c5e336e6b2c2d1(cx, fp.wrapping_add(18432), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3], v76[0], v76[1], v80[0], v80[1], v66[0], v66[1], v113.wrapping_sub(v114));
				break 'b9;
			} else {
				v118 = (fp as u64).wrapping_add(14592);
				v119 = (fp as u64).wrapping_add(23552);
				if598e92bc152bf72(cx, fp.wrapping_add(18432), v2[0], v2[1], v81, v76[0], v76[1], v80[0], v80[1], v66[0], v66[1], v118.wrapping_sub(v119));
				break 'b9;
			}
		}
		'b14: {
			v123 = and_r(v2, v74);
			v124 = any(&v123);
			if v124 {
				v126 = (l64(v21)[first(&v123) & 7] as u64);
				v128 = eq64(v21, splat64(v126 as u64));
				v129 = bic_r(v123, v128);
				v130 = any(&v129);
				if v130 {
					v157 = (fp as u64).wrapping_add(14592);
					v158 = (fp as u64).wrapping_add(23552);
					ia9c04f011ec13de2(cx, fp.wrapping_add(18432), v123[0], v123[1], v21[0], v21[1], v21[2], v21[3], v56[0], v56[1], v61[0], v61[1], v157.wrapping_sub(v158));
					break 'b14;
				} else {
					v162 = (fp as u64).wrapping_add(14592);
					v163 = (fp as u64).wrapping_add(23552);
					i99822dae8e6b8bc9(cx, fp.wrapping_add(18432), v123[0], v123[1], v126, v56[0], v56[1], v61[0], v61[1], v162.wrapping_sub(v163));
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v134 = ceq_r(v46, splat(0u32 as u32));
		v135 = bic_r(v2, v134);
		v137 = add_r(v41, bsl_r(v135, splat(56u32 as u32), splat(48u32 as u32)));
		v140 = cat_w(and_r(v137, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v143 = lda_u32_o(add64(a1, cat_w(v137, R([vdupq_n_u32(0); 2]))), v2);
		v147 = lo::<2, 4>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
		v151 = add64(a1, cat_w(add_r(v147, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v152 = fla((fp as u64).wrapping_add(14592), 32);
		v154 = { let c0: R<2> = bsl_r(v79, splat(0u32 as u32), v61); i16b0bc4d76a833d2(cx, fp.wrapping_add(18432), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v41[0], v41[1], v152[0], v152[1], v152[2], v152[3], v46[0], v46[1], c0[0], c0[1], v72[0], v72[1]) };
		sta_u64_o(v151, v2, v154);
		return ;
	}
}

/// `chg_parts`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i96446e0bec891740(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v27: u32;
	let mut v28: u32;
	let mut v53: bool;
	let mut v58: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: bool;
	let mut v125: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: bool;
	let mut v78: bool;
	let mut v108: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v154: u32;
	let mut v195: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v129: bool;
	let mut v164: u64;
	let mut v165: u32;
	let mut v198: u32;
	let mut v206: u32;
	let mut v185: u32;
	let mut v213: u32;
	let mut v214: u32;
	let mut v224: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v229: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v550: u32;
	let mut v242: u32;
	let mut v249: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v260: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: u32;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v314: u64;
	let mut v315: u32;
	let mut v317: u64;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v335: u32;
	let mut v336: u32;
	let mut v338: u32;
	let mut v340: u32;
	let mut v357: u64;
	let mut v358: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v458: u32;
	let mut v346: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v467: u32;
	let mut v468: u32;
	let mut v464: u32;
	let mut v378: u32;
	let mut v379: u32;
	let mut v390: u64;
	let mut v391: u32;
	let mut v394: u32;
	let mut v422: u32;
	let mut v429: u32;
	let mut v469: u32;
	let mut v475: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v493: u32;
	let mut v433: u32;
	let mut v438: u64;
	let mut v439: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v536: u64;
	let mut v537: u32;
	let mut v443: u32;
	let mut v541: u32;
	let mut v517: u32;
	let mut v506: u64;
	let mut v507: u32;
	'b4: {
		v0 = k;
		v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v25 = (0u32 < v19);
		if v25 {
			v27 = 0u32;
			'l3: loop {
				v28 = 2u32.wrapping_mul(v22);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(3u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v28.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v53 = any(&v0);
				if v53 {
					v58 = v27.wrapping_add(1u32);
					if v53 {
						if ((v58 < v19)) {
							v27 = v58;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'b12: {
		if v25 {
			v66 = 0u32;
			'l11: loop {
				'b19: {
					v68 = 2784u32.wrapping_add(16u32.wrapping_mul(v66));
					v72 = (((v20.wrapping_add(((v68.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v72 == 0u32);
					if v73 {
						v83 = (((v20.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v84 = (v83 > 0u32);
						v87 = v84;
						break 'b19;
					} else {
						v87 = v73;
						break 'b19;
					}
				}
				'b28: {
					if v87 {
						v89 = 2u32.wrapping_mul(v22);
						v97 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v89.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v66))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v89.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v97))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v78 = any(&v0);
				if v78 {
					v108 = v66.wrapping_add(1u32);
					if v78 {
						if ((v108 < v19)) {
							v66 = v108;
							continue 'l11;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				} else {
					break 'b12;
				}
			}
		} else {
			break 'b12;
		}
	}
	'b21: {
		if v25 {
			v116 = 0u32;
			'l20: loop {
				'b29: {
					v118 = 2784u32.wrapping_add(16u32.wrapping_mul(v116));
					v122 = (((v20.wrapping_add(((v118.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v123 = (v122 == 0u32);
					if v123 {
						v134 = (((v20.wrapping_add(((v118.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v135 = (v134 > 0u32);
						v138 = v135;
						break 'b29;
					} else {
						v138 = v123;
						break 'b29;
					}
				}
				'b40: {
					if ((!v138)) {
						break 'b40;
					} else {
						'b48: {
							v142 = 2u32.wrapping_mul(v22);
							v150 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v116))) as u64))) as u64)) as *const u32).read_unaligned();
							v154 = (((v20.wrapping_add(((v118.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v154 & 2u32)) != 0u32)) {
								v164 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v150))) as u64)));
								v165 = (((v164 as u64)) as *const u32).read_unaligned();
								(((v164 as u64)) as *mut u32).write_unaligned(((v165 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v154 & 1u32)) != 0u32)) {
							v179 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(v19.wrapping_mul(6u32)).wrapping_add(v150))) as u64)));
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							(((v179 as u64)) as *mut u32).write_unaligned(((v180 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v129 = any(&v0);
				if v129 {
					v185 = v116.wrapping_add(1u32);
					if v129 {
						if ((v185 < v19)) {
							v116 = v185;
							continue 'l20;
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			}
		} else {
			break 'b21;
		}
	}
	v125 = any(&v0);
	if v125 {
		if v125 {
			if v25 {
				(v195, v196, v197) = (0u32, 0u32, 0u32);
				'l43: loop {
					'b55: {
						v198 = 2u32.wrapping_mul(v22);
						v206 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(0u32)).wrapping_add(v195))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v206 != v195)) {
							(v213, v214) = (v196, v197);
							break 'b55;
						} else {
							v224 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(2u32)).wrapping_add(v195))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v224 == 0u32)) {
								(v213, v214) = (v196, v197);
								break 'b55;
							} else {
								v229 = v198.wrapping_add(v19.wrapping_mul(3u32));
								v234 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v195))) as u64)));
								v235 = (((v234 as u64)) as *const u32).read_unaligned();
								if ((v235 != 4294967295u32)) {
									(v213, v214) = (v196, v197);
									break 'b55;
								} else {
									if v125 {
										(((v234 as u64)) as *mut u32).write_unaligned(v196);
										v242 = v198.wrapping_add(v19.wrapping_mul(4u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v195))) as u64))) as u64)) as *mut u32).write_unaligned(v196);
										v249 = v196.wrapping_add(1u32);
										v250 = v197.wrapping_add(1u32);
										v252 = v198.wrapping_add(v19.wrapping_mul(7u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v197))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										v260 = v198.wrapping_add(v19.wrapping_mul(6u32));
										v265 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v195))) as u64)));
										v266 = (((v265 as u64)) as *const u32).read_unaligned();
										(((v265 as u64)) as *mut u32).write_unaligned(((v266 | 1u32)));
										v270 = v198.wrapping_add(v19.wrapping_mul(8u32));
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v195);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										if v125 {
											(v297, v298, v299) = (1u32, v249, v250);
											'l72: loop {
												'b82: {
													v300 = v297.wrapping_sub(1u32);
													v301 = 4u32.wrapping_mul(v300);
													v307 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301))) as u64))) as u64)) as *const u32).read_unaligned();
													v308 = (fp as u64).wrapping_add(2304);
													v314 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(1u32)))) as u64)));
													v315 = (((v314 as u64)) as *const u32).read_unaligned();
													(((v308 as u64)) as *mut u32).write_unaligned(v315);
													v317 = (fp as u64).wrapping_add(2560);
													v323 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(2u32)))) as u64)));
													v324 = (((v323 as u64)) as *const u32).read_unaligned();
													(((v317 as u64)) as *mut u32).write_unaligned(v324);
													v326 = (fp as u64).wrapping_add(2816);
													v332 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v301.wrapping_add(3u32)))) as u64)));
													v333 = (((v332 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(v333);
													v335 = ie7321458332aa1ea(cx, fp.wrapping_add(4608), v0[0], v0[1], a0, v308, v317, v326);
													v336 = (((v308 as u64)) as *const u32).read_unaligned();
													(((v314 as u64)) as *mut u32).write_unaligned(v336);
													v338 = (((v317 as u64)) as *const u32).read_unaligned();
													(((v323 as u64)) as *mut u32).write_unaligned(v338);
													v340 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v332 as u64)) as *mut u32).write_unaligned(v340);
													if ((v335 != 4294967295u32)) {
														'b79: {
															if ((v335 == v307)) {
																v357 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64)));
																v358 = (((v357 as u64)) as *const u32).read_unaligned();
																(((v357 as u64)) as *mut u32).write_unaligned(((v358 | 2u32)));
																break 'b79;
															} else {
																break 'b79;
															}
														}
														v367 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v335))) as u64)));
														v368 = (((v367 as u64)) as *const u32).read_unaligned();
														if ((v368 == 4294967295u32)) {
															(((v367 as u64)) as *mut u32).write_unaligned(v298);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v335))) as u64))) as u64)) as *mut u32).write_unaligned(v298);
															v378 = v298.wrapping_add(1u32);
															v379 = v299.wrapping_add(1u32);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v299))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															v390 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v335))) as u64)));
															v391 = (((v390 as u64)) as *const u32).read_unaligned();
															(((v390 as u64)) as *mut u32).write_unaligned(((v391 | 1u32)));
															v394 = 4u32.wrapping_mul(v297);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(1u32)))) as u64))) as u64)) as *mut u32).write_unaligned(v335);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(2u32)))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
															(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v394.wrapping_add(3u32)))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
															v422 = v297.wrapping_add(1u32);
															(v346, v347, v348) = (v422, v378, v379);
															break 'b82;
														} else {
															v429 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v335))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((((v429 & 1u32)) != 0u32)) {
																v433 = (((v367 as u64)) as *const u32).read_unaligned();
																v438 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v307))) as u64)));
																v439 = (((v438 as u64)) as *const u32).read_unaligned();
																if ((v433 < v439)) {
																	v443 = (((v367 as u64)) as *const u32).read_unaligned();
																	(((v438 as u64)) as *mut u32).write_unaligned(v443);
																	(v346, v347, v348) = (v297, v298, v299);
																	break 'b82;
																} else {
																	(v346, v347, v348) = (v297, v298, v299);
																	break 'b82;
																}
															} else {
																(v346, v347, v348) = (v297, v298, v299);
																break 'b82;
															}
														}
													} else {
														if v125 {
															'b86: {
																v451 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v307))) as u64)));
																v452 = (((v451 as u64)) as *const u32).read_unaligned();
																v458 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v229.wrapping_add(v307))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v452 == v458)) {
																	(v467, v468) = (v299, 0u32);
																	'l85: loop {
																		'b101: {
																			v469 = v467.wrapping_sub(1u32);
																			v475 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v252.wrapping_add(v469))) as u64))) as u64)) as *const u32).read_unaligned();
																			v480 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v475))) as u64)));
																			v481 = (((v480 as u64)) as *const u32).read_unaligned();
																			(((v480 as u64)) as *mut u32).write_unaligned(((v481 & ((!1u32)))));
																			(((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v198.wrapping_add(v19.wrapping_mul(5u32)).wrapping_add(v475))) as u64))) as u64)) as *mut u32).write_unaligned(v307);
																			v493 = v468.wrapping_add(1u32);
																			if v125 {
																				if ((v475 != v307)) {
																					(v467, v468) = (v469, v493);
																					continue 'l85;
																				} else {
																					break 'b101;
																				}
																			} else {
																				break 'b101;
																			}
																		}
																		'b106: {
																			if ((v493 > 1u32)) {
																				break 'b106;
																			} else {
																				v517 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64))) as u64)) as *const u32).read_unaligned();
																				if ((((v517 & 2u32)) != 0u32)) {
																					break 'b106;
																				} else {
																					v464 = v469;
																					break 'b86;
																				}
																			}
																		}
																		v506 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v307))) as u64)));
																		v507 = (((v506 as u64)) as *const u32).read_unaligned();
																		(((v506 as u64)) as *mut u32).write_unaligned(((v507 | 4u32)));
																		v464 = v469;
																		break 'b86;
																	}
																} else {
																	v464 = v299;
																	break 'b86;
																}
															}
															if ((v300 > 0u32)) {
																v530 = (((v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(4u32.wrapping_mul(v300.wrapping_sub(1u32))))) as u64))) as u64)) as *const u32).read_unaligned();
																v531 = (((v451 as u64)) as *const u32).read_unaligned();
																v536 = v20.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v530))) as u64)));
																v537 = (((v536 as u64)) as *const u32).read_unaligned();
																if ((v531 < v537)) {
																	v541 = (((v451 as u64)) as *const u32).read_unaligned();
																	(((v536 as u64)) as *mut u32).write_unaligned(v541);
																	(v346, v347, v348) = (v300, v298, v464);
																	break 'b82;
																} else {
																	(v346, v347, v348) = (v300, v298, v464);
																	break 'b82;
																}
															} else {
																(v346, v347, v348) = (v300, v298, v464);
																break 'b82;
															}
														} else {
															(v346, v347, v348) = (v297, v298, v299);
															break 'b82;
														}
													}
												}
												if v125 {
													if ((v346 > 0u32)) {
														(v297, v298, v299) = (v346, v347, v348);
														continue 'l72;
													} else {
														(v213, v214) = (v347, v348);
														break 'b55;
													}
												} else {
													(v213, v214) = (v347, v348);
													break 'b55;
												}
											}
										} else {
											(v213, v214) = (v249, v250);
											break 'b55;
										}
									} else {
										(v213, v214) = (v196, v197);
										break 'b55;
									}
								}
							}
						}
					}
					if v125 {
						v550 = v195.wrapping_add(1u32);
						if v125 {
							if ((v550 < v19)) {
								(v195, v196, v197) = (v550, v213, v214);
								continue 'l43;
							} else {
								return ;
							}
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_passes_inner`, called.
pub(super) unsafe extern "C" fn i9650acf43cc84373(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v5[0], v5[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (fp as u64).wrapping_add(19968);
				v106 = (fp as u64).wrapping_add(58880);
				i5eb1e57870d622e9(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v66, v69, true, v105.wrapping_sub(v106));
				v110 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v66.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				v115 = (fp as u64).wrapping_add(35840);
				v116 = (fp as u64).wrapping_add(41984);
				i7489e3539928ab5c(cx, fp.wrapping_add(38912), v101[0], v101[1], v113, v110[0], v110[1], v115.wrapping_sub(v116));
				v120 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v122 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v124 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v125 = (((v111 as u64)) as *const u32).read_unaligned();
				v126 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v125);
				v127 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v101) as u64 * 64)) as *const u32).read_unaligned();
				ic58e2279cbd72b55(cx, fp.wrapping_add(38912), v101[0], v101[1], v104[0], v104[1], v104[2], v104[3], v120[0], v120[1], v120[2], v120[3], 12u32, v120[0], v120[1], v120[2], v120[3], v127, v124[0], v124[1], v110[0], v110[1], v92[0], v92[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}


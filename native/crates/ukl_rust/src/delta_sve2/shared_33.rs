//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `phase_encruns`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i771a9339a6710c37(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v88: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v172: R<4>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v29 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v30 = add64(a0, splat64(248u64 as u64));
		v31 = add64(a0, splat64(316u64 as u64));
		v32 = lda_u32(v31, v1);
		v33 = add_r(v32, v28);
		v34 = (l64(v30)[first(&v1) & 7] as u64);
		v36 = eq64(v30, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = (fp as u64).wrapping_add(12544);
			v41 = (fp as u64).wrapping_add(22528);
			ib4e6292c0a72103e(cx, fp.wrapping_add(17408), v1, v30, v33, splat(0u32 as u32), splat(0u32 as u32), v40.wrapping_sub(v41));
			break 'b3;
		} else {
			v45 = (fp as u64).wrapping_add(12544);
			v46 = (fp as u64).wrapping_add(22528);
			ied941ecc45298368(cx, fp.wrapping_add(17408), v1, v34, v33, 0u32, 0u32, v45.wrapping_sub(v46));
			break 'b3;
		}
	}
	'b6: {
		v51 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v52 = mul_r(splat(4u32 as u32), v28);
		v53 = add64(a0, splat64(312u64 as u64));
		v54 = lda_u32(v53, v1);
		v57 = add_r(v51, mul_r(v52, add_r(v54, splat(1u32 as u32))));
		v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v60 = mul_r(splat(8u32 as u32), v28);
		v61 = lda_u32(v53, v1);
		v63 = add_r(v59, mul_r(v60, v61));
		v65 = ceq_r(v29, splat(0u32 as u32));
		v66 = and_r(v1, v65);
		v67 = any(&v66);
		if v67 {
			v69 = lda_u64(v30, v66);
			v70 = lda_u64(v30, v66);
			v71 = lda_u32(v31, v66);
			v72 = add_r(v71, v28);
			v73 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v30), &v66, 104);
			v75 = fla((fp as u64).wrapping_add(17448), 104);
			v76 = ld_u32(((fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v77 = fla((fp as u64).wrapping_add(17504), 104);
			v78 = ld_u32(((fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v88 = lda_u32_o(add64(v70, cat_w(add_r(add_r(v76, mul_r(add_r(mul_r(add_r(mul_r(v72, v78), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v66);
			v92 = add64(v69, cat_w(add_r(v57, mul_r(splat(4u32 as u32), v88)), R([vdupq_n_u32(0); 2])));
			v93 = lda_u32(v53, v66);
			sta_u32_o(v92, v66, v93);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v97 = mul_r(v29, splat(128u32 as u32));
	v98 = lda_u32(v53, v1);
	v99 = add_r(v97, splat(128u32 as u32));
	v101 = clt_r(v98, v99);
	v102 = bic_r(v1, v101);
	v103 = bsl_r(v102, v99, v98);
	v105 = cge_r(v97, v103);
	v106 = and_r(v1, v105);
	v107 = bic_r(v1, v106);
	v108 = any(&v107);
	if v108 {
		'b11: {
			v110 = lda_u64(v30, v107);
			v111 = lda_u32(v31, v107);
			v112 = add_r(v111, v28);
			v113 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v30), &v107, 104);
			v115 = fla((fp as u64).wrapping_add(17444), 104);
			v116 = ld_u32(((fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v117 = fla((fp as u64).wrapping_add(17496), 104);
			v118 = ld_u32(((fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v128 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(add_r(mul_r(add_r(mul_r(v112, v118), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
			v130 = cgt_r(v97, splat(0u32 as u32));
			v131 = and_r(v107, v130);
			v132 = bic_r(v107, v130);
			v133 = any(&v131);
			if v133 {
				v136 = fla((fp as u64).wrapping_add(12544), 32);
				v138 = i4cd0015e7dde5822(cx, fp.wrapping_add(17408), v131, a0, v136, sub_r(v97, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v132, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v107, v97, v142, v128);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v103);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = fla((fp as u64).wrapping_add(12544), 32);
						v157 = i4cd0015e7dde5822(cx, fp.wrapping_add(17408), v152, a0, v156, v145);
						v158 = ceq_r(v145, splat(0u32 as u32));
						v161 = orr_r(v158, ne64(v157, v146));
						v162 = and_r(v152, v161);
						v163 = any(&v162);
						if v163 {
							v166 = lda_u64(v30, v162);
							sta_u32(add64(v166, cat_w(add_r(v57, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v162, v145);
							v172 = lda_u64(v30, v162);
							sta_u64(add64(v172, cat_w(add_r(v63, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v162, v157);
							v179 = bsl_r(v162, add_r(v147, splat(1u32 as u32)), v147);
							v182 = v179;
							break 'b19;
						} else {
							v182 = v147;
							break 'b19;
						}
					}
					v183 = bsl_w(v152, v157, v146);
					v184 = bic_r(v152, v106);
					v185 = any(&v184);
					if v185 {
						v187 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v184, v187, v183, v182);
						continue 'l12;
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
}

/// `chains_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7750ebf852233135(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(44544);
	i9c8e94a77e689ade(cx, fp.wrapping_add(27648), v5, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(27648), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(27648), v5, v58);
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
				v108 = i4226138c877007b4(cx, fp.wrapping_add(27648), v101, v77, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v92, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
				v110 = ceq_r(v108, R([vdupq_n_u32(0); 2]));
				v111 = and_r(v101, v110);
				v112 = orr_r(v100, v111);
				v113 = bic_r(v101, v112);
				v114 = any(&v113);
				if v114 {
					v117 = (fp as u64).wrapping_add(19968);
					v118 = (fp as u64).wrapping_add(42496);
					i53fa0114472c34ed(cx, fp.wrapping_add(27648), v113, v51, v69, v117.wrapping_sub(v118));
					v121 = fla((fp as u64).wrapping_add(19968), 216);
					v122 = (l64(v121)[first(&v113) & 7] as u64);
					core::ptr::copy((v122 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
					v125 = (((v66.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v126 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v113, v51, v125);
					ie0ea11b966d8f2af(cx, fp.wrapping_add(27648), v113, v117, v126, v92);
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

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i77822cb05ef9960a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v18: R<2>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v132: u32;
	let mut v175: R<2>;
	let mut v156: u32;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v172: u32;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v184: R<2>;
	let mut v189: bool;
	let mut v251: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v192: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v208: u32;
	let mut v230: u32;
	let mut v236: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v273: bool;
	let mut v378: u32;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v286: bool;
	let mut v282: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v299: u32;
	let mut v302: u32;
	let mut v370: R<2>;
	let mut v375: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v361: u32;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v338: u64;
	let mut v343: R<4>;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v353: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(42496);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25600), v18, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v18) & 7] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = ia215259217eebe44(cx, fp.wrapping_add(25600), v18, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i6506bd37c82c5674(cx, fp.wrapping_add(25600), v18, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v18, v110);
			v112 = bic_r(v18, v111);
			v113 = any(&v112);
			if v113 {
				'b14: {
					v116 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v117 = if4d177b29973b08b(cx, fp.wrapping_add(25600), v112, v65, v116);
					v119 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v120 = if4d177b29973b08b(cx, fp.wrapping_add(25600), v112, v65, v119);
					v122 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v123 = if4d177b29973b08b(cx, fp.wrapping_add(25600), v112, v65, v122);
					v125 = (((v117.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v127 = (((v117.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v127)) {
							v130 = 0u32;
							'l15: loop {
								v132 = v125.wrapping_add(8u32.wrapping_mul(v130));
								(((v117.wrapping_add(((v132 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v117.wrapping_add(((v132.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v113 {
									v156 = v130.wrapping_add(1u32);
									if v113 {
										if ((v156 < v127)) {
											v130 = v156;
											continue 'l15;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v141 = v117.wrapping_add(476u64);
					v143 = (((v117.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
					v144 = i39fc7e589ebd9b88(cx, fp.wrapping_add(25600), v112, v117, v143);
					(((v141 as u64)) as *mut u32).write_unaligned(v144);
					v146 = v117.wrapping_add(496u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = v117.wrapping_add(452u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v149)) {
							(v164, v165, v166) = (v112, 0u32, splat(v147 as u32));
							'l25: loop {
								'b34: {
									v172 = (((base_on(&v164, (v120.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v165)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										v184 = v166;
										break 'b34;
									} else {
										v189 = any(&v164);
										if v189 {
											v192 = (((v117.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
											v197 = (((v117.wrapping_add(((v192.wrapping_add(4u32.wrapping_mul(v165)) as u64))) as u64)) as *const u32).read_unaligned();
											v201 = (((v117.wrapping_add(((v197.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v203 = cgt_r(splat(v201 as u32), v166);
											v204 = and_r(v164, v203);
											v205 = bsl_r(v204, splat(v201 as u32), v166);
											v184 = v205;
											break 'b34;
										} else {
											v184 = v166;
											break 'b34;
										}
									}
								}
								v185 = bic_r(v164, v111);
								v186 = any(&v185);
								if v186 {
									v208 = v165.wrapping_add(1u32);
									if v186 {
										if ((v208 < v149)) {
											(v164, v165, v166) = (v185, v208, v184);
											continue 'l25;
										} else {
											v175 = v184;
											break 'b22;
										}
									} else {
										v175 = v184;
										break 'b22;
									}
								} else {
									v175 = v184;
									break 'b22;
								}
							}
						} else {
							v175 = splat(v147 as u32);
							break 'b22;
						}
					} else {
						v175 = splat(v147 as u32);
						break 'b22;
					}
				}
				v176 = bic_r(v112, v111);
				v177 = any(&v176);
				if v177 {
					'b39: {
						(((v146 as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v176)] as u32));
						v217 = (((v148 as u64)) as *const u32).read_unaligned();
						v219 = 336u32.wrapping_add(1704u32.wrapping_mul(v217));
						v220 = (((v148 as u64)) as *const u32).read_unaligned();
						v222 = v219.wrapping_add(4u32.wrapping_mul(v220));
						v224 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v177 {
							if ((0u32 < v224)) {
								(v227, v228, v229) = (v176, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v230 = 8u32.wrapping_mul(v228);
										v236 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v242 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v248 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v242 != 4294967295u32)) {
											v266 = v242;
											break 'b51;
										} else {
											v266 = v248;
											break 'b51;
										}
									}
									'b54: {
										if ((v236 == 0u32)) {
											v260 = v229;
											break 'b54;
										} else {
											if ((v266 == 4294967295u32)) {
												v260 = v229;
												break 'b54;
											} else {
												v273 = any(&v227);
												if v273 {
													(v277, v278, v279) = (v227, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v280 = any(&v277);
															if v280 {
																'b71: {
																	v286 = (v278 < v127);
																	if v286 {
																		v290 = bsl_r(v277, ceq_r(v279, R([vdupq_n_u32(0); 2])), splat(if v286 { u32::MAX } else { 0 }));
																		v293 = v290;
																		break 'b71;
																	} else {
																		v293 = splat(if v286 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v294 = v293;
																v295 = and_r(v277, v294);
																v296 = any(&v295);
																if v296 {
																	'b80: {
																		v299 = v125.wrapping_add(8u32.wrapping_mul(v278));
																		v302 = (((v117.wrapping_add(((v299 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v302 != v236)) {
																			v308 = v279;
																			break 'b80;
																		} else {
																			if v296 {
																				'b88: {
																					v315 = (((v117.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v316 = v315.wrapping_shr(16u32 as u32);
																					if v296 {
																						(v319, v320, v321, v322) = (v295, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b91: {
																								if ((((v316.wrapping_shr(v320 as u32) & 1u32)) != 0u32)) {
																									v338 = (v320 as u64);
																									v343 = bsl_w(v319, orr_r(v322, shlv64(splat64(v338 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v321), R([vdupq_n_u32(0); 2]))), splat(63)))), v322);
																									v345 = bsl_r(v319, add_r(v321, splat(1u32 as u32)), v321);
																									(v348, v349) = (v345, v343);
																									break 'b91;
																								} else {
																									(v348, v349) = (v321, v322);
																									break 'b91;
																								}
																							}
																							v350 = bic_r(v319, v111);
																							v351 = any(&v350);
																							if v351 {
																								v353 = v320.wrapping_add(1u32);
																								if v351 {
																									if ((v353 < 16u32)) {
																										(v319, v320, v321, v322) = (v350, v353, v348, v349);
																										continue 'l87;
																									} else {
																										(v327, v328) = (v349, v348);
																										break 'b88;
																									}
																								} else {
																									(v327, v328) = (v349, v348);
																									break 'b88;
																								}
																							} else {
																								(v327, v328) = (v349, v348);
																								break 'b88;
																							}
																						}
																					} else {
																						(v327, v328) = (splat64(0u64 as u64), splat(0u32 as u32));
																						break 'b88;
																					}
																				}
																				v329 = bic_r(v295, v111);
																				v330 = (l64(v327)[first(&v329) & 7] as u64);
																				v331 = (words2(v328)[first(&v329) & 7] as u32);
																				v332 = i69553a1b6a35c5ed(cx, fp.wrapping_add(25600), v329, v65, v266, v330, v331);
																				v334 = bsl_r(v329, ceq_r(v332, R([vdupq_n_u32(0); 2])), v279);
																				v308 = v334;
																				break 'b80;
																			} else {
																				v308 = v279;
																				break 'b80;
																			}
																		}
																	}
																	v309 = bic_r(v295, v111);
																	v310 = any(&v309);
																	if v310 {
																		v361 = v278.wrapping_add(1u32);
																		(v277, v278, v279) = (v309, v361, v308);
																		continue 'l63;
																	} else {
																		v282 = v308;
																		break 'b70;
																	}
																} else {
																	v282 = v279;
																	break 'b70;
																}
															} else {
																v282 = v279;
																break 'b70;
															}
														}
														v283 = bic_r(v227, v111);
														v284 = any(&v283);
														if v284 {
															v364 = v282;
															v365 = and_r(v283, v364);
															v366 = any(&v365);
															if v366 {
																v370 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v229));
																{ let i = words2(v370); stj_u32(v365, splat(v236 as u32), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v375 = bsl_r(v365, add_r(v229, splat(1u32 as u32)), v229);
																v260 = v375;
																break 'b54;
															} else {
																v260 = v229;
																break 'b54;
															}
														} else {
															v260 = v229;
															break 'b54;
														}
													}
												} else {
													v260 = v229;
													break 'b54;
												}
											}
										}
									}
									v261 = bic_r(v227, v111);
									v262 = any(&v261);
									if v262 {
										v378 = v228.wrapping_add(1u32);
										if v262 {
											if ((v378 < v224)) {
												(v227, v228, v229) = (v261, v378, v260);
												continue 'l42;
											} else {
												v251 = v260;
												break 'b39;
											}
										} else {
											v251 = v260;
											break 'b39;
										}
									} else {
										v251 = v260;
										break 'b39;
									}
								}
							} else {
								v251 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v251 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v252 = bic_r(v176, v111);
					v253 = any(&v252);
					if v253 {
						(((v120.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v251)[last(&v252)] as u32));
						return ;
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
	}
}

/// `rr_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i778d509808439d3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<4>, a4: R<4>, a5: u64, a6: u64, a7: u64) {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 176);
	stj_u64(v1, add64(splat64(a0 as u64), a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 176)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 176);
	stj_u64(v1, add64(splat64(a2 as u64), a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 176)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 176);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 176)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 176);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 176)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 176)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 176);
	if67d16dac7c02bda(cx, fp.wrapping_add(13312), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 176);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 176);
	return ;
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i77b0a71bc8aefe18(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i77df0ca5e3ec0384(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78011a369977b97f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i11722694dbd53e5b(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `runs_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78594cf99bfd11ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = i16ac204cdd657e7e(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = i16ac204cdd657e7e(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `text_utf8`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i785d6566d5fa0da2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `runs_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78a1fd20889a1fe0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v183: R<2>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v221: bool;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v317: R<2>;
	let mut v179: u32;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v295: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i310f73a8bcc72b8f(cx, fp.wrapping_add(4608), v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v63 = { let mut b = bits(&v56); let mut o = [0; 8]; if b != 0 { let a = l64(v62);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let mut b = bits(&v66); let mut o = [0; 8]; if b != 0 { let a = l64(v62); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = ib9f2d21b0b6afccf(cx, fp.wrapping_add(4608), v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32_o(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v153 = add64(a0, v144);
											v154 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v148, a0, a1, splat(v131 as u32));
											v162 = add64(v153, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v164 = { let mut b = bits(&v148); let mut o = [0; 8]; if b != 0 { let a = l64(v162); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v144, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v164);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v179 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v179);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v183 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v219, v220) = (v127, 0u32);
						'l22: loop {
							v221 = any(&v219);
							if v221 {
								v224 = clt_r(splat(v220 as u32), v183);
								v225 = and_r(v219, v224);
								v226 = any(&v225);
								if v226 {
									'b38: {
										v229 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v225, a0, a1, splat(v220 as u32));
										v230 = v229;
										v234 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v220) as u64)) as u64)), v225);
										v236 = ceq_r(v234, splat(1u32 as u32));
										v237 = v230;
										v239 = eor_r(v237, splat64(9223372036854775808u64 as u64));
										v240 = v236;
										v241 = bic_r(v225, v240);
										v242 = lo::<2, 4>(v239);
										v246 = bsl_r(v241, eor_r(((lo::<2, 4>(v237))), splat(2147483648u32 as u32)), v242);
										v249 = bsl_r(v241, splat(0u32 as u32), (lo::<2, 4>(shr64(v239, (32u64 as u32) % 64))));
										v250 = add64(a0, splat64(776u64 as u64));
										v253 = add64(v250, splat64(((16u32.wrapping_mul(v220) as u64)) as u64));
										v254 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v253);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v256 = clt_r(v246, v254);
										v257 = and_r(v225, v256);
										v258 = any(&v257);
										if v258 {
											{ let mut b = bits(&v257); if b != 0 { let a = l64(v253); let xs = words2(v246);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v264 = add64(v253, splat64(4u64 as u64));
										v265 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v264);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v267 = cgt_r(v246, v265);
										v268 = and_r(v225, v267);
										v269 = any(&v268);
										if v269 {
											{ let mut b = bits(&v268); if b != 0 { let a = l64(v264); let xs = words2(v246);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v274 = add64(v253, splat64(8u64 as u64));
										v275 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v274);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v277 = clt_r(v249, v275);
										v278 = and_r(v225, v277);
										v279 = any(&v278);
										if v279 {
											{ let mut b = bits(&v278); if b != 0 { let a = l64(v274); let xs = words2(v249);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v284 = add64(v253, splat64(12u64 as u64));
										v285 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v284);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v287 = cgt_r(v249, v285);
										v288 = and_r(v225, v287);
										v289 = any(&v288);
										if v289 {
											{ let mut b = bits(&v288); if b != 0 { let a = l64(v284); let xs = words2(v249);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v226 {
										v295 = v220.wrapping_add(1u32);
										(v219, v220) = (v225, v295);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v187 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v189 = add64(a0, v187);
					v192 = add64(v189, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v194 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = l64(v192); let xs = words2(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v197 = v194;
					v198 = ceq_r(v197, splat((0i64 as i32) as u32));
					v201 = and_r(v198, cne_r(a2, splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v203 = bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v204 = cne_r(v197, splat((0i64 as i32) as u32));
					v208 = and_r(v204, ceq_r(add_r(v197, a2), splat((0i64 as i32) as u32)));
					v209 = bic_r(v18, v208);
					v213 = sub_r(v203, bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v215 = cne_r(v213, splat((0i64 as i32) as u32));
					v216 = and_r(v18, v215);
					v217 = any(&v216);
					if v217 {
						v298 = add64(a0, splat64(644u64 as u64));
						{ let mut b = bits(&v216); if b != 0 { let a = l64(v298); let xs = words2(v213);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v304 = mul64(v44, sx64(a2));
				v305 = add64(a0, splat64(636u64 as u64));
				v306 = lo::<2, 4>(v304);
				v307 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = l64(v305); let xs = words2(v306);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = add64(a0, splat64(640u64 as u64));
				{ let mut b = bits(&v18); if b != 0 { let a = l64(v313); let xs = words2(add_r((lo::<2, 4>(shr64(v304, (32u64 as u32) % 64))), v312));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			}
		}
	} else {
		i8ee22d1ef5b4b91f(cx, fp.wrapping_add(0), v18, v38, a1, a2);
		return ;
	}
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78bc9797cd95a494(cx: Cx) {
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
	iadd3714363158ae4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78e5f4b3866cce9e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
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
			v11 = i1896d81dab67b68e(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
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
						ibf84db66cec597e9(cx, fp.wrapping_add(9728), v14, a0, v11, v29.wrapping_sub(v30));
						break 'b8;
					} else {
						v34 = (fp as u64).wrapping_add(6400);
						v35 = (fp as u64).wrapping_add(18432);
						i65c45821d81e97ad(cx, fp.wrapping_add(9728), v14, v22, v11, v34.wrapping_sub(v35));
						break 'b8;
					}
				}
				v39 = iea48586d9fa216dc(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v40 = bsl_r(v14, v39, v12);
				v19 = v40;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i11d5c36aac997253(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `house_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7936eea588e683af(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v125: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v130: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u32;
	let mut v144: u64;
	let mut v148: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v36, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v36) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v95 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v96 = ia215259217eebe44(cx, fp.wrapping_add(20480), v36, a27);
	if ((v96 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v100 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v36, v96);
			v104 = a1.wrapping_add((((v96.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v107 = a2.wrapping_add(((v96.wrapping_mul(v85) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = a4.wrapping_add(v113);
			v115 = a5.wrapping_add(v113);
			v117 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v118 = (v117 != 0u32);
			if v118 {
				v125 = v118;
				break 'b5;
			} else {
				v122 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v123 = (v122 != 0u32);
				v125 = v123;
				break 'b5;
			}
		}
		if v125 {
			return ;
		} else {
			v130 = add_r(splat(a27.wrapping_sub(v100).wrapping_mul(8u32) as u32), a28);
			v135 = (((v114.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v137 = cge_r(v130, splat(v135 as u32));
			v138 = and_r(v36, v137);
			v139 = bic_r(v36, v138);
			v140 = any(&v139);
			if v140 {
				v143 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v143);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v139, v144, v107.wrapping_add(16u64), 16u32);
				v148 = (((v107.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v154 = v104.wrapping_add(8u64);
					v155 = (((v154 as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v155);
					(((v156.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v159 = (((v154 as u64)) as *const u32).read_unaligned();
					v160 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v159);
					(((v160.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v163 = (((v154 as u64)) as *const u32).read_unaligned();
					v164 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v163);
					(((v164.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v167 = (((v154 as u64)) as *const u32).read_unaligned();
					v168 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v167);
					(((v168.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v154 as u64)) as *const u32).read_unaligned();
					v172 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v171);
					(((v172.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v154 as u64)) as *const u32).read_unaligned();
					v176 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v175);
					(((v176.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v154 as u64)) as *const u32).read_unaligned();
					v180 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v179);
					(((v180.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v154 as u64)) as *const u32).read_unaligned();
					v184 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v183);
					(((v184.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v154 as u64)) as *const u32).read_unaligned();
					v188 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v187);
					(((v188.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v191 = (((v154 as u64)) as *const u32).read_unaligned();
					v192 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v191);
					(((v192.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v195 = (((v154 as u64)) as *const u32).read_unaligned();
					v196 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v195);
					(((v196.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v154 as u64)) as *const u32).read_unaligned();
					v200 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v199);
					(((v200.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v154 as u64)) as *const u32).read_unaligned();
					v204 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v203);
					(((v204.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v207 = (((v154 as u64)) as *const u32).read_unaligned();
					v208 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v207);
					(((v208.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v211 = (((v154 as u64)) as *const u32).read_unaligned();
					v212 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v211);
					(((v212.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v215 = (((v154 as u64)) as *const u32).read_unaligned();
					v216 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v215);
					(((v216.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v154 as u64)) as *const u32).read_unaligned();
					v220 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v219);
					(((v220.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v154 as u64)) as *const u32).read_unaligned();
					v224 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v223);
					(((v224.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v154 as u64)) as *const u32).read_unaligned();
					v228 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v227);
					(((v228.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v154 as u64)) as *const u32).read_unaligned();
					v232 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v231);
					(((v232.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v154 as u64)) as *const u32).read_unaligned();
					v236 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v235);
					(((v236.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v154 as u64)) as *const u32).read_unaligned();
					v240 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v239);
					(((v240.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v154 as u64)) as *const u32).read_unaligned();
					v244 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v243);
					(((v244.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v154 as u64)) as *const u32).read_unaligned();
					v248 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v247);
					(((v248.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v154 as u64)) as *const u32).read_unaligned();
					v252 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v251);
					(((v252.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v154 as u64)) as *const u32).read_unaligned();
					v256 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v255);
					(((v256.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v154 as u64)) as *const u32).read_unaligned();
					v260 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v259);
					(((v260.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v154 as u64)) as *const u32).read_unaligned();
					v264 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v263);
					(((v264.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v154 as u64)) as *const u32).read_unaligned();
					v268 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v267);
					(((v268.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v154 as u64)) as *const u32).read_unaligned();
					v272 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v271);
					(((v272.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v154 as u64)) as *const u32).read_unaligned();
					v276 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v275);
					(((v276.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v154 as u64)) as *const u32).read_unaligned();
					v280 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v279);
					(((v280.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v154 as u64)) as *const u32).read_unaligned();
					v284 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v283);
					v285 = (((v154 as u64)) as *const u32).read_unaligned();
					v286 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v139, v95, v285);
					v288 = (((v286.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v139, v284, v288);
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

/// `enc_sizes`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i794d5d40f880eff3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v9: R<2>;
	let mut v19: u64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v46: i64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: i64;
	let mut v52: u32;
	let mut v54: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: bool;
	let mut v64: bool;
	let mut v62: bool;
	let mut v65: u64;
	let mut v69: i64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u32;
	let mut v96: i64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: i64;
	let mut v123: i64;
	let mut v125: bool;
	let mut v126: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: i64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v139: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: bool;
	let mut v162: u64;
	let mut v170: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v181: u64;
	let mut v174: u64;
	let mut v179: u64;
	let mut v184: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v195: u64;
	let mut v196: u64;
	let mut v201: u64;
	let mut v207: u64;
	let mut v208: u64;
	let mut v213: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v230: u64;
	'b3: {
		v9 = k;
		v19 = 0u64;
		v43 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0 as u64)) as *const i64).read_unaligned();
		v46 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v47 = a0.wrapping_add(40u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v52 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v56 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v57 = (fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v57 as u64) as *mut u8, 88);
		v59 = (v43 == 0u32);
		if v59 {
			v64 = v59;
			break 'b3;
		} else {
			v62 = (v44 == v46);
			v64 = v62;
			break 'b3;
		}
	}
	'b6: {
		v65 = v57.wrapping_add(96u64);
		if v59 {
			v69 = (0i64 as i64);
			break 'b6;
		} else {
			v69 = v44;
			break 'b6;
		}
	}
	v70 = (fp as u64).wrapping_add(11008);
	v71 = (fp as u64).wrapping_add(26112);
	ia22b85204d4c8760(cx, fp.wrapping_add(23552), v9, v43, v69, v70.wrapping_sub(v71));
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 64);
	if v64 {
		v76 = (fp as u64).wrapping_add(15360);
		v77 = a2.wrapping_add(v76);
		v78 = v77.wrapping_add(0u64);
		v79 = v57.wrapping_add(0u64);
		core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 88);
		v81 = v77.wrapping_add(96u64);
		core::ptr::copy((v65 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
		(((v77.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v64 as u8));
		v85 = (v19 as u32);
		(((v77.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v85);
		(((v77.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v85);
		(((v77.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v85);
		(((v77.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v85);
		(((v77.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v85);
		v96 = (v19 as i64);
		(((v77.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v96);
		(((v77.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v19);
		(((v77.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v19);
		return ;
	} else {
		'b13: {
			v114 = a0.wrapping_add(56u64);
			v115 = (fp as u64).wrapping_add(13824);
			v116 = (fp as u64).wrapping_add(25088);
			i8ce18f65f18d0c9f(cx, fp.wrapping_add(23552), v9, v114, v47, v115.wrapping_sub(v116));
			v120 = (((v115.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v122 = (((v115.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v123 = (v48 as i64);
			v125 = (v123.wrapping_shr((63i64 as i64) as u32) == v50);
			v126 = (!0u64);
			if ((v122 == (0i64 as i64))) {
				if v125 {
					v131 = (v120.leading_zeros() as u64);
					v133 = 64u32.wrapping_sub(((v131 as u32)));
					v134 = (v43 as u64);
					v139 = v134.wrapping_mul(((v133 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(v142, v143, v144) = (v139, v133, v123);
					break 'b13;
				} else {
					(v142, v143, v144) = (v126, 64u32, (0i64 as i64));
					break 'b13;
				}
			} else {
				(v142, v143, v144) = (v126, 64u32, (0i64 as i64));
				break 'b13;
			}
		}
		'b16: {
			v145 = (v46 as u64);
			v146 = (v44 as u64);
			v148 = (v145.wrapping_sub(v146).leading_zeros() as u64);
			v150 = 64u32.wrapping_sub(((v148 as u32)));
			v151 = (v43 as u64);
			v152 = (v150 as u64);
			v156 = v151.wrapping_mul(v152).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v157 = (v151.leading_zeros() as u64);
			v159 = 64u32.wrapping_sub(((v157 as u32)));
			v160 = (v52 > a1);
			if v160 {
				v162 = v126.checked_div(4u64).unwrap_or(0);
				v170 = v162;
				break 'b16;
			} else {
				v168 = (((((v52 as u64)).wrapping_mul(v152)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v170 = v168;
				break 'b16;
			}
		}
		'b19: {
			if v160 {
				v172 = v126.checked_div(4u64).unwrap_or(0);
				v181 = v172;
				break 'b19;
			} else {
				v174 = (v52 as u64);
				v179 = v174.wrapping_mul(((v159 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v181 = v179;
				break 'b19;
			}
		}
		'b22: {
			v184 = v43.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v187 = ((((v54 as u64)).wrapping_sub(v146)).leading_zeros() as u64);
			v189 = 64u32.wrapping_sub(((v187 as u32)));
			v190 = (v56.leading_zeros() as u64);
			v193 = 7u32.wrapping_add(64u32.wrapping_sub(((v190 as u32))));
			v195 = v56.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			v196 = (v184 as u64);
			v201 = v196.wrapping_mul(((v189 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v207 = v201.wrapping_add(v196.wrapping_mul(((v193 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v208 = v170.wrapping_add(v181);
			if ((v208 < v156)) {
				v213 = v208;
				break 'b22;
			} else {
				v213 = v156;
				break 'b22;
			}
		}
		'b25: {
			if ((v142 < v213)) {
				v218 = v142;
				break 'b25;
			} else {
				v218 = v213;
				break 'b25;
			}
		}
		'b28: {
			v219 = v195.wrapping_add(v207);
			if ((v219 < v218)) {
				v224 = v219;
				break 'b28;
			} else {
				v224 = v218;
				break 'b28;
			}
		}
		v225 = (fp as u64).wrapping_add(15360);
		v226 = a2.wrapping_add(v225);
		v227 = v226.wrapping_add(0u64);
		v228 = v57.wrapping_add(0u64);
		core::ptr::copy((v228 as u64) as *const u8, (v227 as u64) as *mut u8, 88);
		v230 = v226.wrapping_add(96u64);
		core::ptr::copy((v65 as u64) as *const u8, (v230 as u64) as *mut u8, 64);
		(((v226.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v64 as u8));
		(((v226.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v150);
		(((v226.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v159);
		(((v226.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v189);
		(((v226.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v193);
		(((v226.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v143);
		(((v226.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v144);
		(((v226.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v156);
		(((v226.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v170);
		(((v226.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v181);
		(((v226.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v195);
		(((v226.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v207);
		(((v226.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v142);
		(((v226.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v224);
		return ;
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a4cd8f0444bad92(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = lda_u8(add64(a0, cat_w(v17, R([vdupq_n_u32(0); 2]))), v29);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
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
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a57b2a53e239b82(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i2b0e86c58884f0fd(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i13b77bae45dcdda5(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = if35724f822ef72fe(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = ie525a346a10ab1a2(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wv_proposed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a5a2fa7a6c428e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v182: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v184: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v185: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v271: u64;
	let mut v272: u64;
	let mut v281: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a4)[first(&v2) & 7] as u64);
		v30 = eq64(a4, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v2);
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v2);
				v42 = lda_u32_o(add64(v38, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v43 = i7baeab61bf5819cd(cx, fp.wrapping_add(63488), v2, v36, v42);
				v44 = lda_u64(v37, v2);
				v48 = lda_u32_o(add64(v44, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v50 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v48.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
				v51 = lda_u64(v37, v2);
				v52 = lda_u64(v35, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u64(v37, v2);
				v58 = cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(v56, v58), v2);
				v61 = (l64(v51)[first(&v2) & 7] as u64);
				v63 = eq64(v51, splat64(v61 as u64));
				v64 = bic_r(v2, v63);
				v65 = orr_r(v27, v64);
				v66 = (l64(v52)[first(&v2) & 7] as u64);
				v68 = eq64(v52, splat64(v66 as u64));
				v69 = bic_r(v2, v68);
				v70 = orr_r(v65, v69);
				v71 = (l64(v54)[first(&v2) & 7] as u64);
				v73 = eq64(v54, splat64(v71 as u64));
				v74 = bic_r(v2, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v2) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v2, v78);
				v80 = orr_r(v75, v79);
				v81 = any(&v80);
				if v81 {
					v87 = (fp as u64).wrapping_add(11008);
					v88 = (fp as u64).wrapping_add(82432);
					i646b882dc6cc9f25(cx, fp.wrapping_add(63488), v2, a0, v51, v52, v54, v55, v60, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v87.wrapping_sub(v88));
					break 'b6;
				} else {
					v92 = (fp as u64).wrapping_add(11008);
					v93 = (fp as u64).wrapping_add(82432);
					i5c9dcc5b784dfa5c(cx, fp.wrapping_add(63488), v2, v24, v61, v66, v71, v76, v60, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v92.wrapping_sub(v93));
					break 'b6;
				}
			}
			v97 = fla((fp as u64).wrapping_add(11008), 280);
			v98 = lda_u64(v53, v2);
			v99 = lda_u64(v53, v2);
			v101 = lda_u32_o(add64(v99, splat64(324u64 as u64)), v2);
			v108 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v101, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v110 = i3cd481cea045583a(cx, fp.wrapping_add(63488), v2, v97, a1, v43, v50, v108);
			v112 = ceq_r(v110, splat(4294967295u32 as u32));
			v113 = and_r(v2, v112);
			v114 = bic_r(v2, v113);
			v115 = any(&v114);
			if v115 {
				v117 = ceq_r(v50, splat(4u32 as u32));
				v118 = lda_u64(v35, v114);
				v125 = lda_u32_o(add64(v118, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v114);
				v126 = ceq_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v117, v126);
				v129 = and_r(v114, v128);
				v130 = orr_r(v113, v129);
				v131 = bic_r(v114, v130);
				v132 = any(&v131);
				if v132 {
					'b15: {
						v135 = v117;
						v136 = and_r(v131, v135);
						v137 = bic_r(v131, v135);
						v138 = any(&v136);
						if v138 {
							v141 = v126;
							v142 = bic_r(v136, v141);
							v143 = any(&v142);
							if v143 {
								'b19: {
									v157 = fla((fp as u64).wrapping_add(69376), 80);
									v158 = (l64(a0)[first(&v142) & 7] as u64);
									v160 = eq64(a0, splat64(v158 as u64));
									v161 = bic_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = (fp as u64).wrapping_add(69376);
										v166 = (fp as u64).wrapping_add(81408);
										ibf84db66cec597e9(cx, fp.wrapping_add(72704), v142, a0, v125, v165.wrapping_sub(v166));
										break 'b19;
									} else {
										v170 = (fp as u64).wrapping_add(69376);
										v171 = (fp as u64).wrapping_add(81408);
										i65c45821d81e97ad(cx, fp.wrapping_add(72704), v142, v158, v125, v170.wrapping_sub(v171));
										break 'b19;
									}
								}
								v176 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v177 = bsl_r(v142, v176, splat(0u32 as u32));
								v146 = v177;
								break 'b15;
							} else {
								v146 = splat(0u32 as u32);
								break 'b15;
							}
						} else {
							v146 = splat(v22 as u32);
							break 'b15;
						}
					}
					v147 = bsl_r(v137, splat(0u32 as u32), v146);
					v148 = fla((fp as u64).wrapping_add(29952), 368);
					v149 = fla((fp as u64).wrapping_add(41728), 368);
					v150 = (fp as u64).wrapping_add(41728);
					v151 = (fp as u64).wrapping_add(98304);
					id85f63a3d7267efe(cx, fp.wrapping_add(63488), v131, v97, a1, a3, v43, v110, v150.wrapping_sub(v151));
					cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41728), &v131, 368);
					v155 = i00c399487507e71c(cx, fp.wrapping_add(63488), v131, v148);
					(v179, v180, v181) = (v131, v155, splat(0u32 as u32));
					'l18: loop {
						'b24: {
							v182 = any(&v179);
							if v182 {
								v188 = cne_r(v180, splat(4294967295u32 as u32));
								v189 = and_r(v179, v188);
								v190 = any(&v189);
								if v190 {
									'b29: {
										v193 = and_r(v189, v135);
										v194 = any(&v193);
										if v194 {
											'b30: {
												v197 = cge_r(v180, v147);
												v198 = v197;
												v199 = bic_r(v193, v198);
												v200 = any(&v199);
												if v200 {
													v210 = i78e5f4b3866cce9e(cx, fp.wrapping_add(63488), v199, a0, v125, v180);
													v212 = bsl_r(v199, ceq_r(v210, R([vdupq_n_u32(0); 2])), v197);
													v215 = v212;
													break 'b30;
												} else {
													v215 = v197;
													break 'b30;
												}
											}
											v216 = bsl_r(v193, v215, v117);
											v203 = v216;
											break 'b29;
										} else {
											v203 = v117;
											break 'b29;
										}
									}
									'b35: {
										v204 = v203;
										v205 = and_r(v189, v204);
										v206 = bic_r(v189, v205);
										v207 = bic_r(v206, v130);
										v208 = any(&v207);
										if v208 {
											v218 = i2b8f2a59d1c9bda0(cx, fp.wrapping_add(63488), v207, v97, a1, a3, v43, v110, v180);
											v220 = ceq_r(v218, R([vdupq_n_u32(0); 2]));
											v221 = and_r(v207, v220);
											v222 = orr_r(v205, v221);
											v223 = bic_r(v207, v222);
											v224 = bic_r(v223, v130);
											v225 = any(&v224);
											if v225 {
												'b40: {
													v232 = lda_u64(v37, v224);
													v233 = lda_u64(v35, v224);
													v234 = lda_u64(v53, v224);
													v235 = lda_u64(v37, v224);
													v237 = lda_u32(add64(v235, v58), v224);
													v238 = fla((fp as u64).wrapping_add(53760), 280);
													v239 = (l64(a0)[first(&v224) & 7] as u64);
													v241 = eq64(a0, splat64(v239 as u64));
													v242 = bic_r(v224, v241);
													v243 = (l64(v232)[first(&v224) & 7] as u64);
													v245 = eq64(v232, splat64(v243 as u64));
													v246 = bic_r(v224, v245);
													v247 = orr_r(v242, v246);
													v248 = (l64(v233)[first(&v224) & 7] as u64);
													v250 = eq64(v233, splat64(v248 as u64));
													v251 = bic_r(v224, v250);
													v252 = orr_r(v247, v251);
													v253 = (l64(v234)[first(&v224) & 7] as u64);
													v255 = eq64(v234, splat64(v253 as u64));
													v256 = bic_r(v224, v255);
													v257 = orr_r(v252, v256);
													v258 = (l64(v55)[first(&v224) & 7] as u64);
													v260 = eq64(v55, splat64(v258 as u64));
													v261 = bic_r(v224, v260);
													v262 = orr_r(v257, v261);
													v263 = any(&v262);
													if v263 {
														v266 = (fp as u64).wrapping_add(53760);
														v267 = (fp as u64).wrapping_add(82432);
														i646b882dc6cc9f25(cx, fp.wrapping_add(63488), v224, a0, v232, v233, v234, v55, splat(4294967295u32 as u32), a3, v43, v110, v180, v237, v266.wrapping_sub(v267));
														break 'b40;
													} else {
														v271 = (fp as u64).wrapping_add(53760);
														v272 = (fp as u64).wrapping_add(82432);
														i962222d9ce5a5083(cx, fp.wrapping_add(63488), v224, v239, v243, v248, v253, v258, splat(4294967295u32 as u32), a3, v43, v110, v180, v237, v271.wrapping_sub(v272));
														break 'b40;
													}
												}
												v277 = ifa9d8dcd86bfe726(cx, fp.wrapping_add(63488), v224, v238, a1, a2, false, a4, add_r(a5, v181));
												v279 = bsl_r(v224, add_r(v181, v277), v181);
												v228 = v279;
												break 'b35;
											} else {
												v228 = v181;
												break 'b35;
											}
										} else {
											v228 = v181;
											break 'b35;
										}
									}
									v229 = bic_r(v189, v130);
									v230 = any(&v229);
									if v230 {
										v281 = i00c399487507e71c(cx, fp.wrapping_add(63488), v229, v148);
										(v179, v180, v181) = (v229, v281, v228);
										continue 'l18;
									} else {
										v184 = v228;
										break 'b24;
									}
								} else {
									v184 = v181;
									break 'b24;
								}
							} else {
								v184 = v181;
								break 'b24;
							}
						}
						v185 = bsl_r(v131, v184, splat(0u32 as u32));
						v85 = v185;
						break 'b5;
					}
				} else {
					v85 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v85 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v83 = i2dad74586eec327e(cx, fp.wrapping_add(0), v2, v24, a1, a2, a3, v28, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a7000004b7d723e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
				v35 = { let mut b = bits(&v27); let mut o = [0; 8]; if b != 0 { let _ix = words2(v11); let _ab: u64 = 0u64.wrapping_add((v9 as u64)); let xs = words2(v19); let ys = words2(orr_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7aaf8cbbd88f8c3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v22: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v20: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v48: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v13, v14) = (0u32, 0u64);
			'l3: loop {
				v15 = (v13 as u64);
				v19 = (v14 | v15.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32));
				v20 = any(&v1);
				if v20 {
					v48 = v13.wrapping_add(1u32);
					if v20 {
						if ((v48 < a4)) {
							(v13, v14) = (v48, v19);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = 0u64;
			break 'b4;
		}
	}
	v23 = (fp as u64).wrapping_add(37632);
	v24 = (fp as u64).wrapping_add(91136);
	i2c2076e3ed4e1b37(cx, fp.wrapping_add(73216), v1, a0, a1, v23.wrapping_sub(v24));
	v27 = fla((fp as u64).wrapping_add(37936), 368);
	stj_u32(v1, splat(a4 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(37808), 368);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(37808)).wrapping_add(j as u64 * 368)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(37928), 368);
	stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(37928)).wrapping_add(j as u64 * 368)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(37912), 368);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(37920), 368);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(37920)).wrapping_add(j as u64 * 368)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(37632), 368);
	v38 = fla((fp as u64).wrapping_add(61440), 4);
	v40 = fla((fp as u64).wrapping_add(6912), 4);
	v42 = fla((fp as u64).wrapping_add(18944), 368);
	cpyb((fp as u64).wrapping_add(18944).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(37632), &v1, 368);
	return ;
}

/// `delta_group_scan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ab0585da0637198(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v30: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = (fp as u64).wrapping_add(2560);
					v25 = (fp as u64).wrapping_add(6656);
					i3781a9c4516f6cdc(cx, fp.wrapping_add(3584), v0, v23, a3, a4, a5, v24.wrapping_sub(v25));
					v28 = any(&v16);
					if v28 {
						v34 = fla((fp as u64).wrapping_add(2560), 8);
						v35 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v35), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v40 = fla((fp as u64).wrapping_add(2564), 8);
				v41 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v42 = add_r(v12, v41);
				v43 = any(&v0);
				if v43 {
					v45 = v11.wrapping_add(a4);
					if v43 {
						if ((v45 < a2)) {
							(v11, v12) = (v45, v42);
							continue 'l3;
						} else {
							v30 = v42;
							break 'b4;
						}
					} else {
						v30 = v42;
						break 'b4;
					}
				} else {
					v30 = v42;
					break 'b4;
				}
			}
		} else {
			v30 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ae1d3d9fffc9097(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i9468ed5e1c0f513e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7aeed43b560ec887(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v20 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla((fp as u64).wrapping_add(6400), 368);
			v12 = fla((fp as u64).wrapping_add(18176), 368);
			v13 = (fp as u64).wrapping_add(18176);
			v14 = (fp as u64).wrapping_add(61440);
			iaf37d91c2d03ad77(cx, fp.wrapping_add(30720), v0, a0, a1, 0u32, a2, 1u32, a3, v13.wrapping_sub(v14));
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
			v18 = i00c399487507e71c(cx, fp.wrapping_add(30720), v0, v11);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}


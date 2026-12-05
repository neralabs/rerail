//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_clear_inner`, called.
pub(super) unsafe fn ie387f561c604e30b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words2(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_own_set_chain`, called.
pub(super) unsafe fn ie3a1586fd71199a5(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
				v33 = lda_u32(add64(v29, splat64(324u64 as u64)), v3);
				v40 = lda_u32(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, v31), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v3);
				v43 = lda_u64(v41, v3);
				v44 = lda_u64(v41, v3);
				v46 = lda_u32(add64(v44, splat64(488u64 as u64)), v3);
				v51 = lda_u32(add64(v44, cat_w(add_r(v46, mul_r(splat(4u32 as u32), v40)), R([vdupq_n_u32(0); 2]))), v3);
				v55 = lda_u32(add64(v43, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v56 = i207960e22f088395(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v42, v40, v55);
				v57 = lda_u64(v41, v3);
				v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 2]))), v3);
				v61 = cne_r(v60, splat(6u32 as u32));
				v62 = v61;
				v63 = bic_r(v3, v62);
				v64 = any(&v63);
				if v64 {
					v70 = lda_u64(v41, v63);
					v74 = lda_u32(add64(v70, cat_w(add_r(v56, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v77 = bsl_r(v63, cne_r(and_r(v74, splat(16777216u32 as u32)), splat(0u32 as u32)), v61);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v61;
					break 'b6;
				}
			}
			v81 = v80;
			v82 = and_r(v3, v81);
			v83 = bic_r(v3, v82);
			v84 = any(&v83);
			if v84 {
				'b11: {
					v86 = add64(a0, splat64(184u64 as u64));
					v87 = lda_u64(v86, v83);
					v88 = lda_u64(v41, v83);
					v92 = lda_u32(add64(v88, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = i460ab4a4671f98b6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = iff40388d8cffea91(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
						v103 = bsl_r(v96, v102, splat(4294967295u32 as u32));
						v106 = v103;
						break 'b11;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v107 = cne_r(v106, splat(4294967295u32 as u32));
					v108 = v107;
					v109 = and_r(v83, v108);
					v110 = any(&v109);
					if v110 {
						v112 = lda_u64(v86, v109);
						v114 = lda_u32(add64(a0, splat64(236u64 as u64)), v109);
						v116 = add_r(mul_r(v114, splat(8u32 as u32)), v106);
						v118 = lda_u32(add64(v112, splat64(324u64 as u64)), v109);
						v124 = lda_u32(add64(v112, cat_w(add_r(add_r(v118, mul_r(splat(128u32 as u32), v116)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
						v126 = bsl_r(v109, cne_r(v124, splat(0u32 as u32)), v107);
						v129 = v126;
						break 'b14;
					} else {
						v129 = v107;
						break 'b14;
					}
				}
				v130 = bsl_r(v83, v129, splat(if false { u32::MAX } else { 0 }));
				v68 = v130;
				break 'b5;
			} else {
				v68 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v66 = ic5213d776d3f99a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `wv_run_walk`, called.
pub(super) unsafe fn ie3be313bed788a46(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v95: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v163: bool;
	let mut v150: R<2>;
	let mut v199: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v165: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v178: R<2>;
	let mut v184: R<2>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v253: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v243: R<2>;
	let mut v267: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	'b5: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v37 = (l64(a0)[first(&v4) & 7] as u64);
		v39 = eq64(a0, splat64(v37 as u64));
		v40 = bic_r(v4, v39);
		v41 = (l64(a4)[first(&v4) & 7] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v4, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
			v51 = lda_u32(add64(v49, splat64(360u64 as u64)), v4);
			v53 = ceq_r(v51, splat(0u32 as u32));
			v54 = and_r(v4, v53);
			v55 = bic_r(v4, v54);
			v56 = any(&v55);
			if v56 {
				v63 = lda_u64(add64(a0, splat64(224u64 as u64)), v55);
				v64 = add64(a0, splat64(208u64 as u64));
				v65 = fla((cx.fp as u64).wrapping_add(18944), 48);
				cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v64), &v55, 48);
				v67 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
				v68 = fla((cx.fp as u64).wrapping_add(18968), 48);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v55);
				v75 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v55, a0, v74);
				v76 = add64(a0, splat64(176u64 as u64));
				v77 = lda_u64(v76, v55);
				v78 = i96c9f3fae86acc1c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v55, v77, a1);
				v80 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v51));
				v83 = lda_u32(add64(v63, cat_w(v80, R([vdupq_n_u32(0); 2]))), v55);
				(v86, v87, v88, v89, v90, v91, v92) = (v55, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
				'l6: loop {
					'b11: {
						v93 = any(&v86);
						if v93 {
							v103 = clt_r(v87, v83);
							v106 = and_r(v103, ceq_r(v88, splat(4294967295u32 as u32)));
							v107 = and_r(v86, v106);
							v108 = any(&v107);
							if v108 {
								'b16: {
									v111 = bsl_r(v107, v80, v89);
									v112 = add_r(v111, splat(4u32 as u32));
									v113 = mul_r(splat(5u32 as u32), v87);
									v119 = lda_u32(add64(v63, cat_w(add_r(v112, mul_r(splat(4u32 as u32), add_r(v113, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v107);
									v120 = bsl_r(v107, v119, v90);
									v121 = ceq_r(v120, a2);
									v122 = v121;
									v123 = and_r(v107, v122);
									v124 = any(&v123);
									if v124 {
										v127 = bsl_r(v123, v80, v91);
										v128 = add_r(v127, splat(4u32 as u32));
										v134 = lda_u32(add64(v63, cat_w(add_r(v128, mul_r(splat(4u32 as u32), add_r(v113, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v123);
										v135 = bsl_r(v123, v134, v92);
										v137 = bsl_r(v123, ceq_r(v135, v78), v121);
										(v140, v141, v142) = (v137, v127, v135);
										break 'b16;
									} else {
										(v140, v141, v142) = (v121, v91, v92);
										break 'b16;
									}
								}
								v143 = v140;
								v144 = and_r(v107, v143);
								v145 = bsl_r(v144, v87, v88);
								v146 = bic_r(v107, v54);
								v147 = any(&v146);
								if v147 {
									v150 = bsl_r(v146, add_r(v87, splat(1u32 as u32)), v87);
									(v86, v87, v88, v89, v90, v91, v92) = (v146, v150, v145, v111, v120, v141, v142);
									continue 'l6;
								} else {
									v95 = v145;
									break 'b11;
								}
							} else {
								v95 = v88;
								break 'b11;
							}
						} else {
							v95 = v88;
							break 'b11;
						}
					}
					v97 = ceq_r(v95, splat(4294967295u32 as u32));
					v98 = and_r(v55, v97);
					v99 = orr_r(v54, v98);
					v100 = bic_r(v55, v99);
					v101 = any(&v100);
					if v101 {
						v155 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v158, v159, v160, v161, v162) = (v100, splat(0u32 as u32), splat(v13 as u32), v155, splat(v13 as u32));
						'l17: loop {
							'b24: {
								v163 = any(&v158);
								if v163 {
									v199 = lda_u64(v76, v158);
									v203 = lda_u32(add64(v199, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v158);
									v204 = bsl_r(v158, v203, v160);
									v206 = clt_r(v159, v204);
									v207 = and_r(v158, v206);
									v208 = any(&v207);
									if v208 {
										'b28: {
											v214 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v159.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v215 = and_r(v207, v214);
											v216 = any(&v215);
											if v216 {
												v223 = bsl_r(v215, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v159)))), v162);
												v224 = ic1c09fd5f8fb36e1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v215, a0, v223);
												v225 = v224;
												v229 = bsl_r(v215, mul_r(eor_r(v161, (lo::<2, 4>(v225))), splat(2246822519u32 as u32)), v161);
												v234 = bsl_r(v215, mul_r(eor_r(v229, (lo::<2, 4>(shr64(v225, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v161);
												(v237, v238) = (v234, v223);
												break 'b28;
											} else {
												(v237, v238) = (v161, v162);
												break 'b28;
											}
										}
										v239 = bic_r(v207, v99);
										v240 = any(&v239);
										if v240 {
											v243 = bsl_r(v239, add_r(v159, splat(1u32 as u32)), v159);
											(v158, v159, v160, v161, v162) = (v239, v243, v204, v237, v238);
											continue 'l17;
										} else {
											v165 = v237;
											break 'b24;
										}
									} else {
										v165 = v161;
										break 'b24;
									}
								} else {
									v165 = v161;
									break 'b24;
								}
							}
							v167 = eor_r(v165, R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v169 = lda_u32(add64(v75, splat64(344u64 as u64)), v100);
							v170 = sub_r(v169, splat(1u32 as u32));
							v171 = add_r(v80, splat(4u32 as u32));
							v172 = mul_r(splat(5u32 as u32), v95);
							v178 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v100);
							v184 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v100);
							v190 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v100);
							v197 = lda_u32(add64(v63, cat_w(add_r(v184, mul_r(splat(4u32 as u32), and_r(v167, sub_r(v190, splat(1u32 as u32))))), R([vdupq_n_u32(0); 2]))), v100);
							(v246, v247, v248, v249, v250, v251, v252) = (v100, v197, splat(v35 as u32), v99, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
							'l27: loop {
								'b35: {
									v253 = any(&v246);
									if v253 {
										v262 = cne_r(v247, splat(0u32 as u32));
										v263 = and_r(v246, v262);
										v264 = any(&v263);
										if v264 {
											'b40: {
												v267 = sub_r(v247, splat(1u32 as u32));
												v269 = lda_u64(add64(v75, splat64(600u64 as u64)), v263);
												v270 = mul_r(splat(4u32 as u32), v267);
												v275 = lda_u32(add64(v75, add64(v269, cat_w(v270, R([vdupq_n_u32(0); 2])))), v263);
												v276 = bsl_r(v263, v275, v248);
												v278 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v276.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v279 = and_r(v263, v278);
												v280 = bic_r(v263, v279);
												v281 = bic_r(v280, v249);
												v282 = any(&v281);
												if v282 {
													'b41: {
														v285 = fla((cx.fp as u64).wrapping_add(13312), 48);
														cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v64), &v281, 48);
														v287 = fla((cx.fp as u64).wrapping_add(13356), 48);
														v288 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
														v289 = ceq_r(v288, splat(4u32 as u32));
														v290 = v289;
														v291 = and_r(v281, v290);
														v292 = fla((cx.fp as u64).wrapping_add(13348), 48);
														v293 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
														v296 = bsl_r(v281, and_r(v289, ceq_r(v293, splat(1u32 as u32))), v250);
														v297 = v296;
														v298 = and_r(v281, v297);
														v299 = any(&v298);
														if v299 {
															v309 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v298, v75, v267, v170);
															v311 = lda_u32(add64(a0, splat64(248u64 as u64)), v298);
															v314 = bsl_r(v298, ge64s(v309, cat_w(v311, R([vdupq_n_u32(0); 2]))), v296);
															v317 = v314;
															break 'b41;
														} else {
															v317 = v296;
															break 'b41;
														}
													}
													v318 = v317;
													v319 = and_r(v281, v318);
													v320 = orr_r(v279, v319);
													v321 = bic_r(v281, v320);
													v322 = bic_r(v321, v249);
													v323 = any(&v322);
													if v323 {
														v325 = i856dab3e34b9177d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v322, a0, a1, v75, v267);
														v327 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
														v328 = and_r(v322, v327);
														v329 = orr_r(v320, v328);
														v330 = bic_r(v322, v329);
														v331 = bic_r(v330, v249);
														v332 = any(&v331);
														if v332 {
															v336 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v331, a0, a1, orr_r(v267, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v251);
															v337 = bsl_r(v331, v336, v251);
															if a3 {
																v340 = bsl_r(v331, v336, v252);
																v341 = orr_r(v249, v331);
																(v302, v303, v304, v305) = (v341, v296, v337, v340);
																break 'b40;
															} else {
																(v302, v303, v304, v305) = (v249, v296, v337, v252);
																break 'b40;
															}
														} else {
															(v302, v303, v304, v305) = (v249, v296, v251, v252);
															break 'b40;
														}
													} else {
														(v302, v303, v304, v305) = (v249, v296, v251, v252);
														break 'b40;
													}
												} else {
													(v302, v303, v304, v305) = (v249, v250, v251, v252);
													break 'b40;
												}
											}
											v306 = bic_r(v263, v302);
											v307 = any(&v306);
											if v307 {
												v347 = lda_u32(add64(v63, cat_w(add_r(v178, v270), R([vdupq_n_u32(0); 2]))), v306);
												v348 = bsl_r(v306, v347, v247);
												(v246, v247, v248, v249, v250, v251, v252) = (v306, v348, v276, v302, v303, v304, v305);
												continue 'l27;
											} else {
												(v255, v256, v257) = (v302, v304, v305);
												break 'b35;
											}
										} else {
											(v255, v256, v257) = (v249, v251, v252);
											break 'b35;
										}
									} else {
										(v255, v256, v257) = (v249, v251, v252);
										break 'b35;
									}
								}
								v258 = bic_r(v100, v255);
								v259 = bsl_r(v258, v256, v257);
								v60 = v259;
								break 'b5;
							}
						}
					} else {
						v60 = a6;
						break 'b5;
					}
				}
			} else {
				v60 = a6;
				break 'b5;
			}
		} else {
			v58 = i5ae46d659ca63fa6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v37, a1, a2, a3, v41, a5, a6);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `chains_count_inner`, called.
pub(super) unsafe fn ie4281c66a39a536d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<4>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 2]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = fla((cx.fp as u64).wrapping_add(19968), 208);
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(41472);
				cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 208), [(v125 as u64); 8], &v119, 208);
				v128 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v128);
				i939f60803decc00e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, splat64(v129 as u64), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `px_insert`, called.
pub(super) unsafe fn ie43838bd8da5aa3c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<2>) {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(v22, v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = mul_r(splat(5u32 as u32), v22);
					v47 = add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v63 = add_r(v60, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v72 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32))));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v81 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i1b53df96fe1f664d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, splat64(a3 as u64), a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 2])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v55); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v101 = add_r(v98, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32))));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words2(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v124 = bsl_r(v38, add_r(v22, splat(1u32 as u32)), v22);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v124, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
					continue 'l1;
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

/// `refs_header_inner`, called.
pub(super) unsafe fn ie45b2a4f35f8723a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `own_row`, called.
pub(super) unsafe fn ie4a7257ea7b0ca71(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v53: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v85: i64;
	let mut v87: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v78: R<2>;
	let mut v120: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v122: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v190: bool;
	let mut v147: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v192: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v219: R<2>;
	let mut v226: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v233: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v241: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v182: R<2>;
	let mut v256: R<2>;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i2492f8a9173fcba0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v78 = bsl_r(v73, add_r(v50, splat(1u32 as u32)), v50);
										(v49, v50, v51, v52) = (v73, v78, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v81 = lda_u64(a1, v46);
					v82 = lda_u64(a1, v46);
					v85 = (((112u32 & ((!7u32)))) as i64);
					v87 = lda_u32(add64(v82, splat64(112u64 as u64)), v46);
					v93 = add64(v81, cat_w((lo::<2, 4>(add64(splat64(v85 as u64), mul64(sx64(v87), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
					v95 = lda_u32(add64(v93, splat64(0u64 as u64)), v46);
					v97 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
					v99 = cne_r(v97, splat(0u32 as u32));
					v100 = and_r(v46, v99);
					v101 = any(&v100);
					if v101 {
						v105 = lda_u16(add64(v93, splat64(8u64 as u64)), v100);
						v106 = v105;
						v107 = ic0a31ccb4b6456ba(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a2, v106);
						v108 = lda_u32(v22, v100);
						v109 = lda_u32(v20, v100);
						(v117, v118, v119) = (v100, v108, v109);
						'l19: loop {
							'b27: {
								v120 = any(&v117);
								if v120 {
									v125 = clt_r(v118, v119);
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(v118, v119).0[r], vdupq_n_s32(-1))));
										v132 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v126, a1, v131, v106);
										v134 = lt64s(v132, v107);
										v135 = and_r(v126, v134);
										v136 = bic_r(v126, v134);
										v138 = bsl_r(v135, add_r(v131, splat(1u32 as u32)), v118);
										v139 = bsl_r(v136, v131, v119);
										v140 = bic_r(v126, v44);
										(v117, v118, v119) = (v140, v138, v139);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v122 = bic_r(v100, v44);
							(v143, v144, v145, v146) = (v122, v118, v45, v44);
							'l29: loop {
								'b39: {
									v147 = any(&v143);
									if v147 {
										'b43: {
											v155 = lda_u32(v20, v143);
											v156 = clt_r(v144, v155);
											v157 = v156;
											v158 = and_r(v143, v157);
											v159 = any(&v158);
											if v159 {
												v162 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v158, a1, v144, v106);
												v164 = bsl_r(v158, eq64(v162, v107), v156);
												v167 = v164;
												break 'b43;
											} else {
												v167 = v156;
												break 'b43;
											}
										}
										v168 = v167;
										v169 = and_r(v143, v168);
										v170 = any(&v169);
										if v170 {
											v172 = i2492f8a9173fcba0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v169, a0, a1, v144, a2);
											v173 = v172;
											v174 = and_r(v169, v173);
											v175 = bsl_r(v174, v144, v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v169, v176);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_r(v177, add_r(v144, splat(1u32 as u32)), v144);
												(v143, v144, v145, v146) = (v177, v182, v175, v176);
												continue 'l29;
											} else {
												(v149, v150) = (v176, v175);
												break 'b39;
											}
										} else {
											(v149, v150) = (v146, v145);
											break 'b39;
										}
									} else {
										(v149, v150) = (v146, v145);
										break 'b39;
									}
								}
								v151 = bic_r(v122, v149);
								v152 = bsl_r(v151, splat(4294967295u32 as u32), v150);
								v153 = orr_r(v149, v151);
								(v112, v113) = (v153, v152);
								break 'b20;
							}
						}
					} else {
						(v112, v113) = (v44, v45);
						break 'b20;
					}
				}
				v114 = bic_r(v46, v112);
				v115 = any(&v114);
				if v115 {
					(v187, v188, v189) = (v114, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v190 = any(&v187);
							if v190 {
								v198 = clt_r(v188, v95);
								v199 = and_r(v187, v198);
								v200 = any(&v199);
								if v200 {
									v203 = lda_u64(a1, v199);
									v204 = add64(v93, splat64(8u64 as u64));
									v208 = lda_u16(add64(v204, cat_w(mul_r(splat(2u32 as u32), v188), R([vdupq_n_u32(0); 2]))), v199);
									v210 = ic0a31ccb4b6456ba(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, a0, a2, v208);
									v212 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, v203, 0u32, v189, v210);
									v213 = bsl_w(v199, v212, v189);
									v214 = bic_r(v199, v112);
									v215 = any(&v214);
									if v215 {
										v219 = bsl_r(v214, add_r(v188, splat(1u32 as u32)), v188);
										(v187, v188, v189) = (v214, v219, v213);
										continue 'l28;
									} else {
										v192 = v213;
										break 'b36;
									}
								} else {
									v192 = v189;
									break 'b36;
								}
							} else {
								v192 = v189;
								break 'b36;
							}
						}
						v193 = lda_u64(a1, v114);
						v194 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v114, v193, 0u32, 0u32, v192);
						v195 = v194;
						(v222, v223, v224, v225) = (v114, splat(0u32 as u32), v113, v112);
						'l42: loop {
							'b50: {
								v226 = any(&v222);
								if v226 {
									v233 = v195;
									v236 = clt_r(v223, (lo::<2, 4>(v233)));
									v237 = and_r(v222, v236);
									v238 = any(&v237);
									if v238 {
										v241 = lda_u64(a1, v237);
										v245 = i24d849eb74a6d362(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, v241, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v233, (32u64 as u32) % 64))), v223));
										v246 = i2492f8a9173fcba0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, a0, a1, v245, a2);
										v247 = v246;
										v248 = and_r(v237, v247);
										v249 = bsl_r(v248, v245, v224);
										v250 = orr_r(v225, v248);
										v251 = bic_r(v237, v250);
										v252 = any(&v251);
										if v252 {
											v256 = bsl_r(v251, add_r(v223, splat(1u32 as u32)), v223);
											(v222, v223, v224, v225) = (v251, v256, v249, v250);
											continue 'l42;
										} else {
											(v228, v229) = (v250, v249);
											break 'b50;
										}
									} else {
										(v228, v229) = (v225, v224);
										break 'b50;
									}
								} else {
									(v228, v229) = (v225, v224);
									break 'b50;
								}
							}
							v230 = bic_r(v114, v228);
							v231 = bsl_r(v230, splat(4294967295u32 as u32), v229);
							v39 = v231;
							break 'b5;
						}
					}
				} else {
					v39 = v113;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `k0_pass_keep_inner`, called.
pub(super) unsafe fn ie4b50e7a3c2dd682(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v17: R<2>;
	let mut v50: u32;
	let mut v65: i64;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v127: R<2>;
	let mut v124: u32;
	let mut v125: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v140: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v141: R<2>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v235: R<2>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v238: bool;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v217: u64;
	let mut v218: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v240: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v254: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v229: R<2>;
	let mut v264: u32;
	let mut v267: u64;
	let mut v269: u64;
	let mut v271: u64;
	let mut v273: u64;
	let mut v274: u32;
	let mut v279: u32;
	let mut v282: R<2>;
	let mut v283: u32;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v287: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v289: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v309: R<2>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v342: u32;
	let mut v335: u32;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u64;
	let mut v377: u64;
	let mut v379: u64;
	let mut v380: u32;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v388: u32;
	let mut v394: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v442: R<2>;
	let mut v445: R<4>;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v652: u64;
	let mut v653: u64;
	let mut v465: R<2>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<4>;
	let mut v474: R<4>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v515: u64;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: R<2>;
	let mut v526: u32;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v583: bool;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v534: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v649: u32;
	let mut v604: R<4>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v590: R<2>;
	let mut v594: bool;
	let mut v614: R<2>;
	let mut v617: u32;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v622: R<4>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v637: u32;
	v17 = k;
	v50 = 0u32;
	v65 = 0i64;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(8704);
	v76 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = a29.wrapping_sub(v85);
			v103 = ceq_r(a30, splat(0u32 as u32));
			v104 = and_r(v17, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v107 = a27.wrapping_add(0u64);
					v112 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v113 = (v101 >= v112);
					if v113 {
						v127 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v124 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v125 = (v124 != 0u32);
							if v125 {
								v140 = splat(if v125 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v136 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v138 = bsl_r(v104, splat(if ((v136 != 0u32)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b13;
							}
						}
						v141 = bsl_r(v104, v140, splat(if v113 { u32::MAX } else { 0 }));
						v127 = v141;
						break 'b8;
					}
				}
				v128 = v127;
				v129 = bic_r(v104, v128);
				v131 = (words2(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 7] as u32);
				(((v107 as u64)) as *mut u32).write_unaligned(v131);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = a27.wrapping_add(0u64);
		v118 = (((v117 as u64)) as *const u32).read_unaligned();
		v119 = (v118 != 0u32);
		if v119 {
			return ;
		} else {
			v145 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			v150 = splat(if ((v148 != 18446744073709551615u64)) { u32::MAX } else { 0 });
			v151 = and_r(v17, v150);
			v152 = bic_r(v17, v151);
			v153 = any(&v152);
			if v153 {
				'b19: {
					v156 = (((v89.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v152, v75, v156);
					v159 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v152, v75, v159);
					v161 = and_r(v152, v103);
					v162 = any(&v161);
					if v162 {
						(v168, v169, v170, v171, v172) = (v161, splat(0u32 as u32), splat(v50 as u32), splat64(v65 as u64), splat(v50 as u32));
						'l18: loop {
							v173 = any(&v168);
							if v173 {
								v176 = (((v160.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v178 = bsl_r(v168, splat(((v176 as u32)) as u32), v170);
								v180 = clt_r(v169, v178);
								v181 = and_r(v168, v180);
								v182 = any(&v181);
								if v182 {
									'b31: {
										v186 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v169));
										v189 = ld_u64((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v181, v186), 1);
										v190 = bsl_w(v181, v189, v171);
										v191 = lo::<2, 4>(v190);
										v192 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v181, 16);
										{ let i = words2(iota(0)); stj_u32(v181, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v195 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words2(iota(0)); stj_u32(v181, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v197 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words2(iota(0)); stj_u32(v181, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v199 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words2(iota(0)); stj_u32(v181, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v201 = ibe7e492cbd54537c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v181, v157, v191, 0u32, v192);
										v202 = bsl_r(v181, v201, v172);
										v204 = ceq_r(v202, splat(4294967295u32 as u32));
										v205 = and_r(v181, v204);
										v206 = bic_r(v181, v205);
										v207 = bic_r(v206, v151);
										v208 = any(&v207);
										if v208 {
											{ let i = words2(v202); stj_u32(v207, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v214 = add_r(v202, splat(8u32 as u32));
											v216 = add64(splat64(v157 as u64), cat_w(v214, R([vdupq_n_u32(0); 2])));
											v217 = v157.wrapping_add(376u64);
											v218 = (((v217 as u64)) as *const u64).read_unaligned();
											{ let i = words2(v214); stj_u32(v207, splat(((v218 as u32)) as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v217 as u64)) as *mut u64).write_unaligned((l64(cat_w(v202, R([vdupq_n_u32(0); 2])))[last(&v207)] as u64));
											break 'b31;
										} else {
											break 'b31;
										}
									}
									v225 = bic_r(v181, v151);
									v226 = any(&v225);
									if v226 {
										v229 = bsl_r(v225, add_r(v169, splat(1u32 as u32)), v169);
										(v168, v169, v170, v171, v172) = (v225, v229, v178, v190, v202);
										continue 'l18;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						}
					} else {
						break 'b19;
					}
				}
				if v153 {
					(v235, v236, v237) = (v152, 0u32, v151);
					'l26: loop {
						'b34: {
							v238 = any(&v235);
							if v238 {
								v245 = splat(if ((v236 < 8u32)) { u32::MAX } else { 0 });
								v246 = and_r(v235, v245);
								v247 = any(&v246);
								if v247 {
									v254 = (((v146.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = splat(if ((v254 == 4294967295u32)) { u32::MAX } else { 0 });
									v257 = and_r(v246, v256);
									v258 = orr_r(v237, v257);
									v259 = bic_r(v246, v258);
									v260 = any(&v259);
									if v260 {
										v264 = if any(&v259) { v236.wrapping_add(1u32) } else { v236 };
										(v235, v236, v237) = (v259, v264, v258);
										continue 'l26;
									} else {
										v240 = v258;
										break 'b34;
									}
								} else {
									v240 = v237;
									break 'b34;
								}
							} else {
								v240 = v237;
								break 'b34;
							}
						}
						v241 = bic_r(v152, v240);
						v242 = any(&v241);
						if v242 {
							v267 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v267 as u64) as *mut u8, 176);
							v269 = (((v92 as u64)) as *const u64).read_unaligned();
							v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v241, v267, ((v269 as u32)));
							v273 = (((v271.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v274 = (v273 as u32);
							v279 = (((v146.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v274)) as u64))) as u64)) as *const u32).read_unaligned();
							(v282, v283, v284, v285, v286) = (v241, 0u32, splat64(v65 as u64), splat(v50 as u32), 0u32);
							'l41: loop {
								'b46: {
									v287 = any(&v282);
									if v287 {
										v294 = splat(if ((v283 < v274)) { u32::MAX } else { 0 });
										v295 = and_r(v282, v294);
										v296 = any(&v295);
										if v296 {
											'b51: {
												v299 = add_r(splat(v283 as u32), a30);
												v300 = clt_r(v299, splat(v274 as u32));
												v301 = v300;
												v302 = and_r(v295, v301);
												v303 = any(&v302);
												if v303 {
													v309 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v299), splat(0u32 as u32))));
													v312 = ld_u64((0u64.wrapping_add((v271 as u64))) as *const u8, ix_on(v302, v309), 1);
													v314 = bsl_w(v302, v312, v284);
													v316 = i7bbee0c82756e739(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v302, v157, (lo::<2, 4>(v314)));
													v318 = bsl_r(v302, ceq_r(v316, splat(4294967295u32 as u32)), v300);
													(v321, v322) = (v318, v314);
													break 'b51;
												} else {
													(v321, v322) = (v300, v284);
													break 'b51;
												}
											}
											v323 = v321;
											v324 = and_r(v295, v323);
											v325 = bic_r(v295, v323);
											v327 = bsl_r(v325, splat(0u32 as u32), bsl_r(v324, splat(1u32 as u32), v285));
											v328 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v295, v327, a30, a31, a27);
											v330 = if any(&v295) { v286.wrapping_add(v328) } else { v286 };
											v331 = bic_r(v295, v240);
											v332 = any(&v331);
											if v332 {
												v335 = if any(&v331) { v283.wrapping_add(a31) } else { v283 };
												(v282, v283, v284, v285, v286) = (v331, v335, v322, v327, v330);
												continue 'l41;
											} else {
												v289 = v330;
												break 'b46;
											}
										} else {
											v289 = v286;
											break 'b46;
										}
									} else {
										v289 = v286;
										break 'b46;
									}
								}
								'b52: {
									v290 = and_r(v241, v103);
									v291 = any(&v290);
									if v291 {
										(((v117 as u64)) as *mut u32).write_unaligned(v289);
										break 'b52;
									} else {
										break 'b52;
									}
								}
								'b57: {
									v342 = (((v117 as u64)) as *const u32).read_unaligned();
									if v291 {
										v345 = i172eeef90af05400(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v290, v157, v342);
										v346 = bsl_r(v290, splat(v345 as u32), splat(0u32 as u32));
										v349 = v346;
										break 'b57;
									} else {
										v349 = splat(0u32 as u32);
										break 'b57;
									}
								}
								'b60: {
									if v291 {
										(((v117 as u64)) as *mut u32).write_unaligned((words2(v349)[last(&v290)] as u32));
										break 'b60;
									} else {
										break 'b60;
									}
								}
								'b63: {
									v355 = (((v117 as u64)) as *const u32).read_unaligned();
									v357 = i05663a14b073f05b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v241, v157, v342);
									v359 = (((v157.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
									v360 = (v359 as u32);
									v362 = splat(if ((v360 == 0u32)) { u32::MAX } else { 0 });
									v363 = bic_r(v241, v362);
									v367 = (((base_on(&v363, (v157.wrapping_add(((v360.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v370 = splat(if ((v357 != (if any(&v363) { v367 } else { 0u32 }))) { u32::MAX } else { 0 });
									v371 = bic_r(v241, v370);
									v374 = if any(&v371) { 0u32 } else { 32u32.wrapping_add(4u32.wrapping_mul(v357)) };
									v375 = v157.wrapping_add(352u64);
									v376 = (((v375 as u64)) as *const u64).read_unaligned();
									v377 = 384u64.wrapping_add(v376);
									v379 = v377.wrapping_add(((v374 as u64)));
									v380 = v342.wrapping_sub(v355);
									v384 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v241, v100, 12u32, splat64(v379.wrapping_add((((v380 as u64)).wrapping_mul(64u64))) as u64));
									v385 = v384;
									v386 = bic_r(v241, v385);
									v388 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v241, bsl_r(v386, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									if v291 {
										(((v117 as u64)) as *mut u32).write_unaligned(v388);
										break 'b63;
									} else {
										break 'b63;
									}
								}
								v394 = (((v117 as u64)) as *const u32).read_unaligned();
								if ((v394 == 0u32)) {
									return ;
								} else {
									if v242 {
										'b70: {
											v401 = splat(if ((v374 != 0u32)) { u32::MAX } else { 0 });
											v402 = and_r(v241, v401);
											v403 = any(&v402);
											if v403 {
												i1d60ab22a6de6029(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v402, v157, v357, a30, a31);
												break 'b70;
											} else {
												break 'b70;
											}
										}
										v409 = (((v375 as u64)) as *const u64).read_unaligned();
										v411 = 384u32.wrapping_add(((v409 as u32)));
										(v413, v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v241, 0u32, splat64(v65 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
										'l71: loop {
											'b76: {
												v423 = any(&v413);
												if v423 {
													v427 = splat(if ((v414 < v274)) { u32::MAX } else { 0 });
													v428 = and_r(v413, v427);
													v429 = any(&v428);
													if v429 {
														'b81: {
															v432 = add_r(splat(v414 as u32), a30);
															v433 = clt_r(v432, splat(v274 as u32));
															v434 = v433;
															v435 = and_r(v428, v434);
															v436 = any(&v435);
															if v436 {
																v442 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v432), splat(0u32 as u32))));
																v445 = ld_u64((0u64.wrapping_add((v271 as u64))) as *const u8, ix_on(v435, v442), 1);
																v447 = bsl_w(v435, v445, v415);
																v449 = bsl_r(v435, (lo::<2, 4>(v447)), splat(0u32 as u32));
																v450 = i7bbee0c82756e739(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v435, v157, v449);
																v451 = bsl_r(v435, v450, splat(4294967295u32 as u32));
																v453 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v432));
																v456 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v435, v453), 1);
																v457 = bsl_r(v435, v456, splat(0u32 as u32));
																(v460, v461, v462, v463) = (v451, v457, v449, v447);
																break 'b81;
															} else {
																(v460, v461, v462, v463) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v415);
																break 'b81;
															}
														}
														'b87: {
															v465 = and_r(v433, ceq_r(v460, splat(4294967295u32 as u32)));
															v466 = fla((cx.fp as u64).wrapping_add(26624), 8);
															v467 = v465;
															v468 = and_r(v428, v467);
															v469 = bic_r(v428, v467);
															v471 = bsl_r(v469, splat(0u32 as u32), bsl_r(v468, splat(1u32 as u32), v416));
															v472 = fla((cx.fp as u64).wrapping_add(26880), 8);
															i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v428, v471, a30, a31, a27);
															v474 = fla((cx.fp as u64).wrapping_add(32768), 8);
															cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v428, 8);
															cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v428, 8);
															v477 = fla((cx.fp as u64).wrapping_add(27136), 8);
															v478 = fla((cx.fp as u64).wrapping_add(27392), 8);
															i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v428, v461, a30, a31, a27);
															cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v428, 8);
															cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v428, 8);
															v483 = clt_r(v417, splat(v355 as u32));
															v484 = and_r(v428, v483);
															v485 = bic_r(v428, v483);
															v486 = sub_r(splat(v355 as u32), v417);
															v487 = fla((cx.fp as u64).wrapping_add(26628), 8);
															v488 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
															v490 = clt_r(v486, v488);
															v491 = and_r(v484, v490);
															v492 = bic_r(v484, v490);
															v493 = bsl_r(v491, v486, v418);
															v494 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
															v495 = bsl_r(v492, v494, v493);
															v497 = bsl_r(v485, splat(0u32 as u32), bsl_r(v484, v495, v419));
															v498 = and_r(v428, v103);
															v499 = any(&v498);
															if v499 {
																(v505, v506) = (v498, splat(0u32 as u32));
																'l86: loop {
																	v507 = any(&v505);
																	if v507 {
																		v510 = clt_r(v506, v497);
																		v511 = and_r(v505, v510);
																		v512 = any(&v511);
																		if v512 {
																			v515 = v157.wrapping_add(376u64);
																			v516 = (((v515 as u64)) as *const u64).read_unaligned();
																			v517 = (v516 as u32);
																			v518 = add_r(splat(1u32 as u32), v506);
																			{ let i = words2(v518); stj_u32(v511, splat(v517 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																			v526 = (((v157.wrapping_add(((v517.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			(((v515 as u64)) as *mut u64).write_unaligned(((v526 as u64)));
																			v529 = bic_r(v511, v240);
																			v530 = any(&v529);
																			if v530 {
																				v534 = bsl_r(v529, add_r(v506, splat(1u32 as u32)), v506);
																				(v505, v506) = (v529, v534);
																				continue 'l86;
																			} else {
																				break 'b87;
																			}
																		} else {
																			break 'b87;
																		}
																	} else {
																		break 'b87;
																	}
																}
															} else {
																break 'b87;
															}
														}
														'b95: {
															if v436 {
																v537 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v538 = add_r(v417, v537);
																v540 = cne_r(v460, splat(4294967295u32 as u32));
																v541 = and_r(v435, v540);
																v542 = bic_r(v435, v540);
																v543 = bsl_r(v541, v460, v420);
																v545 = clt_r(v538, splat(v355 as u32));
																v546 = and_r(v542, v545);
																v547 = bic_r(v542, v545);
																v548 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v549 = add_r(splat(1u32 as u32), v548);
																v553 = ld_u32(base_on(&v546, 0u64.wrapping_add((a28 as u64))), ix_on(v546, v549), 4);
																v554 = bsl_r(v546, v553, v421);
																v558 = bsl_r(v547, add_r(splat(v411 as u32), mul_r(sub_r(v538, splat(v355 as u32)), splat(64u32 as u32))), v554);
																v559 = bsl_r(v542, v558, v543);
																v560 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
																v561 = add_r(v422, v560);
																v562 = add_r(v559, splat(4u32 as u32));
																{ let i = words2(v562); stj_u32(v435, splat(0u32 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v581, v582) = (v435, splat(0u32 as u32));
																'l94: loop {
																	'b104: {
																		v583 = any(&v581);
																		if v583 {
																			v597 = clt_r(v582, splat(4u32 as u32));
																			v598 = and_r(v581, v597);
																			v599 = any(&v598);
																			if v599 {
																				v604 = add64(add64(splat64(v157 as u64), cat_w(v559, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																				sta_u16(add64(v604, cat_w(mul_r(splat(2u32 as u32), v582), R([vdupq_n_u32(0); 2]))), v598, splat(0u16 as u32));
																				v609 = bic_r(v598, v240);
																				v610 = any(&v609);
																				if v610 {
																					v614 = bsl_r(v609, add_r(v582, splat(1u32 as u32)), v582);
																					(v581, v582) = (v609, v614);
																					continue 'l94;
																				} else {
																					break 'b104;
																				}
																			} else {
																				break 'b104;
																			}
																		} else {
																			break 'b104;
																		}
																	}
																	'b110: {
																		v585 = bic_r(v435, v240);
																		v586 = add_r(v559, splat(24u32 as u32));
																		{ let i = words2(v586); stj_u32(v585, splat(8u32 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v590 = add_r(v559, splat(28u32 as u32));
																		{ let i = words2(v590); stj_u32(v585, splat(0u32 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v594 = any(&v585);
																		if v594 {
																			v617 = 0u32;
																			'l109: loop {
																				v618 = add_r(v559, splat(32u32 as u32));
																				v619 = 4u32.wrapping_mul(v617);
																				v620 = add_r(v618, splat(v619 as u32));
																				v622 = add64(splat64(v157 as u64), cat_w(v620, R([vdupq_n_u32(0); 2])));
																				v624 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v585, v146, v274, v279, add_r(v561, v461), v617);
																				v625 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v585, v146, v274, v279, v561, v617);
																				{ let i = words2(v620); stj_u32(v585, sub_r(v624, v625), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				if v594 {
																					v637 = v617.wrapping_add(1u32);
																					if v594 {
																						if ((v637 < 8u32)) {
																							v617 = v637;
																							continue 'l109;
																						} else {
																							break 'b110;
																						}
																					} else {
																						break 'b110;
																					}
																				} else {
																					break 'b110;
																				}
																			}
																		} else {
																			break 'b110;
																		}
																	}
																	{ let i = words2(v559); stj_u32(v585, v462, |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v632 = and_r(v585, v467);
																	v633 = any(&v632);
																	if v633 {
																		ieb58935cf0f1ad77(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v632, v157, v559);
																		(v568, v569) = (v559, v558);
																		break 'b95;
																	} else {
																		(v568, v569) = (v559, v558);
																		break 'b95;
																	}
																}
															} else {
																(v568, v569) = (v420, v421);
																break 'b95;
															}
														}
														v570 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v572 = bsl_r(v428, add_r(v417, v570), v417);
														v573 = fla((cx.fp as u64).wrapping_add(27140), 8);
														v574 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
														v576 = bsl_r(v428, add_r(v422, v574), v422);
														v578 = bic_r(v428, v240);
														v579 = any(&v578);
														if v579 {
															v649 = if any(&v578) { v414.wrapping_add(a31) } else { v414 };
															(v413, v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v578, v649, v463, v471, v572, v495, v497, v568, v569, v576);
															continue 'l71;
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												} else {
													break 'b76;
												}
											}
											if v291 {
												v652 = v157.wrapping_add(368u64);
												v653 = (((v652 as u64)) as *const u64).read_unaligned();
												(((v652 as u64)) as *mut u64).write_unaligned(v653.wrapping_add(((v342 as u64))));
												if ((v342 > v355)) {
													(((v375 as u64)) as *mut u64).write_unaligned(((v411.wrapping_add(v380.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
													return ;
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
		}
	}
}

/// `sk_clear_form`, called.
pub(super) unsafe fn ie4d226916d1d958e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words2(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `ord_a0`, called.
pub(super) unsafe fn ie4fe79b120927e2e(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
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
	let mut v42: R<4>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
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

/// `wv_held_at`, called.
pub(super) unsafe fn ie545bf91e345e39f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: i64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v141: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	'b5: {
		v2 = k;
		v18 = 0i64;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a1)[first(&v2) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v2) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v2) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v2) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v2) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v2) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v58 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v60 = ceq_r(a9, splat(4294967295u32 as u32));
			v61 = and_r(v2, v60);
			v62 = bic_r(v2, v61);
			v63 = any(&v62);
			if v63 {
				'b8: {
					v69 = fla((cx.fp as u64).wrapping_add(9472), 352);
					v70 = fla((cx.fp as u64).wrapping_add(20736), 352);
					v71 = (l64(a0)[first(&v62) & 7] as u64);
					v73 = eq64(a0, splat64(v71 as u64));
					v74 = bic_r(v62, v73);
					v75 = any(&v74);
					if v75 {
						i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, a0, a9);
						v79 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b8;
					} else {
						i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, v71, a9);
						v83 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(20736), &v62, 352);
					v87 = fla((cx.fp as u64).wrapping_add(9772), 352);
					v89 = clt_r(v58, splat(2u32 as u32));
					v90 = bic_r(v62, v89);
					{ let i = words2(iota(0)); stj_u32(v62, bsl_r(v90, splat(2u32 as u32), v58), |j| (((cx.fp as u64).wrapping_add(9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v93 = fla((cx.fp as u64).wrapping_add(9752), 352);
					{ let i = words2(iota(0)); stj_u64(v62, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v96 = cgt_r(v58, splat(0u32 as u32));
					v97 = and_r(v62, v96);
					v98 = any(&v97);
					if v98 {
						v100 = fla((cx.fp as u64).wrapping_add(9736), 352);
						v101 = i22738fc79bb0941e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words2(iota(0)); stj_u64(v97, v101, |j| (((cx.fp as u64).wrapping_add(9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v106 = cgt_r(v58, splat(1u32 as u32));
					v107 = and_r(v62, v106);
					v108 = any(&v107);
					if v108 {
						v110 = fla((cx.fp as u64).wrapping_add(9744), 352);
						v111 = i22738fc79bb0941e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words2(iota(0)); stj_u64(v107, v111, |j| (((cx.fp as u64).wrapping_add(9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v115 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v62, v69);
				(v117, v118, v119, v120, v121) = (v62, v115, splat64(v18 as u64), v61, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v122 = any(&v117);
						if v122 {
							v130 = cne_r(v118, splat(4294967295u32 as u32));
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								(v137, v138, v139, v140) = (v131, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }), v119);
								'l21: loop {
									'b26: {
										v141 = any(&v137);
										if v141 {
											v155 = and_r(clt_r(v138, v58), v139);
											v156 = and_r(v137, v155);
											v157 = any(&v156);
											if v157 {
												'b31: {
													v160 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, a0, a9, v118);
													v161 = fla((cx.fp as u64).wrapping_add(39680), 80);
													v162 = (l64(a0)[first(&v156) & 7] as u64);
													v164 = eq64(a0, splat64(v162 as u64));
													v165 = bic_r(v156, v164);
													v166 = any(&v165);
													if v166 {
														i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, a0, v160);
														v170 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v156, 80);
														break 'b31;
													} else {
														i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, v162, v160);
														v174 = fla((cx.fp as u64).wrapping_add(51712), 80);
														cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v156, 80);
														break 'b31;
													}
												}
												v177 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v156, v161, v118, v138);
												v178 = bsl_w(v156, v177, v140);
												v179 = (words2(v138)[first(&v156) & 7] as u32);
												v180 = i22738fc79bb0941e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v156, a0, a1, a2, a3, a4, a5, a6, a7, a8, v179);
												v182 = bsl_r(v156, eq64(v178, v180), v139);
												v183 = bic_r(v156, v120);
												v184 = any(&v183);
												if v184 {
													v187 = bsl_r(v183, add_r(v138, splat(1u32 as u32)), v138);
													(v137, v138, v139, v140) = (v183, v187, v182, v178);
													continue 'l21;
												} else {
													(v143, v144) = (v182, v178);
													break 'b26;
												}
											} else {
												(v143, v144) = (v139, v140);
												break 'b26;
											}
										} else {
											(v143, v144) = (v139, v140);
											break 'b26;
										}
									}
									v145 = bic_r(v131, v120);
									v146 = v143;
									v147 = and_r(v145, v146);
									v148 = bsl_r(v147, v118, v121);
									v149 = orr_r(v120, v147);
									v150 = bic_r(v131, v149);
									v151 = any(&v150);
									if v151 {
										v190 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v150, v69);
										v191 = bsl_r(v150, v190, v118);
										(v117, v118, v119, v120, v121) = (v150, v191, v144, v149, v148);
										continue 'l15;
									} else {
										(v124, v125) = (v149, v148);
										break 'b20;
									}
								}
							} else {
								(v124, v125) = (v120, v121);
								break 'b20;
							}
						} else {
							(v124, v125) = (v120, v121);
							break 'b20;
						}
					}
					v126 = bic_r(v62, v124);
					v127 = bsl_r(v126, splat(4294967295u32 as u32), v125);
					v67 = v127;
					break 'b5;
				}
			} else {
				v67 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v65 = if3f7cb1a6bdac9de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v67 = v65;
			break 'b5;
		}
	}
	return v67;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn ie5f15127271f7b3e(cx: Cx) {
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
	i42bf1be046c4ad54(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_xpasses_items`'s chunk of every lane.
pub(super) unsafe fn ie5fe9ef42e8eb64d(cx: Cx) {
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
	i2e703d721b1c8f7f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_rowsout_items_inner`, called.
pub(super) unsafe fn ie640b2e84cbe09b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i5db99581b94580ea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_clear_items_n`, called.
pub(super) unsafe fn ie648a3f02155970e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn ie6a4351faa1025ff(cx: Cx) {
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
	i9d7085e2949284e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


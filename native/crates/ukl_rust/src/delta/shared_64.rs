//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_filter_count_inner`, called.
pub(super) unsafe fn ib234ea6606a5265d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v158: R<4>;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v182: R<2>;
	let mut v184: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i36e9aaa82034b0f9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v148 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v149 = bic_r(v131, v148);
					v151 = splat(if ((v141 == v141)) { u32::MAX } else { 0 });
					v152 = bic_r(v131, v151);
					v153 = orr_r(v149, v152);
					v154 = any(&v153);
					if v154 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = i727832a93663edab(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 5u32);
				v178 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v85), splat(3u32 as u32))));
				v184 = add64(splat64(v121 as u64), cat_w(v182, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v182); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v176), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_same`, called.
pub(super) unsafe fn ib235320345c66878(cx: Cx, k: R<2>, a0: u64, a1: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v37: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = fla(cx.fp as u64 + 1536, 40);
	v15 = (cx.fp as u64 + 8448);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v15 as u64) as *mut u8, 24); }
	v17 = (cx.fp as u64 + 8472);
	(((v17 as u64)) as *mut u32).write_unaligned(v11);
	v19 = (cx.fp as u64 + 8476);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = (cx.fp as u64 + 8480);
	(((v21 as u64)) as *mut u32).write_unaligned(0u32);
	v23 = (cx.fp as u64 + 8484);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64 + 9728);
	{ let f = [(v15 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v25 as u64) as *mut u8, 40); }
	v27 = (cx.fp as u64 + 2816);
	{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v27 as u64) as *mut u8, 40); }
	cpy(at((cx.fp as u64 + 1536), iota(0), 40), [(v27 as u64); 8], &v1, 40);
	v30 = fla(cx.fp as u64 + 4096, 40);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v15 as u64) as *mut u8, 24); }
	(((v17 as u64)) as *mut u32).write_unaligned(v13);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	(((v21 as u64)) as *mut u32).write_unaligned(0u32);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	{ let f = [(v15 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v25 as u64) as *mut u8, 40); }
	v37 = (cx.fp as u64 + 5376);
	{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v37 as u64) as *mut u8, 40); }
	cpy(at((cx.fp as u64 + 4096), iota(0), 40), [(v37 as u64); 8], &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i1f86c3871da13c39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v14);
		v45 = i1f86c3871da13c39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v30);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `po_walk`, called.
pub(super) unsafe fn ib23d809e192e5235(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: bool, a8: R<4>) -> R<2> {
	let mut v7: R<2>;
	let mut v17: R<2>;
	let mut v34: bool;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v85: u32;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v91: R<2>;
	let mut v97: bool;
	let mut v116: bool;
	let mut v99: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v137: bool;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v155: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v678: u32;
	let mut v679: R<2>;
	let mut v676: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v680: u64;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v310: R<4>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v308: R<2>;
	let mut v693: R<4>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v290: R<2>;
	let mut v329: bool;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v331: R<2>;
	let mut v702: u32;
	let mut v212: R<4>;
	let mut v216: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v381: bool;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v258: R<4>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v372: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v629: R<4>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v630: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v586: R<2>;
	let mut v635: R<4>;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v643: R<4>;
	let mut v644: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<4>;
	let mut v655: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: u64;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: u64;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v661: R<4>;
	let mut v663: R<4>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v473: R<4>;
	let mut v477: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v522: R<2>;
	let mut v562: R<2>;
	let mut v563: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v535: R<4>;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v541: R<4>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<4>;
	let mut v547: R<4>;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v533: R<2>;
	let mut v560: R<2>;
	'b5: {
		v7 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v34 = false;
		v35 = (l64(a0)[first(&v7)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v7, v37);
		v39 = (l64(a1)[first(&v7)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a4)[first(&v7)] as u64);
		v46 = eq64(a4, splat64(v44 as u64));
		v47 = bic_r(v7, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a5)[first(&v7)] as u64);
		v51 = eq64(a5, splat64(v49 as u64));
		v52 = bic_r(v7, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a6)[first(&v7)] as u64);
		v56 = eq64(a6, splat64(v54 as u64));
		v57 = bic_r(v7, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a8)[first(&v7)] as u64);
		v61 = eq64(a8, splat64(v59 as u64));
		v62 = bic_r(v7, v61);
		v63 = orr_r(v58, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v67 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
				v68 = add64(a1, splat64(52u64 as u64));
				v69 = lda_u32(v68, v7);
				v71 = ceq_r(v69, splat(64u32 as u32));
				v72 = bic_r(v7, v71);
				v73 = lda_u32(v68, v72);
				v77 = bsl_w(v72, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v73, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
				if a7 {
					v85 = 0u32;
					'l6: loop {
						sta_u8(add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), splat(v85 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
						v91 = add_r(v67, splat(152u32 as u32));
						sta_u32(add64(a6, cat_w(add_r(v91, splat(4u32.wrapping_mul(v85) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
						v97 = any(&v7);
						if v97 {
							v99 = v85.wrapping_add(1u32);
							if v97 {
								if ((v99 < 64u32)) {
									v85 = v99;
									continue 'l6;
								} else {
									(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
									break 'b7;
								}
							} else {
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
								break 'b7;
							}
						} else {
							(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					}
				} else {
					(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
			'l7: loop {
				'b16: {
					v116 = any(&v107);
					if v116 {
						v122 = ne64(v108, v77);
						v123 = and_r(v107, v122);
						v124 = any(&v123);
						if v124 {
							(v129, v130, v131, v132, v133, v134, v135, v136) = (v123, splat(0u32 as u32), v108, v109, v110, v111, v112, splat(if false { u32::MAX } else { 0 }));
							'l19: loop {
								'b28: {
									v137 = any(&v129);
									if v137 {
										v148 = lda_u32(v68, v129);
										v150 = clt_r(v130, v148);
										v151 = and_r(v129, v150);
										v152 = any(&v151);
										if v152 {
											'b39: {
												v155 = cat_w(v130, R([vdupq_n_u32(0); 2]));
												v159 = ne64(and_r(shrv64(v131, and_r(lo::<2, 4>(v155), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
												v160 = and_r(v151, v159);
												v161 = bic_r(v151, v160);
												v162 = bic_r(v161, v132);
												v163 = any(&v162);
												if v163 {
													'b45: {
														v166 = fla(cx.fp as u64 + 13056, 4);
														v167 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v162, a0, a1, v130, v131, v166);
														v168 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(4 * r))));
														v169 = ceq_r(v168, splat(0u32 as u32));
														v170 = v169;
														v171 = bic_r(v162, v170);
														v172 = any(&v171);
														if v172 {
															v184 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v171, a0, a1, v130, v131);
															v186 = bsl_r(v171, ceq_r(v184, R([vdupq_n_u32(0); 2])), v169);
															v189 = v186;
															break 'b45;
														} else {
															v189 = v169;
															break 'b45;
														}
													}
													v190 = v189;
													v191 = and_r(v162, v190);
													v192 = orr_r(v160, v191);
													v193 = bic_r(v162, v192);
													v194 = bic_r(v193, v132);
													v195 = any(&v194);
													if v195 {
														'b63: {
															v197 = fla(cx.fp as u64 + 13312, 48);
															v198 = fla(cx.fp as u64 + 14848, 48);
															v199 = (l64(a0)[first(&v194)] as u64);
															v201 = eq64(a0, splat64(v199 as u64));
															v202 = bic_r(v194, v201);
															v203 = (l64(a1)[first(&v194)] as u64);
															v205 = eq64(a1, splat64(v203 as u64));
															v206 = bic_r(v194, v205);
															v207 = orr_r(v202, v206);
															v208 = any(&v207);
															if v208 {
																id3cc47acf5dd4098(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, a0, a1, v130, v131);
																v212 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															} else {
																id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, v199, v203, v130, v131);
																v216 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															}
														}
														cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v194, 48);
														v220 = fla(cx.fp as u64 + 13356, 48);
														v221 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
														v223 = ceq_r(v221, splat(0u32 as u32));
														v224 = and_r(v194, v223);
														v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v133);
														v226 = orr_r(v132, v224);
														v227 = bic_r(v194, v192);
														v228 = bic_r(v227, v226);
														v229 = any(&v228);
														if v229 {
															'b81: {
																v231 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v228, v197, v134, v135);
																v232 = bsl_w(v228, v231, v134);
																v233 = fla(cx.fp as u64 + 13320, 48);
																v234 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
																v235 = ge64(splat64(4294967295u64 as u64), v135);
																v238 = and_r(v235, ge64(splat64(4294967295u64 as u64), v234));
																v239 = and_r(v228, v238);
																v241 = shr64(mul64(v135, v234), (16u64 as u32) % 64);
																v242 = bic_r(v228, v192);
																v243 = bic_r(v242, v239);
																v244 = any(&v243);
																if v244 {
																	v248 = ge64(v135, v234);
																	v249 = bic_r(v243, v248);
																	v250 = bsl_w(v249, v234, v135);
																	v251 = bsl_w(v249, v135, v234);
																	v253 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v243, shr64(v250, (16u64 as u32) % 64), v251);
																	v254 = bsl_w(v243, v253, v241);
																	v257 = v254;
																	break 'b81;
																} else {
																	v257 = v241;
																	break 'b81;
																}
															}
															'b94: {
																v258 = bsl_w(v228, v257, v135);
																if a7 {
																	v263 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v130), R([vdupq_n_u32(0); 2])));
																	v264 = fla(cx.fp as u64 + 13352, 48);
																	v265 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
																	sta_u8(v263, v228, and_r(v265, splat(0xff)));
																	v268 = add_r(v67, splat(152u32 as u32));
																	v272 = add64(a6, cat_w(add_r(v268, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 2])));
																	v273 = fla(cx.fp as u64 + 13336, 48);
																	v274 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v276 = lt64(splat64(4294967295u64 as u64), v274);
																	v277 = bic_r(v228, v276);
																	v278 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	sta_u32(v272, v228, bsl_r(v277, (lo::<2, 4>(v278)), splat(4294967295u32 as u32)));
																	break 'b94;
																} else {
																	break 'b94;
																}
															}
															v286 = bsl_w(v228, orr_r(v131, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v155), splat(63)))), v131);
															v287 = bsl_r(v228, splat(if true { u32::MAX } else { 0 }), v136);
															(v175, v176, v177, v178, v179, v180) = (v226, v286, v225, v232, v258, v287);
															break 'b39;
														} else {
															(v175, v176, v177, v178, v179, v180) = (v226, v131, v225, v134, v135, v136);
															break 'b39;
														}
													} else {
														(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
														break 'b39;
													}
												} else {
													(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
													break 'b39;
												}
											}
											v181 = bic_r(v151, v175);
											v182 = any(&v181);
											if v182 {
												v290 = bsl_r(v181, add_r(v130, splat(1u32 as u32)), v130);
												(v129, v130, v131, v132, v133, v134, v135, v136) = (v181, v290, v176, v175, v177, v178, v179, v180);
												continue 'l19;
											} else {
												(v139, v140, v141, v142, v143, v144) = (v175, v180, v176, v177, v178, v179);
												break 'b28;
											}
										} else {
											(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
											break 'b28;
										}
									} else {
										(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
										break 'b28;
									}
								}
								'b42: {
									v145 = bic_r(v123, v139);
									v146 = any(&v145);
									if v146 {
										v293 = v140;
										v294 = and_r(v145, v293);
										v295 = bic_r(v145, v294);
										v296 = bic_r(v295, v139);
										v297 = any(&v296);
										if v297 {
											v310 = fla(cx.fp as u64 + 13056, 48);
											{ let i = words2(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v312 = fla(cx.fp as u64 + 13064, 48);
											{ let i = words2(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla(cx.fp as u64 + 13072, 48);
											{ let i = words2(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v316 = fla(cx.fp as u64 + 13080, 48);
											{ let i = words2(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v318 = fla(cx.fp as u64 + 13088, 48);
											{ let i = words2(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla(cx.fp as u64 + 13096, 48);
											{ let i = words2(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v322 = fla(cx.fp as u64 + 13100, 48);
											{ let i = words2(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											(v326, v327, v328) = (v296, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											'l48: loop {
												'b60: {
													v329 = any(&v326);
													if v329 {
														v333 = lda_u32(v68, v326);
														v334 = clt_r(v327, v333);
														v337 = and_r(v334, ceq_r(v328, R([vdupq_n_u32(0); 2])));
														v338 = and_r(v326, v337);
														v339 = any(&v338);
														if v339 {
															'b71: {
																v345 = eq64(and_r(shrv64(v141, and_r(lo::<2, 4>(cat_w(v327, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v346 = v345;
																v347 = and_r(v338, v346);
																v348 = any(&v347);
																if v348 {
																	v351 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v347, a0, a1, v327);
																	v352 = bsl_r(v347, v351, v345);
																	v355 = v352;
																	break 'b71;
																} else {
																	v355 = v345;
																	break 'b71;
																}
															}
															'b82: {
																v356 = v355;
																v357 = and_r(v338, v356);
																v358 = any(&v357);
																if v358 {
																	v360 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v357, a0, a1, v327, v141);
																	v361 = bsl_r(v357, v360, v355);
																	v364 = v361;
																	break 'b82;
																} else {
																	v364 = v355;
																	break 'b82;
																}
															}
															v365 = v364;
															v366 = and_r(v338, v365);
															v367 = bsl_r(v366, splat(if true { u32::MAX } else { 0 }), v328);
															v368 = bic_r(v338, v139);
															v369 = any(&v368);
															if v369 {
																v372 = bsl_r(v368, add_r(v327, splat(1u32 as u32)), v327);
																(v326, v327, v328) = (v368, v372, v367);
																continue 'l48;
															} else {
																v331 = v367;
																break 'b60;
															}
														} else {
															v331 = v328;
															break 'b60;
														}
													} else {
														v331 = v328;
														break 'b60;
													}
												}
												(v375, v376, v377, v378, v379, v380) = (v296, splat(0u32 as u32), v139, v142, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l66: loop {
													'b80: {
														v381 = any(&v375);
														if v381 {
															v391 = clt_r(v376, splat(64u32 as u32));
															v392 = and_r(v375, v391);
															v393 = any(&v392);
															if v393 {
																'b91: {
																	v397 = ceq_r(a3, splat(2u32 as u32));
																	v398 = and_r(v392, v397);
																	v399 = bic_r(v392, v397);
																	v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
																	v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v376), R([vdupq_n_u32(0); 2]))), v398);
																	v408 = bsl_r(v399, v376, v406);
																	v409 = lda_u32(v68, v392);
																	v410 = cge_r(v408, v409);
																	v415 = orr_r(v410, ne64(and_r(shrv64(v141, and_r(lo::<2, 4>(cat_w(v408, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																	v416 = v415;
																	v417 = bic_r(v392, v416);
																	v418 = any(&v417);
																	if v418 {
																		v421 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
																		v423 = bsl_r(v417, ceq_r(v421, R([vdupq_n_u32(0); 2])), v415);
																		v426 = v423;
																		break 'b91;
																	} else {
																		v426 = v415;
																		break 'b91;
																	}
																}
																'b101: {
																	v427 = v426;
																	v428 = and_r(v392, v427);
																	v429 = bic_r(v392, v428);
																	v430 = bic_r(v429, v377);
																	v431 = any(&v430);
																	if v431 {
																		'b103: {
																			v433 = v331;
																			v434 = and_r(v430, v433);
																			v435 = any(&v434);
																			if v435 {
																				v445 = i8010b8ba714d48ee(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v434, a0, a1, v408, v141);
																				v447 = bsl_r(v434, ceq_r(v445, R([vdupq_n_u32(0); 2])), v331);
																				v450 = v447;
																				break 'b103;
																			} else {
																				v450 = v331;
																				break 'b103;
																			}
																		}
																		v451 = v450;
																		v452 = and_r(v430, v451);
																		v453 = orr_r(v428, v452);
																		v454 = bic_r(v430, v453);
																		v455 = bic_r(v454, v377);
																		v456 = any(&v455);
																		if v456 {
																			'b113: {
																				v458 = fla(cx.fp as u64 + 15616, 48);
																				v459 = fla(cx.fp as u64 + 17152, 48);
																				v460 = (l64(a0)[first(&v455)] as u64);
																				v462 = eq64(a0, splat64(v460 as u64));
																				v463 = bic_r(v455, v462);
																				v464 = (l64(a1)[first(&v455)] as u64);
																				v466 = eq64(a1, splat64(v464 as u64));
																				v467 = bic_r(v455, v466);
																				v468 = orr_r(v463, v467);
																				v469 = any(&v468);
																				if v469 {
																					id3cc47acf5dd4098(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, a0, a1, v408, v141);
																					v473 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				} else {
																					id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, v460, v464, v408, v141);
																					v477 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				}
																			}
																			cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v455, 48);
																			v481 = fla(cx.fp as u64 + 15660, 48);
																			v482 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			v484 = ceq_r(v482, splat(0u32 as u32));
																			v485 = and_r(v455, v484);
																			v486 = bsl_r(v485, splat(if false { u32::MAX } else { 0 }), v378);
																			v487 = orr_r(v377, v485);
																			v488 = bic_r(v455, v453);
																			v489 = bic_r(v488, v487);
																			v490 = any(&v489);
																			if v490 {
																				'b120: {
																					v492 = fla(cx.fp as u64 + 18688, 4);
																					v493 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, a0, a1, v408, v141, v492);
																					v494 = cne_r(v493, splat(0u32 as u32));
																					v495 = and_r(v494, splat(1));
																					v497 = ceq_r(v379, splat(4294967295u32 as u32));
																					v498 = bic_r(v489, v497);
																					v499 = any(&v498);
																					if v499 {
																						'b123: {
																							v503 = cne_r(a3, splat(1u32 as u32));
																							v504 = bic_r(v498, v503);
																							v505 = any(&v504);
																							if v505 {
																								'b128: {
																									v515 = and_r(v494, ceq_r(v380, R([vdupq_n_u32(0); 2])));
																									v516 = v515;
																									v517 = bic_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										'b129: {
																											v525 = ceq_r(v495, and_r(v380, splat(1)));
																											v526 = v525;
																											v527 = and_r(v517, v526);
																											v528 = any(&v527);
																											if v528 {
																												v535 = fla(cx.fp as u64 + 19968, 48);
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v527, 48);
																												v537 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v538 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v537, 65536u64);
																												v539 = fla(cx.fp as u64 + 19976, 48);
																												v540 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v541 = add64(v538, v540);
																												v543 = lt64(v541, v538);
																												v544 = bic_r(v527, v543);
																												v545 = bsl_w(v544, v541, splat64(18446744073709551615u64 as u64));
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v527, 48);
																												v547 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v548 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v547, 65536u64);
																												v549 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v550 = add64(v548, v549);
																												v552 = lt64(v550, v548);
																												v553 = bic_r(v527, v552);
																												v556 = bsl_r(v527, lt64(v545, bsl_w(v553, v550, splat64(18446744073709551615u64 as u64))), v525);
																												v559 = v556;
																												break 'b129;
																											} else {
																												v559 = v525;
																												break 'b129;
																											}
																										}
																										v560 = bsl_r(v517, v559, v515);
																										v531 = v560;
																										break 'b128;
																									} else {
																										v531 = v515;
																										break 'b128;
																									}
																								}
																								v533 = bsl_r(v504, and_r(v531, splat(1)), splat((0i64 as i32) as u32));
																								v521 = v533;
																								break 'b123;
																							} else {
																								v521 = splat((0i64 as i32) as u32);
																								break 'b123;
																							}
																						}
																						v522 = bsl_r(v498, v521, splat((1i64 as i32) as u32));
																						v508 = v522;
																						break 'b120;
																					} else {
																						v508 = splat((1i64 as i32) as u32);
																						break 'b120;
																					}
																				}
																				v510 = cne_r(v508, R([vdupq_n_u32(0); 2]));
																				v511 = and_r(v489, v510);
																				v512 = any(&v511);
																				if v512 {
																					v562 = bsl_r(v511, v408, v379);
																					v563 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v511, v563, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v565 = fla(cx.fp as u64 + 15624, 48);
																					v566 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v511, v566, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v568 = fla(cx.fp as u64 + 15632, 48);
																					v569 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v511, v569, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v571 = fla(cx.fp as u64 + 15640, 48);
																					v572 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v511, v572, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v574 = fla(cx.fp as u64 + 15648, 48);
																					v575 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v511, v575, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v577 = fla(cx.fp as u64 + 15656, 48);
																					v578 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u32(v511, v578, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v580 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u32(v511, v580, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v582 = bsl_r(v511, v494, v380);
																					(v438, v439, v440, v441) = (v487, v486, v562, v582);
																					break 'b101;
																				} else {
																					(v438, v439, v440, v441) = (v487, v486, v379, v380);
																					break 'b101;
																				}
																			} else {
																				(v438, v439, v440, v441) = (v487, v486, v379, v380);
																				break 'b101;
																			}
																		} else {
																			(v438, v439, v440, v441) = (v377, v378, v379, v380);
																			break 'b101;
																		}
																	} else {
																		(v438, v439, v440, v441) = (v377, v378, v379, v380);
																		break 'b101;
																	}
																}
																v442 = bic_r(v392, v438);
																v443 = any(&v442);
																if v443 {
																	v586 = bsl_r(v442, add_r(v376, splat(1u32 as u32)), v376);
																	(v375, v376, v377, v378, v379, v380) = (v442, v586, v438, v439, v440, v441);
																	continue 'l66;
																} else {
																	(v383, v384, v385, v386) = (v438, v440, v439, v441);
																	break 'b80;
																}
															} else {
																(v383, v384, v385, v386) = (v377, v379, v378, v380);
																break 'b80;
															}
														} else {
															(v383, v384, v385, v386) = (v377, v379, v378, v380);
															break 'b80;
														}
													}
													v387 = bic_r(v296, v383);
													v388 = any(&v387);
													if v388 {
														v590 = ceq_r(v384, splat(4294967295u32 as u32));
														v591 = and_r(v387, v590);
														v592 = bsl_r(v591, splat(if false { u32::MAX } else { 0 }), v385);
														v593 = orr_r(v383, v591);
														v594 = bic_r(v387, v294);
														v595 = bic_r(v594, v593);
														v596 = any(&v595);
														if v596 {
															'b102: {
																v600 = ceq_r(v386, R([vdupq_n_u32(0); 2]));
																v601 = and_r(v595, v600);
																v603 = bsl_r(v601, add_r(v113, splat(1u32 as u32)), v113);
																v604 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v595, v310, v143, v144);
																v605 = bsl_w(v595, v604, v143);
																v606 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
																v607 = ge64(splat64(4294967295u64 as u64), v144);
																v610 = and_r(v607, ge64(splat64(4294967295u64 as u64), v606));
																v611 = and_r(v595, v610);
																v613 = shr64(mul64(v144, v606), (16u64 as u32) % 64);
																v614 = bic_r(v595, v294);
																v615 = bic_r(v614, v611);
																v616 = any(&v615);
																if v616 {
																	v620 = ge64(v144, v606);
																	v621 = bic_r(v615, v620);
																	v622 = bsl_w(v621, v606, v144);
																	v623 = bsl_w(v621, v144, v606);
																	v625 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v615, shr64(v622, (16u64 as u32) % 64), v623);
																	v626 = bsl_w(v615, v625, v613);
																	v629 = v626;
																	break 'b102;
																} else {
																	v629 = v613;
																	break 'b102;
																}
															}
															'b110: {
																v630 = bsl_w(v595, v629, v144);
																if a7 {
																	v635 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v384), R([vdupq_n_u32(0); 2])));
																	v636 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
																	sta_u8(v635, v595, and_r(v636, splat(0xff)));
																	v639 = add_r(v67, splat(152u32 as u32));
																	v643 = add64(a6, cat_w(add_r(v639, mul_r(splat(4u32 as u32), v384)), R([vdupq_n_u32(0); 2])));
																	v644 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v646 = lt64(splat64(4294967295u64 as u64), v644);
																	v647 = bic_r(v595, v646);
																	v648 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	sta_u32(v643, v595, bsl_r(v647, (lo::<2, 4>(v648)), splat(4294967295u32 as u32)));
																	v655 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v114), R([vdupq_n_u32(0); 2])));
																	sta_u8(v655, v595, and_r(v384, splat(0xff)));
																	break 'b110;
																} else {
																	break 'b110;
																}
															}
															v661 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v384, R([vdupq_n_u32(0); 2]))), splat(63)));
															v663 = bsl_w(v595, orr_r(v115, v661), v115);
															v665 = bsl_w(v595, orr_r(v141, v661), v141);
															v667 = bsl_r(v595, add_r(v114, splat(1u32 as u32)), v114);
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v665, v592, v605, v630, v603, v667, v663);
															break 'b42;
														} else {
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v141, v592, v143, v144, v113, v114, v115);
															break 'b42;
														}
													} else {
														(v300, v301, v302, v303, v304, v305, v306, v307) = (v383, v141, v385, v143, v144, v113, v114, v115);
														break 'b42;
													}
												}
											}
										} else {
											(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
											break 'b42;
										}
									} else {
										(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
										break 'b42;
									}
								}
								v308 = bic_r(v123, v300);
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v308, v301, v300, v302, v303, v304, v305, v306, v307);
								continue 'l7;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v118 = bic_r(v7, v109);
				v119 = any(&v118);
				if v119 {
					'b31: {
						if a7 {
							if v119 {
								(v678, v679) = (0u32, v114);
								'l36: loop {
									'b49: {
										v680 = (v678 as u64);
										v684 = eq64(and_r(shr64(v115, (v680 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v685 = and_r(v118, v684);
										v686 = any(&v685);
										if v686 {
											v693 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v679), R([vdupq_n_u32(0); 2])));
											sta_u8(v693, v685, splat(((v678 as u8)) as u32));
											v697 = bsl_r(v685, add_r(v679, splat(1u32 as u32)), v679);
											v700 = v697;
											break 'b49;
										} else {
											v700 = v679;
											break 'b49;
										}
									}
									if v119 {
										v702 = v678.wrapping_add(1u32);
										if v119 {
											if ((v702 < 64u32)) {
												(v678, v679) = (v702, v700);
												continue 'l36;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						} else {
							break 'b31;
						}
					}
					sta_u64(a4, v118, v111);
					sta_u32(a5, v118, v113);
					sta_u32(a8, v118, v114);
					v676 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v110);
					v81 = v676;
					break 'b5;
				} else {
					v81 = v110;
					break 'b5;
				}
			}
		} else {
			v79 = i5513bfd4fc96a61b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v35, v39, a2, a3, v44, v49, v54, a7, v59);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `enc_put`, called.
pub(super) unsafe fn ib2498bee15f97922(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i8f04f6fd7a8904ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i8f04f6fd7a8904ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `order_open`'s chunk of every lane.
pub(super) unsafe fn ib24d004c35cd35c3(cx: Cx) {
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
	i3ae921297ce25e01(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_run_start`, called.
pub(super) unsafe fn ib25f13895849d26e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe fn ib27e772941272f3d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<4>;
	let mut v136: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<2>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 55808);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 216);
				v113 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v67, v70, true);
				v115 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v100, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v100, 216);
				v118 = fla(cx.fp as u64 + 33792, 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v120);
				v122 = fla(cx.fp as u64 + 20180, 216);
				v123 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v124 = fla(cx.fp as u64 + 35840, 64);
				v126 = splat(if ((v121 == v121)) { u32::MAX } else { 0 });
				v127 = bic_r(v100, v126);
				v128 = any(&v127);
				if v128 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, splat64(v121 as u64), v123);
					v132 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v100, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v121, v123);
					v136 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v100, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v100, 64);
				v140 = (((v119 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v140);
				v142 = fla(cx.fp as u64 + 20144, 216);
				v143 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
				v145 = lda_u32(add64(v143, splat64(340u64 as u64)), v100);
				v148 = bsl_r(v100, cne_r(v145, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
				v149 = and_r(v100, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v149, 64);
					v154 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v159 = fla(cx.fp as u64 + 38912, 64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
				v161 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v163 = lda_u32(add64(v161, splat64(8u64 as u64)), v100);
				v166 = ceq_r(cne_r(v163, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v167 = and_r(v100, v166);
				v168 = any(&v167);
				if v168 {
					ic7d2bc3f96f1a1be(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v167, v112, v141);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v174 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v174);
				i6fe49bed0c79708a(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v112, v118, v141, v175);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
				v178 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v100);
				v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v184 = and_r(v100, v183);
				v185 = any(&v184);
				if v185 {
					v187 = v78.wrapping_add(372u64);
					v189 = (((v141.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v187 as u64)) as *mut u32).write_unaligned(((v189 as u32)));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
			v195 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
			v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v100);
			v199 = cne_r(v197, splat(0u32 as u32));
			v200 = and_r(v100, v199);
			v201 = any(&v200);
			if v201 {
				v203 = v78.wrapping_add(360u64);
				v204 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
				(((v203 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v206))[last(&v200)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe fn ib29400c32a51a777(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i479feec092b333db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn ib2f1f23dec269cc8(cx: Cx) {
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
	i75c777efa782e091(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `uglycl_gate_run_items_inner`, called.
pub(super) unsafe fn ib2f6b3b821ca71b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn ib2fc248ef34d10b9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_guard_inner`, called.
pub(super) unsafe fn ib31a65f9b3fce6d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<2>) {
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: u64;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v108: R<2>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v147: R<2>;
	let mut v152: u32;
	let mut v160: u32;
	let mut v174: u32;
	let mut v182: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = fla(cx.fp as u64 + 7680, 176);
		v78 = fla(cx.fp as u64 + 13312, 176);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64 + 38400);
		cpy(at((cx.fp as u64 + 13312), iota(0), 176), [(v80 as u64); 8], &v74, 176);
		cpy(at((cx.fp as u64 + 7680), iota(0), 176), at((cx.fp as u64 + 13312), iota(0), 176), &v74, 176);
		v83 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, splat(v48 as u32));
		v84 = fla(cx.fp as u64 + 19200, 32);
		zro(at((cx.fp as u64 + 19200), iota(0), 32), &v74, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v50 as u32), |j| (((cx.fp as u64 + 19200)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 19204, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v52 as u32), |j| (((cx.fp as u64 + 19204)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v89 = fla(cx.fp as u64 + 19208, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v54 as u32), |j| (((cx.fp as u64 + 19208)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 19212, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v56 as u32), |j| (((cx.fp as u64 + 19212)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v93 = fla(cx.fp as u64 + 19216, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v58 as u32), |j| (((cx.fp as u64 + 19216)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 19220, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v60 as u32), |j| (((cx.fp as u64 + 19220)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v97 = fla(cx.fp as u64 + 19224, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v62 as u32), |j| (((cx.fp as u64 + 19224)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 19228, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v64 as u32), |j| (((cx.fp as u64 + 19228)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		(v103, v104, v105) = (v74, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					v115 = clt_r(v104, splat(v66 as u32));
					v118 = and_r(v115, clt_r(v104, splat(8u32 as u32)));
					v119 = and_r(v103, v118);
					v120 = any(&v119);
					if v120 {
						v123 = add64(v83, splat64(320u64 as u64));
						v127 = lda_u32(add64(v84, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v119);
						v131 = lda_u32(add64(v123, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2]))), v119);
						v133 = and_r(cne_r(v131, splat(0u32 as u32)), splat(1));
						v139 = ceq_r(v133, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(splat(v68 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v104.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
						v140 = and_r(v119, v139);
						v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v105);
						v142 = bic_r(v119, v73);
						v143 = any(&v142);
						if v143 {
							v147 = bsl_r(v142, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105) = (v142, v147, v141);
							continue 'l3;
						} else {
							v108 = v141;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v152 = 0u32;
						'l17: loop {
							'b21: {
								if v113 {
									v160 = 0u32;
									'l20: loop {
										(((a2.wrapping_add((((v152.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v160) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v174 = v160.wrapping_add(1u32);
											if v113 {
												if ((v174 < 32u32)) {
													v160 = v174;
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
							if v113 {
								v182 = v152.wrapping_add(1u32);
								if v113 {
									if ((v182 < v70)) {
										v152 = v182;
										continue 'l17;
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
	} else {
		return ;
	}
}

/// `wave_source_scan`'s chunk of every lane.
pub(super) unsafe fn ib33a7a9a232fdd3b(cx: Cx) {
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
	if7941d97403c4da2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan_items`'s chunk of every lane.
pub(super) unsafe fn ib35a95a865fbf154(cx: Cx) {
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
	i70a049965c05620d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranges`'s chunk of every lane.
pub(super) unsafe fn ib370fa57b0a3161e(cx: Cx) {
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
	i4c4b825d49073856(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_hi`, called.
pub(super) unsafe fn ib3802049aec2c3c3(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `wv_scans`, called.
pub(super) unsafe fn ib38af845e98b3672(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v99: R<2>;
	'b3: {
		v2 = k;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, a1), 1);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add_r(a1, splat(12u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v23), 1);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a1, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v44 = bsl_r(v34, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(a1, splat(8u32 as u32));
			v56 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			(v61, v62, v63, v64) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(v62, v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v81 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v62))));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v81), 1);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v99 = bsl_r(v94, add_r(v62, splat(1u32 as u32)), v62);
								(v61, v62, v63, v64) = (v94, v99, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}


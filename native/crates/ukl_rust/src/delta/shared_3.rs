//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_sort`'s chunk of every lane.
pub(super) unsafe fn i0bc7a8a80dd62a30(cx: Cx) {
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
	ie35d118f2d5d5123(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_level`, called.
pub(super) unsafe fn i0c2b7797b66c4ec6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v18: u64;
	let mut v24: i64;
	let mut v37: bool;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v78: u64;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v111: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v408: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v372: bool;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: u32;
	let mut v379: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<4>;
	let mut v402: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v18 = 0u64;
	v24 = 0i64;
	v37 = false;
	v38 = (((a3 as u64)) as *const u64).read_unaligned();
	v40 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v41 = a4.wrapping_add(324u64);
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v42 as u32), a5), splat(0u32 as u32))));
	v49 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v46), 1);
	v51 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v53 = add_r(splat(v51 as u32), mul_r(splat(4u32 as u32), v49));
	v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = add_r(v56, splat(24u32 as u32));
	v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v57), 1);
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(35072);
	core::ptr::copy((a0 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v64 = v62.wrapping_add(200u64);
	core::ptr::copy((a3 as u64) as *const u8, (v64 as u64) as *mut u8, 48);
	v66 = (fp as u64).wrapping_add(43008);
	v67 = v66.wrapping_add(0u64);
	v68 = v62.wrapping_add(0u64);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v70 = v66.wrapping_add(200u64);
	core::ptr::copy((v64 as u64) as *const u8, (v70 as u64) as *mut u8, 48);
	(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a4);
	v78 = (fp as u64).wrapping_add(16640);
	core::ptr::copy((v66 as u64) as *const u8, (v78 as u64) as *mut u8, 248);
	core::ptr::copy((v78 as u64) as *const u8, (v61 as u64) as *mut u8, 248);
	(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v5, 0u32, splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v18 as u64), splat(v16 as u32), splat64(v24 as u64), splat64(v18 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v109 = any(&v82);
			if v109 {
				v115 = clt_r(splat(v83 as u32), v60);
				v116 = and_r(v82, v115);
				v117 = any(&v116);
				if v117 {
					'b11: {
						v120 = iff39866c657b96e9(cx, fp.wrapping_add(27136), v116, a1, v49, v83);
						v122 = add64(splat64(a1 as u64), cat_w(v120, R([vdupq_n_u32(0); 2])));
						v123 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v120), 1);
						v124 = bsl_r(v116, v123, v84);
						v125 = ceq_r(v124, splat(6u32 as u32));
						v128 = bsl_r(v116, orr_r(v125, ceq_r(v124, splat(8u32 as u32))), v85);
						v129 = v128;
						v130 = and_r(v116, v129);
						v131 = orr_r(v86, v130);
						v132 = bic_r(v116, v131);
						v133 = any(&v132);
						if v133 {
							'b12: {
								v136 = add_r(v120, splat(24u32 as u32));
								v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
								v139 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v132, v136), 1);
								v140 = bsl_r(v132, v139, v87);
								v141 = ceq_r(v140, splat(4294967295u32 as u32));
								v142 = v141;
								v143 = bic_r(v132, v142);
								v144 = any(&v143);
								if v144 {
									v170 = add_r(v120, splat(12u32 as u32));
									v173 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v143, v170), 1);
									v175 = bsl_r(v143, and_r(v173, splat(255u32 as u32)), v88);
									v177 = bsl_r(v143, cne_r(v175, splat(255u32 as u32)), v141);
									(v180, v181) = (v177, v175);
									break 'b12;
								} else {
									(v180, v181) = (v141, v88);
									break 'b12;
								}
							}
							'b17: {
								v182 = v180;
								v183 = bic_r(v132, v182);
								v184 = any(&v183);
								if v184 {
									v186 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v183, v120), 1);
									v187 = bsl_r(v183, v186, v89);
									v189 = bsl_r(v183, ceq_r(v187, splat(7u32 as u32)), v180);
									(v192, v193) = (v189, v187);
									break 'b17;
								} else {
									(v192, v193) = (v180, v89);
									break 'b17;
								}
							}
							v194 = v192;
							v195 = and_r(v132, v194);
							v196 = bic_r(v132, v195);
							v197 = any(&v196);
							if v197 {
								'b22: {
									v199 = add_r(v120, splat(4u32 as u32));
									v202 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v196, v199), 1);
									v203 = bsl_r(v196, v202, v90);
									v204 = i967fc59755a8942a(cx, fp.wrapping_add(27136), v196, a2, v203);
									v205 = ceq_r(v204, splat(4294967295u32 as u32));
									v206 = v205;
									v207 = bic_r(v196, v206);
									v208 = any(&v207);
									if v208 {
										v214 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v217 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v207, v214), 1);
										v218 = bsl_r(v207, v217, v91);
										v220 = bsl_r(v207, ceq_r(v218, splat(4294967295u32 as u32)), v205);
										(v223, v224) = (v220, v218);
										break 'b22;
									} else {
										(v223, v224) = (v205, v91);
										break 'b22;
									}
								}
								'b25: {
									v225 = v223;
									v226 = bic_r(v196, v225);
									v227 = any(&v226);
									if v227 {
										v232 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(4u32 as u32))));
										v235 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v232), 1);
										v236 = bsl_r(v226, v235, v92);
										v238 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v241 = add_r(add_r(splat(v238 as u32), mul_r(splat(128u32 as u32), v236)), splat(8u32 as u32));
										v244 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v226, v241), 1);
										v246 = bsl_r(v226, cne_r(v244, splat(0u32 as u32)), v93);
										v248 = bsl_r(v226, ceq_r(v246, R([vdupq_n_u32(0); 2])), v223);
										(v251, v252, v253) = (v248, v236, v246);
										break 'b25;
									} else {
										(v251, v252, v253) = (v223, v92, v93);
										break 'b25;
									}
								}
								v254 = v251;
								v255 = and_r(v196, v254);
								v256 = orr_r(v195, v255);
								v257 = bic_r(v196, v131);
								v258 = bic_r(v257, v256);
								v259 = any(&v258);
								if v259 {
									'b30: {
										v261 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v136), 1);
										v262 = bsl_r(v258, v261, v94);
										v263 = add_r(splat(4u32 as u32), v262);
										v264 = (((v41 as u64)) as *const u32).read_unaligned();
										v265 = bsl_r(v258, splat(v264 as u32), v95);
										v270 = bsl_r(v258, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v265, a5), v263))), v96);
										v273 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v258, v270), 1);
										v274 = add_r(v120, splat(12u32 as u32));
										v276 = add64(splat64(a1 as u64), cat_w(v274, R([vdupq_n_u32(0); 2])));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v258, v274), 1);
										v280 = bsl_r(v258, and_r(R(core::array::from_fn(|r| vshlq_u32(v277.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v97);
										v282 = ceq_r(v280, splat(2u32 as u32));
										v283 = and_r(v258, v282);
										v284 = bic_r(v258, v282);
										v285 = any(&v283);
										if v285 {
											v288 = i4f5b3fd628e09d21(cx, fp.wrapping_add(27136), v283, a2, a3, v204);
											v289 = bsl_r(v283, v288, v98);
											v292 = v289;
											break 'b30;
										} else {
											v292 = v98;
											break 'b30;
										}
									}
									'b33: {
										v293 = bsl_r(v284, splat(4294967295u32 as u32), v292);
										v294 = ceq_r(v293, splat(4294967295u32 as u32));
										v297 = and_r(v294, cne_r(and_r(v273, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v298 = v297;
										v299 = and_r(v258, v298);
										v300 = any(&v299);
										if v300 {
											v302 = ib9f3aa33155a9466(cx, fp.wrapping_add(27136), v299, a2, a3, v204);
											v304 = bsl_r(v299, cne_r(v302, splat(4294967295u32 as u32)), v297);
											v307 = v304;
											break 'b33;
										} else {
											v307 = v297;
											break 'b33;
										}
									}
									'b36: {
										v308 = v307;
										v309 = and_r(v258, v308);
										v310 = bic_r(v258, v308);
										v311 = any(&v309);
										if v311 {
											v313 = ib9f3aa33155a9466(cx, fp.wrapping_add(27136), v309, a2, a3, v204);
											v314 = ib9f3aa33155a9466(cx, fp.wrapping_add(27136), v309, a2, a3, v204);
											v315 = add_r(splat(v40 as u32), v314);
											v319 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v309, v315), 4);
											v320 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(35328), v309, a0, v319);
											v321 = bsl_w(v309, v320, v99);
											v323 = lda_u32(add64(v321, splat64(344u64 as u64)), v309);
											v324 = bsl_r(v309, v323, v100);
											v326 = i054b7d4ceba75314(cx, fp.wrapping_add(27136), v309, a0, a3, v313, v273, sub_r(v324, splat(1u32 as u32)));
											v327 = bsl_w(v309, v326, v101);
											(v330, v331, v332) = (v327, v321, v324);
											break 'b36;
										} else {
											(v330, v331, v332) = (v101, v99, v100);
											break 'b36;
										}
									}
									'b41: {
										v333 = any(&v310);
										if v333 {
											'b42: {
												v336 = cne_r(v293, splat(4294967295u32 as u32));
												v337 = and_r(v310, v336);
												v338 = bic_r(v310, v336);
												v339 = any(&v337);
												if v339 {
													v354 = add_r(splat(v40 as u32), v293);
													v358 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v337, v354), 4);
													v359 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(35328), v337, a0, v358);
													v360 = bsl_w(v337, v359, v102);
													v362 = lda_u32(add64(v360, splat64(344u64 as u64)), v337);
													v363 = bsl_r(v337, v362, v103);
													v365 = i336346870f4ace29(cx, fp.wrapping_add(27136), v337, v360, v273, sub_r(v363, splat(1u32 as u32)));
													v366 = bsl_w(v337, v365, v330);
													(v369, v370, v371) = (v366, v360, v363);
													break 'b42;
												} else {
													(v369, v370, v371) = (v330, v102, v103);
													break 'b42;
												}
											}
											v372 = any(&v338);
											if v372 {
												v374 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v338, v274), 1);
												v377 = bsl_r(v338, and_r(R(core::array::from_fn(|r| vshlq_u32(v374.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v104);
												v378 = (((v41 as u64)) as *const u32).read_unaligned();
												v379 = bsl_r(v338, splat(v378 as u32), v105);
												v384 = bsl_r(v338, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v379, a5), splat(2u32 as u32)))), v106);
												v387 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v338, v384), 1);
												v389 = i96cf5b050eddcc12(cx, fp.wrapping_add(27136), v338, v61, a5, v204, v377, v387);
												v393 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v204), splat(1u32 as u32))));
												v396 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v338, v393), 1);
												v397 = bsl_r(v338, v396, v107);
												v398 = sub_r(v397, splat(1u32 as u32));
												v399 = i50b61d96b4baee80(cx, fp.wrapping_add(36864), v338, a0, v389, v273);
												v400 = fla((fp as u64).wrapping_add(33536), 80);
												ie62daab242077964(cx, fp.wrapping_add(36864), v338, a0, v399);
												v402 = fla((fp as u64).wrapping_add(45568), 80);
												cpyb((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(45568), &v338, 80);
												v404 = i895ddc96e08d92c1(cx, fp.wrapping_add(36864), v338, v400, v273, v398);
												v405 = bsl_w(v338, v404, v369);
												(v342, v343, v344, v345, v346, v347, v348) = (v405, v370, v371, v377, v379, v384, v397);
												break 'b41;
											} else {
												(v342, v343, v344, v345, v346, v347, v348) = (v369, v370, v371, v104, v105, v106, v107);
												break 'b41;
											}
										} else {
											(v342, v343, v344, v345, v346, v347, v348) = (v330, v102, v103, v104, v105, v106, v107);
											break 'b41;
										}
									}
									v350 = lt64s(v108, v342);
									v351 = and_r(v258, v350);
									v352 = bsl_w(v351, v342, v108);
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v262, v265, v270, v280, v293, v331, v332, v342, v343, v344, v345, v346, v347, v348, v352);
									break 'b11;
								} else {
									(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v203, v224, v252, v253, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
									break 'b11;
								}
							} else {
								(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v140, v181, v193, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
								break 'b11;
							}
						} else {
							(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168) = (v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108);
							break 'b11;
						}
					}
					if v133 {
						v408 = v83.wrapping_add(1u32);
						(v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108) = (v132, v408, v124, v128, v131, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168);
						continue 'l1;
					} else {
						v111 = v168;
						break 'b6;
					}
				} else {
					v111 = v108;
					break 'b6;
				}
			} else {
				v111 = v108;
				break 'b6;
			}
		}
		return add64(v111, splat64((1i64 as i64) as u64));
	}
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn i0c34c6ea7b5319ad(cx: Cx) {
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
	if726a3736550ea57(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe fn i0c48c54124580c9f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i0c9a353ba59890e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_size`, called.
pub(super) unsafe fn i0d4248881e35a6d8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i6f7dc8465d3da132(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `phase_ixplace`, called.
pub(super) unsafe fn i0d628dae963a99b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) {
	let mut v7: R<2>;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v77: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v184: R<4>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u32;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v164: R<2>;
	v7 = k;
	v28 = (((a1 as u64)) as *const u64).read_unaligned();
	v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v31 = (fp as u64).wrapping_add(3584);
	core::ptr::copy((a2 as u64) as *const u8, (v31 as u64) as *mut u8, 472);
	v33 = (fp as u64).wrapping_add(3804);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	v35 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(splat(v34 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v36 = (((v33 as u64)) as *const u32).read_unaligned();
	v37 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(splat(v36 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v38 = (((v31 as u64)) as *const u32).read_unaligned();
	v40 = cge_r(v35, splat(v38 as u32));
	v41 = and_r(v7, v40);
	v42 = bic_r(v7, v41);
	v43 = any(&v42);
	if v43 {
		'b7: {
			v45 = i45a2d9f9fb06bcef(cx, fp.wrapping_add(20992), v42, a0, v31, v35);
			v47 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), a4));
			v50 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v42, v47), 1);
			v51 = (fp as u64).wrapping_add(3588);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = cge_r(v35, splat(v52 as u32));
			v55 = and_r(v42, v54);
			v56 = any(&v55);
			if v56 {
				'b8: {
					v59 = (((v33 as u64)) as *const u32).read_unaligned();
					v60 = bsl_r(v55, { let w0 = words2(v50); let w1 = words2(splat(v59 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v61 = add_r(v45, splat(40u32 as u32));
					v64 = cat_w(and_r(v61, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v67 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v61), 1);
					v71 = lo::<2, 4>(add64(v64, mul64(sx64(v67), splat64((4i64 as i64) as u64))));
					v73 = add_r(v71, mul_r(splat(4u32 as u32), v37));
					v75 = add64(splat64(a0 as u64), cat_w(v73, R([vdupq_n_u32(0); 2])));
					v76 = (fp as u64).wrapping_add(3808);
					v77 = (((v76 as u64)) as *const u32).read_unaligned();
					stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v73, 1, v55, add_r(splat(v77 as u32), v60));
					v80 = add_r(v45, splat(72u32 as u32));
					v81 = add_r(v80, splat(4u32 as u32));
					v84 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
					v86 = cne_r(v84, splat(0u32 as u32));
					v87 = and_r(v55, v86);
					v88 = any(&v87);
					if v88 {
						v97 = cat_w(and_r(v80, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v100 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v87, v80), 1);
						v106 = add64(splat64(a0 as u64), cat_w((lo::<2, 4>(add64(v97, mul64(sx64(v100), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v108 = add64(v106, cat_w(v37, R([vdupq_n_u32(0); 2])));
						v109 = v31.wrapping_add(232u64);
						v110 = v31.wrapping_add(56u64);
						v111 = cat_w(v35, R([vdupq_n_u32(0); 2]));
						v113 = add64(splat64(v110 as u64), mul64(v111, splat64(32u64 as u64)));
						v114 = v31.wrapping_add(16u64);
						v117 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v87, v35), 4);
						v118 = i1ad18e69abd67989(cx, fp.wrapping_add(20992), v87, splat64(v109 as u64), v60, v113, v117);
						sta_u8_o(v108, v87, and_r(v118, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v123 = add_r(v45, splat(56u32 as u32));
					v124 = add_r(v123, splat(4u32 as u32));
					v127 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v124), 1);
					v128 = cne_r(v127, splat(0u32 as u32));
					v129 = v128;
					v130 = and_r(v55, v129);
					v134 = and_r(v128, ceq_r(and_r(v37, splat(63)), splat(0u32 as u32)));
					v135 = and_r(v55, v134);
					v136 = any(&v135);
					if v136 {
						v140 = cat_w(and_r(v123, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v143 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v123), 1);
						v147 = lo::<2, 4>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
						v150 = add_r(v147, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-6))))));
						v152 = add64(splat64(a0 as u64), cat_w(v150, R([vdupq_n_u32(0); 2])));
						v153 = v31.wrapping_add(232u64);
						v154 = v31.wrapping_add(56u64);
						v159 = ld_u32((0u64.wrapping_add((v154 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v135, v35), 32);
						v160 = i97fc8438eff5f165(cx, fp.wrapping_add(20992), v135, v153, v60, v159);
						stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v150, 1, v135, v160);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v164 = orr_r(v41, v55);
				v91 = v164;
				break 'b7;
			} else {
				v91 = v41;
				break 'b7;
			}
		}
		v92 = bic_r(v42, v91);
		v93 = any(&v92);
		if v93 {
			v166 = (fp as u64).wrapping_add(21248);
			core::ptr::copy((v31 as u64) as *const u8, (v166 as u64) as *mut u8, 472);
			v168 = i45a2d9f9fb06bcef(cx, fp.wrapping_add(37376), v92, a0, v166, v35);
			v169 = add_r(v168, splat(4u32 as u32));
			v172 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v92, v169), 1);
			v174 = cne_r(v172, splat(0u32 as u32));
			v175 = and_r(v92, v174);
			v176 = orr_r(v91, v175);
			v177 = bic_r(v92, v176);
			v178 = any(&v177);
			if v178 {
				v181 = add_r(v45, splat(40u32 as u32));
				v182 = (!3u32);
				v184 = cat_w(and_r(v181, splat(v182 as u32)), R([vdupq_n_u32(0); 2]));
				v187 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v181), 1);
				v191 = lo::<2, 4>(add64(v184, mul64(sx64(v187), splat64((4i64 as i64) as u64))));
				v192 = mul_r(splat(4u32 as u32), v37);
				v193 = add_r(v191, v192);
				v195 = add64(splat64(a0 as u64), cat_w(v193, R([vdupq_n_u32(0); 2])));
				v196 = (fp as u64).wrapping_add(3808);
				v197 = (((v196 as u64)) as *const u32).read_unaligned();
				v198 = (((v33 as u64)) as *const u32).read_unaligned();
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v193, 1, v177, add_r(splat(v197 as u32), bsl_r(v177, { let w0 = words2(v50); let w1 = words2(splat(v198 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
				v202 = add_r(v45, splat(48u32 as u32));
				v204 = cat_w(and_r(v202, splat(v182 as u32)), R([vdupq_n_u32(0); 2]));
				v207 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v202), 1);
				v212 = add_r((lo::<2, 4>(add64(v204, mul64(sx64(v207), splat64((4i64 as i64) as u64))))), v192);
				v214 = add64(splat64(a0 as u64), cat_w(v212, R([vdupq_n_u32(0); 2])));
				v216 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), v50));
				v219 = ldg_u64_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v177, v216), 1);
				v221 = lo::<2, 4>(shr64(v219, (32u64 as u32) % 64));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v212, 1, v177, and_r(v221, splat(((!1u32)) as u32)));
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

/// `consolidate_enc`'s chunk of every lane.
pub(super) unsafe fn i0db8b249b10eb931(cx: Cx) {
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
	i32a2ce358fb0b2b0(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_find`, called.
pub(super) unsafe fn i0dc03c1a1d5899b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v19: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(320u64 as u64)), v21);
						v36 = bsl_r(v21, v35, v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64)) as u64)), v39);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `k0_walk`, called.
pub(super) unsafe fn i0dc588c4eb0f8df5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v276: i64;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v458: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v315: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v375: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v349: i64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v388: i64;
	let mut v389: R<4>;
	let mut v390: i64;
	let mut v392: i64;
	let mut v393: R<4>;
	let mut v397: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v408: R<2>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v428: i64;
	let mut v429: i64;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v445: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = idadcab721bee3ac7(cx, fp.wrapping_add(6144), v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = i233dc785b255407d(cx, fp.wrapping_add(6144), v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = i749b41b4df626a5a(cx, fp.wrapping_add(6144), v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i29060cc3425ad089(cx, fp.wrapping_add(5120), v106, a0, a2, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v110, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v114 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v115 = orr_r(v54, v80);
						(v118, v119) = (v115, v114);
						break 'b17;
					} else {
						(v118, v119) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v120 = bic_r(v77, v118);
				v121 = any(&v120);
				if v121 {
					'b22: {
						v123 = id11b76c5e5a16e10(cx, fp.wrapping_add(5120), v120, a0, v76, 29u32);
						v125 = cne_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(v76)[last(&v126)] as u32));
							v131 = bsl_r(v126, splat(6u32 as u32), v119);
							v132 = orr_r(v118, v126);
							(v135, v136) = (v132, v131);
							break 'b22;
						} else {
							(v135, v136) = (v118, v119);
							break 'b22;
						}
					}
					v137 = bic_r(v120, v135);
					v138 = any(&v137);
					if v138 {
						'b27: {
							v140 = i3dd322fe05a43263(cx, fp.wrapping_add(5120), v137, a0, a2, 28u32);
							v142 = cne_r(v140, splat(4294967295u32 as u32));
							v143 = and_r(v137, v142);
							v144 = any(&v143);
							if v144 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v148 = bsl_r(v143, splat(7u32 as u32), v136);
								v149 = orr_r(v135, v143);
								(v152, v153) = (v149, v148);
								break 'b27;
							} else {
								(v152, v153) = (v135, v136);
								break 'b27;
							}
						}
						v154 = bic_r(v137, v152);
						v155 = any(&v154);
						if v155 {
							v157 = (fp as u64).wrapping_add(1792);
							v158 = i2af47f836b208001(cx, fp.wrapping_add(5120), v154, a0, v76, v157, a3);
							v160 = cne_r(v158, splat(4294967295u32 as u32));
							v161 = and_r(v154, v160);
							v162 = bsl_r(v161, v158, v153);
							v163 = orr_r(v152, v161);
							v164 = bic_r(v154, v163);
							v165 = any(&v164);
							if v165 {
								'b34: {
									v168 = a0.wrapping_add(168u64);
									v169 = (((v168 as u64)) as *const i64).read_unaligned();
									v170 = (a2 as i64);
									v171 = (((v157 as u64)) as *const i64).read_unaligned();
									id23f80971ff01892(cx, fp.wrapping_add(5120), v164, a1, 0u32, splat64(v169 as u64), splat64(v170 as u64), splat64(v171 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v173 = id11b76c5e5a16e10(cx, fp.wrapping_add(5120), v164, a0, v76, 30u32);
									v175 = cne_r(v173, splat(4294967295u32 as u32));
									v176 = and_r(v164, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i617781020593faa5(cx, fp.wrapping_add(5120), v176, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v173, a3);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v176, v182);
										v184 = bsl_r(v183, v180, v162);
										v185 = orr_r(v163, v183);
										(v188, v189) = (v185, v184);
										break 'b34;
									} else {
										(v188, v189) = (v163, v162);
										break 'b34;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									v193 = i3dd322fe05a43263(cx, fp.wrapping_add(5120), v190, a0, a2, 27u32);
									v195 = ceq_r(v193, splat(4294967295u32 as u32));
									v196 = and_r(v190, v195);
									v197 = bsl_r(v196, splat(4294967295u32 as u32), v189);
									v198 = orr_r(v188, v196);
									v199 = bic_r(v190, v198);
									v200 = any(&v199);
									if v200 {
										'b41: {
											v203 = i749b41b4df626a5a(cx, fp.wrapping_add(6144), v199, a0, v193);
											v206 = cne_r(and_r(v203, splat(65535u32 as u32)), splat(23u32 as u32));
											v207 = and_r(v199, v206);
											v208 = any(&v207);
											if v208 {
												(((a3 as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v207)] as u32));
												v212 = bsl_r(v207, splat(8u32 as u32), v197);
												v213 = orr_r(v198, v207);
												(v216, v217) = (v213, v212);
												break 'b41;
											} else {
												(v216, v217) = (v198, v197);
												break 'b41;
											}
										}
										v218 = bic_r(v199, v216);
										v219 = any(&v218);
										if v219 {
											v221 = (((v58 as u64)) as *const u64).read_unaligned();
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = i233dc785b255407d(cx, fp.wrapping_add(6144), v218, v221, v60, v222, v193);
											(v226, v227, v228, v229, v230, v231, v232, v233) = (v218, v223, v216, splat(v8 as u32), splat((0i64 as i32) as u32), v217, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v234 = any(&v226);
													if v234 {
														v242 = cne_r(v227, splat(4294967295u32 as u32));
														v243 = and_r(v226, v242);
														v244 = any(&v243);
														if v244 {
															'b54: {
																v247 = i6b7ca3e600eb9f39(cx, fp.wrapping_add(5120), v243, a0, v227);
																v249 = ceq_r(v247, R([vdupq_n_u32(0); 2]));
																v250 = and_r(v243, v249);
																v251 = bic_r(v243, v250);
																v252 = bic_r(v251, v228);
																v253 = any(&v252);
																if v253 {
																	'b55: {
																		v256 = i749b41b4df626a5a(cx, fp.wrapping_add(6144), v252, a0, v227);
																		v258 = bsl_r(v252, and_r(v256, splat(65535u32 as u32)), v229);
																		v260 = ceq_r(v258, splat(25u32 as u32));
																		v261 = and_r(v252, v260);
																		v262 = bic_r(v252, v260);
																		v263 = any(&v261);
																		if v263 {
																			v276 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v277 = i3713dc68cd5daa51(cx, fp.wrapping_add(5120), v261, a0, a1, splat(a2 as u32), v230, splat64(v276 as u64), v227, a3);
																			v279 = cne_r(v277, splat(4294967295u32 as u32));
																			v280 = and_r(v261, v279);
																			v281 = bsl_r(v280, v277, v231);
																			v282 = orr_r(v228, v280);
																			(v285, v286) = (v281, v282);
																			break 'b55;
																		} else {
																			(v285, v286) = (v231, v228);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v287 = any(&v262);
																		if v287 {
																			'b65: {
																				v290 = ceq_r(v258, splat(26u32 as u32));
																				v291 = and_r(v262, v290);
																				v292 = bic_r(v262, v290);
																				v293 = any(&v291);
																				if v293 {
																					'b66: {
																						v305 = id11b76c5e5a16e10(cx, fp.wrapping_add(5120), v291, a0, v227, 33u32);
																						v307 = ceq_r(v305, splat(4294967295u32 as u32));
																						v308 = and_r(v291, v307);
																						v309 = any(&v308);
																						if v309 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v308)] as u32));
																							v318 = bsl_r(v308, splat(9u32 as u32), v285);
																							v319 = orr_r(v286, v308);
																							(v322, v323) = (v319, v318);
																							break 'b66;
																						} else {
																							(v322, v323) = (v286, v285);
																							break 'b66;
																						}
																					}
																					v324 = bic_r(v291, v250);
																					v325 = bic_r(v324, v322);
																					v326 = any(&v325);
																					if v326 {
																						'b78: {
																							v328 = i749b41b4df626a5a(cx, fp.wrapping_add(6144), v325, a0, v305);
																							v330 = bsl_r(v325, and_r(v328, splat(65535u32 as u32)), v232);
																							v332 = cne_r(v330, splat(25u32 as u32));
																							v333 = and_r(v325, v332);
																							v334 = any(&v333);
																							if v334 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v305)[last(&v333)] as u32));
																								v338 = bsl_r(v333, splat(10u32 as u32), v323);
																								v339 = orr_r(v322, v333);
																								(v342, v343) = (v339, v338);
																								break 'b78;
																							} else {
																								(v342, v343) = (v322, v323);
																								break 'b78;
																							}
																						}
																						v344 = bic_r(v325, v250);
																						v345 = bic_r(v344, v342);
																						v346 = any(&v345);
																						if v346 {
																							v349 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v350 = i3713dc68cd5daa51(cx, fp.wrapping_add(5120), v345, a0, a1, splat(a2 as u32), v230, splat64(v349 as u64), v305, a3);
																							v352 = cne_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v345, v352);
																							v354 = bsl_r(v353, v350, v343);
																							v355 = orr_r(v342, v353);
																							(v312, v313, v314) = (v354, v355, v330);
																							break 'b65;
																						} else {
																							(v312, v313, v314) = (v343, v342, v330);
																							break 'b65;
																						}
																					} else {
																						(v312, v313, v314) = (v323, v322, v232);
																						break 'b65;
																					}
																				} else {
																					(v312, v313, v314) = (v285, v286, v232);
																					break 'b65;
																				}
																			}
																			v315 = any(&v292);
																			if v315 {
																				'b77: {
																					v359 = ceq_r(v258, splat(27u32 as u32));
																					v360 = and_r(v292, v359);
																					v361 = bic_r(v292, v359);
																					v362 = any(&v360);
																					if v362 {
																						'b79: {
																							v365 = id11b76c5e5a16e10(cx, fp.wrapping_add(5120), v360, a0, v227, 35u32);
																							v367 = ceq_r(v365, splat(4294967295u32 as u32));
																							v368 = and_r(v360, v367);
																							v369 = any(&v368);
																							if v369 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v368)] as u32));
																								v378 = bsl_r(v368, splat(11u32 as u32), v312);
																								v379 = orr_r(v313, v368);
																								(v382, v383) = (v379, v378);
																								break 'b79;
																							} else {
																								(v382, v383) = (v313, v312);
																								break 'b79;
																							}
																						}
																						v384 = bic_r(v360, v250);
																						v385 = bic_r(v384, v382);
																						v386 = any(&v385);
																						if v386 {
																							v388 = (((v168 as u64)) as *const i64).read_unaligned();
																							v389 = sx64(v230);
																							v390 = ((-1i64 as i32) as i64);
																							v392 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v393 = ifc9b9d08e20716a5(cx, fp.wrapping_add(5120), v385, a0, v365);
																							id23f80971ff01892(cx, fp.wrapping_add(5120), v385, a1, 1u32, splat64(v388 as u64), splat64(v170 as u64), v389, v390, splat64(v392 as u64), v393);
																							if v386 {
																								(v397, v398, v399, v400, v401) = (v385, 0u32, v233, v383, v382);
																								'l88: loop {
																									'b91: {
																										if ((v398 == 0u32)) {
																											v406 = bsl_r(v397, splat(34u32 as u32), v399);
																											v410 = v406;
																											break 'b91;
																										} else {
																											v408 = bsl_r(v397, splat(36u32 as u32), v399);
																											v410 = v408;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v411 = (words2(v410)[first(&v397) & 7] as u32);
																										v412 = id11b76c5e5a16e10(cx, fp.wrapping_add(5120), v397, a0, v227, v411);
																										v414 = ceq_r(v412, splat(4294967295u32 as u32));
																										v415 = and_r(v397, v414);
																										v416 = any(&v415);
																										if v416 {
																											(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v415)] as u32));
																											v419 = bsl_r(v415, splat(12u32 as u32), v400);
																											v420 = orr_r(v401, v415);
																											(v423, v424) = (v420, v419);
																											break 'b94;
																										} else {
																											(v423, v424) = (v401, v400);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v425 = bic_r(v397, v423);
																										v426 = any(&v425);
																										if v426 {
																											v428 = (((v168 as u64)) as *const i64).read_unaligned();
																											v429 = (v398 as i64);
																											id23f80971ff01892(cx, fp.wrapping_add(5120), v425, a1, 2u32, splat64(v428 as u64), splat64(v170 as u64), v389, v390, splat64(v429 as u64), cat_w(v412, R([vdupq_n_u32(0); 2])));
																											v432 = i5b70e0da026da189(cx, fp.wrapping_add(5120), v425, a0, a1, v412, a3);
																											v434 = cne_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v425, v434);
																											v436 = bsl_r(v435, v432, v424);
																											v437 = orr_r(v423, v435);
																											(v440, v441) = (v437, v436);
																											break 'b97;
																										} else {
																											(v440, v441) = (v423, v424);
																											break 'b97;
																										}
																									}
																									v442 = bic_r(v397, v440);
																									v443 = any(&v442);
																									if v443 {
																										v445 = v398.wrapping_add(1u32);
																										if v443 {
																											if ((v445 < 2u32)) {
																												(v397, v398, v399, v400, v401) = (v442, v445, v410, v441, v440);
																												continue 'l88;
																											} else {
																												(v372, v373, v374) = (v441, v440, v410);
																												break 'b77;
																											}
																										} else {
																											(v372, v373, v374) = (v441, v440, v410);
																											break 'b77;
																										}
																									} else {
																										(v372, v373, v374) = (v441, v440, v410);
																										break 'b77;
																									}
																								}
																							} else {
																								(v372, v373, v374) = (v383, v382, v233);
																								break 'b77;
																							}
																						} else {
																							(v372, v373, v374) = (v383, v382, v233);
																							break 'b77;
																						}
																					} else {
																						(v372, v373, v374) = (v312, v313, v233);
																						break 'b77;
																					}
																				}
																				v375 = any(&v361);
																				if v375 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v361)] as u32));
																					v454 = bsl_r(v361, splat(13u32 as u32), v372);
																					v455 = orr_r(v373, v361);
																					(v296, v297, v298, v299) = (v455, v454, v314, v374);
																					break 'b62;
																				} else {
																					(v296, v297, v298, v299) = (v373, v372, v314, v374);
																					break 'b62;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v313, v312, v314, v233);
																				break 'b62;
																			}
																		} else {
																			(v296, v297, v298, v299) = (v286, v285, v232, v233);
																			break 'b62;
																		}
																	}
																	v300 = bic_r(v252, v250);
																	v301 = bic_r(v300, v296);
																	v303 = bsl_r(v301, add_r(v230, splat((1i64 as i32) as u32)), v230);
																	(v266, v267, v268, v269, v270, v271) = (v296, v258, v303, v297, v298, v299);
																	break 'b54;
																} else {
																	(v266, v267, v268, v269, v270, v271) = (v228, v229, v230, v231, v232, v233);
																	break 'b54;
																}
															}
															v272 = bic_r(v243, v266);
															v273 = any(&v272);
															if v273 {
																v458 = if29d047ac9428dff(cx, fp.wrapping_add(5120), v272, a0, v193, v227);
																(v226, v227, v228, v229, v230, v231, v232, v233) = (v272, v458, v266, v267, v268, v269, v270, v271);
																continue 'l44;
															} else {
																(v236, v237) = (v266, v269);
																break 'b49;
															}
														} else {
															(v236, v237) = (v228, v231);
															break 'b49;
														}
													} else {
														(v236, v237) = (v228, v231);
														break 'b49;
													}
												}
												v238 = bic_r(v218, v236);
												v239 = bsl_r(v238, splat(4294967295u32 as u32), v237);
												v65 = v239;
												break 'b7;
											}
										} else {
											v65 = v217;
											break 'b7;
										}
									} else {
										v65 = v197;
										break 'b7;
									}
								} else {
									v65 = v189;
									break 'b7;
								}
							} else {
								v65 = v162;
								break 'b7;
							}
						} else {
							v65 = v153;
							break 'b7;
						}
					} else {
						v65 = v136;
						break 'b7;
					}
				} else {
					v65 = v119;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `k0_pass_count`'s chunk of every lane.
pub(super) unsafe fn i0df82edafdb7403d(cx: Cx) {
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
	id0b7bf4396d92df1(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count_inner`, called.
pub(super) unsafe fn i0e0e66d81a3d099a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v162: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(24576), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i8cf16ad617cd3884(cx, fp.wrapping_add(24576), v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i17089158143bacd6(cx, fp.wrapping_add(24576), v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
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
			v95 = (fp as u64).wrapping_add(19712);
			v96 = v71.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v10, v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v10, v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (fp as u64).wrapping_add(21248);
			i2f68cede23da0c0f(cx, fp.wrapping_add(24576), v10, v71, v98, v101, 8u32, v103, v105);
			v108 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 48);
			core::ptr::copy((v106 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v122, v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v122, v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v122, v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = id33531ac4315f56c(cx, fp.wrapping_add(24576), v122, v127, v133, v130, v113, v134, 1u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v140, v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v140, v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v140, v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = ifa2d98e645295ed8(cx, fp.wrapping_add(24576), v140, v57, v152);
					v154 = i1735fbe518f01fa6(cx, fp.wrapping_add(24576), v140, v57, v127, v146, v149, v151, v153, v95, v130, v113, v135, 1u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(268435456u32 as u32), v154));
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

/// `own_get`, called.
pub(super) unsafe fn i0e1a8ff85e1b9349(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = i55d5428a55960a36(cx, fp.wrapping_add(8704), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i42a1def909ae5df6(cx, fp.wrapping_add(10240), v16, v35, add_r(v37, splat(40u32 as u32)), a1, splat(a2 as u32));
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn i0e6c7253f0c7ab70(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i33e4a850a0824f60(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i39f653bc63e2bc7f(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = ib7ac08eed12edcab(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i6026a7805b6d0084(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i6f7dc8465d3da132(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i0f40b72a33b5c00b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<4>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<2, 4>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<2, 4>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i6a07c5c687370269(cx, fp.wrapping_add(8704), v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i9b1e900d9e9b522c(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `consolidate_ranks_items_n`, called.
pub(super) unsafe fn i0feef240981a6ba3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14080);
		i4eeece30cb59cf33(cx, fp.wrapping_add(39424), v2, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v18 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(20736);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ifa2d98e645295ed8(cx, fp.wrapping_add(39424), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(22784);
		i38ca121796d51ba9(cx, fp.wrapping_add(39424), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(42496);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = ifa2d98e645295ed8(cx, fp.wrapping_add(39424), v2, a0, v30);
		v32 = (fp as u64).wrapping_add(39424);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (fp as u64).wrapping_add(25088);
			i6c0b6f07020ae547(cx, fp.wrapping_add(39424), v2, v11);
			v55 = (fp as u64).wrapping_add(54784);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (fp as u64).wrapping_add(32000);
			i6c0b6f07020ae547(cx, fp.wrapping_add(39424), v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i0ff548f41ffe5331(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(38400), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i8cf16ad617cd3884(cx, fp.wrapping_add(38400), v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i17089158143bacd6(cx, fp.wrapping_add(38400), v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = (fp as u64).wrapping_add(19968);
				v101 = (fp as u64).wrapping_add(26624);
				i4eeece30cb59cf33(cx, fp.wrapping_add(38400), v97, v48, v62, v65, true);
				v103 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v101 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifa2d98e645295ed8(cx, fp.wrapping_add(38400), v97, v48, v110);
				v112 = (fp as u64).wrapping_add(35328);
				i38ca121796d51ba9(cx, fp.wrapping_add(38400), v97, v111, v107);
				v114 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 64);
				core::ptr::copy((v112 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ifa2d98e645295ed8(cx, fp.wrapping_add(38400), v97, v48, v117);
				i6dbc473cb775bd66(cx, fp.wrapping_add(38400), v97, v100, v108, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn i101538a12b7fb1b0(cx: Cx) {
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
	i0e0e66d81a3d099a(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


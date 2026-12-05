//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57caa57c11580bd9(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i0130cf6b9bd99b69(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i5f2a2c461f4c00d0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57e1c510f24dc55c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v19: i64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: i64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v174: bool;
	let mut v167: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v176: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v201: bool;
	let mut v315: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v404: R<1>;
	v6 = k;
	v19 = 0i64;
	v31 = add64(a0, splat64(336u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = add64(a0, splat64(248u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = i96e1b06a3c5a3db2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v48 = lda_u32(add64(a0, splat64(320u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v56 = (l64(v36)[first(&v43) & 15] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				i9acc581e0e096568(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			} else {
				i58868a6664eb1dfb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v56, v33, 0u32, v54);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12560), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12564), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = i3a2997579b71d529(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = idc4ac395934e7802(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32), v82);
			v85 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v87 = i3a2997579b71d529(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v85, splat(1u32 as u32)));
			v88 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v90 = idc4ac395934e7802(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v88, splat(1u32 as u32)), v82);
			v91 = cgt_r(v74, splat(0u32 as u32));
			v92 = v91;
			v93 = and_r(v43, v92);
			v94 = bic_r(v43, v92);
			v95 = any(&v93);
			if v95 {
				v98 = i3a2997579b71d529(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v101 = v98;
				break 'b8;
			} else {
				v101 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v102 = bsl_w(v94, splat64((0i64 as i64) as u64), v101);
			if v95 {
				v105 = idc4ac395934e7802(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)), v82);
				v108 = v105;
				break 'b11;
			} else {
				v108 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v109 = bsl_w(v94, splat64((0i64 as i64) as u64), v108);
		(v111, v112) = (v43, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v113 = any(&v111);
				if v113 {
					v116 = clt_r(v112, v39);
					v117 = and_r(v111, v116);
					v118 = any(&v117);
					if v118 {
						v121 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v122 = cat_w(v112, R([vdupq_n_u32(0); 1]));
						v123 = mul64(v122, splat64(8u64 as u64));
						v124 = add64(v121, v123);
						v125 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v83, v84);
						sta_u64(v124, v117, v125);
						v127 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v128 = add64(v127, v123);
						v129 = lda_u64(v124, v117);
						v130 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v87, v90);
						v131 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
						v132 = iba2cacf2db2db59c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v129, v130, v131);
						sta_u64(v128, v117, v132);
						v134 = fla((cx.fp as u64).wrapping_add(18432), 48);
						sta_u64(add64(v134, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v137 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v138 = add64(v137, v123);
						v139 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v138, v117, splat64(v139 as u64));
						v141 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v142 = add64(v141, v123);
						v143 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v102, v109);
						sta_u64(v142, v117, v143);
						v145 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v146 = add64(v145, v123);
						sta_u64(v146, v117, splat64(((!0u64)) as u64));
						v149 = fla((cx.fp as u64).wrapping_add(26112), 48);
						sta_u64(add64(v149, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v152 = fla((cx.fp as u64).wrapping_add(24576), 48);
						sta_u64(add64(v152, v123), v117, splat64(0u64 as u64));
						v155 = fla((cx.fp as u64).wrapping_add(27648), 48);
						sta_u64(add64(v155, v123), v117, splat64(v139 as u64));
						v158 = fla((cx.fp as u64).wrapping_add(29184), 24);
						sta_u32(add64(v158, mul64(v122, splat64(4u64 as u64))), v117, splat(0u32 as u32));
						v162 = bic_r(v117, v42);
						v163 = any(&v162);
						if v163 {
							v167 = bsl_r(v162, add_r(v112, splat(1u32 as u32)), v112);
							(v111, v112) = (v162, v167);
							continue 'l12;
						} else {
							(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
							break 'b17;
						}
					} else {
						(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
						break 'b17;
					}
				} else {
					(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v174 = any(&v170);
					if v174 {
						v179 = clt_r(v171, v81);
						v180 = and_r(v170, v179);
						v181 = any(&v180);
						if v181 {
							v184 = i3a2997579b71d529(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171);
							v185 = idc4ac395934e7802(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171, v82);
							v186 = v184;
							v189 = sub64(v186, v185);
							v190 = eor_r(v184, v185);
							v196 = bsl_r(v180, orr_r(v172, and_r(v82, lt64s(and_r(v190, eor_r(v184, v189)), splat64((0i64 as i64) as u64)))), v172);
							(v199, v200) = (v180, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v201 = any(&v199);
									if v201 {
										v208 = clt_r(v200, v39);
										v209 = and_r(v199, v208);
										v210 = any(&v209);
										if v210 {
											v213 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v200, v184, v185);
											v214 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v215 = cat_w(v200, R([vdupq_n_u32(0); 1]));
											v216 = mul64(v215, splat64(8u64 as u64));
											v217 = add64(v214, v216);
											v218 = lda_u64(v217, v209);
											v220 = lt64s(v213, v218);
											v221 = bic_r(v209, v220);
											v222 = lda_u64(v217, v221);
											sta_u64(v217, v209, bsl_w(v221, v222, v213));
											v225 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v226 = add64(v225, v216);
											v227 = lda_u64(v226, v209);
											v229 = lt64s(v227, v213);
											v230 = bic_r(v209, v229);
											v231 = lda_u64(v226, v230);
											sta_u64(v226, v209, bsl_w(v230, v231, v213));
											v234 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v236 = add64(v234, mul64(v215, splat64(4u64 as u64)));
											v237 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
											v238 = v237;
											v239 = bic_r(v209, v238);
											v240 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v241 = add64(v240, v216);
											v242 = lda_u64(v241, v239);
											v245 = orr_r(v237, ne64(v213, v242));
											v246 = bic_r(v209, v245);
											v247 = bsl_r(v246, splat(0u32 as u32), splat(1u32 as u32));
											v248 = lda_u32(v236, v209);
											sta_u32(v236, v209, add_r(v248, v247));
											sta_u64(v241, v209, v213);
											v252 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v253 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v255 = lda_u64(add64(v253, v216), v209);
											v256 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v258 = lda_u64(add64(v256, v216), v209);
											v259 = fla((cx.fp as u64).wrapping_add(34048), 16);
											i49ccfd954a235c8d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v213, v255, v171, v258);
											v261 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v209, 16);
											v264 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v265 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v266 = add64(v265, v216);
											v267 = lda_u64(v266, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v267, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v269 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v270 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v271 = add64(v270, v216);
											v272 = lda_u64(v271, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v272, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v274 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v275 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v276 = add64(v275, v216);
											v277 = lda_u64(v276, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v277, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v279 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v280 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v281 = add64(v280, v216);
											v282 = lda_u64(v281, v209);
											{ let i = words1(iota(0)); stj_u64(v209, v282, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v284 = fla((cx.fp as u64).wrapping_add(35584), 16);
											if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v264, v252);
											v286 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v209, 16);
											v289 = fla((cx.fp as u64).wrapping_add(36096), 16);
											i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v274, v252);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v209, 16);
											v293 = ld_u64(((cx.fp as u64).wrapping_add(34560)) as *const u8, iota(0), 16);
											sta_u64(v266, v209, v293);
											v295 = ld_u64(((cx.fp as u64).wrapping_add(34568)) as *const u8, iota(0), 16);
											sta_u64(v271, v209, v295);
											v297 = ld_u64(((cx.fp as u64).wrapping_add(35072)) as *const u8, iota(0), 16);
											sta_u64(v276, v209, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(35080)) as *const u8, iota(0), 16);
											sta_u64(v281, v209, v299);
											v301 = bic_r(v209, v42);
											v302 = any(&v301);
											if v302 {
												v306 = bsl_r(v301, add_r(v200, splat(1u32 as u32)), v200);
												(v199, v200) = (v301, v306);
												continue 'l25;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
								v203 = bic_r(v180, v42);
								v204 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v173);
								v205 = any(&v203);
								if v205 {
									v310 = bsl_r(v203, add_r(v171, splat(1u32 as u32)), v171);
									(v170, v171, v172, v173) = (v203, v310, v196, v204);
									continue 'l17;
								} else {
									v176 = v196;
									break 'b24;
								}
							}
						} else {
							v176 = v172;
							break 'b24;
						}
					} else {
						v176 = v172;
						break 'b24;
					}
				}
				(v313, v314) = (v43, splat(0u32 as u32));
				'l26: loop {
					v315 = any(&v313);
					if v315 {
						v318 = clt_r(v314, v39);
						v319 = and_r(v313, v318);
						v320 = any(&v319);
						if v320 {
							v323 = fla((cx.fp as u64).wrapping_add(37376), 104);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v36), &v319, 104);
							v325 = fla((cx.fp as u64).wrapping_add(37412), 104);
							v326 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
							v327 = fla((cx.fp as u64).wrapping_add(37464), 104);
							v328 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
							v334 = add_r(v326, mul_r(add_r(mul_r(add_r(mul_r(v33, v328), v35), splat(6u32 as u32)), v314), splat(64u32 as u32)));
							v335 = lda_u64(v36, v319);
							v337 = add64(v335, cat_w(v334, R([vdupq_n_u32(0); 1])));
							v338 = fla((cx.fp as u64).wrapping_add(18432), 48);
							v339 = cat_w(v314, R([vdupq_n_u32(0); 1]));
							v340 = mul64(v339, splat64(8u64 as u64));
							v342 = lda_u64(add64(v338, v340), v319);
							sta_u64(v337, v319, v342);
							v344 = lda_u64(v36, v319);
							v347 = add64(v344, cat_w(add_r(v334, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v348 = fla((cx.fp as u64).wrapping_add(19968), 48);
							v350 = lda_u64(add64(v348, v340), v319);
							sta_u64(v347, v319, v350);
							v352 = lda_u64(v36, v319);
							v355 = add64(v352, cat_w(add_r(v334, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v356 = fla((cx.fp as u64).wrapping_add(23040), 48);
							v358 = lda_u64(add64(v356, v340), v319);
							sta_u64(v355, v319, v358);
							v360 = lda_u64(v36, v319);
							v363 = add64(v360, cat_w(add_r(v334, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v364 = fla((cx.fp as u64).wrapping_add(26112), 48);
							v366 = lda_u64(add64(v364, v340), v319);
							sta_u64(v363, v319, v366);
							v368 = lda_u64(v36, v319);
							v371 = add64(v368, cat_w(add_r(v334, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v372 = fla((cx.fp as u64).wrapping_add(24576), 48);
							v374 = lda_u64(add64(v372, v340), v319);
							sta_u64(v371, v319, v374);
							v376 = lda_u64(v36, v319);
							v379 = add64(v376, cat_w(add_r(v334, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v380 = fla((cx.fp as u64).wrapping_add(27648), 48);
							v382 = lda_u64(add64(v380, v340), v319);
							sta_u64(v379, v319, v382);
							v384 = lda_u64(v36, v319);
							v387 = add64(v384, cat_w(add_r(v334, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v388 = fla((cx.fp as u64).wrapping_add(29184), 24);
							v391 = lda_u32(add64(v388, mul64(v339, splat64(4u64 as u64))), v319);
							v394 = and_r(ceq_r(v314, splat(0u32 as u32)), v176);
							v395 = bic_r(v319, v394);
							sta_u32(v387, v319, orr_r(v391, bsl_r(v395, splat(0u32 as u32), splat(65536u32 as u32))));
							v399 = bic_r(v319, v42);
							v400 = any(&v399);
							if v400 {
								v404 = bsl_r(v399, add_r(v314, splat(1u32 as u32)), v314);
								(v313, v314) = (v399, v404);
								continue 'l26;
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
	} else {
		return ;
	}
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i581a66a502f2753c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: i64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v23: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v84: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i64;
	(v15, v16, v17, v18) = (v2, splat(0u32 as u32), v7, splat64(v12 as u64));
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = cat_w(v16, R([vdupq_n_u32(0); 1]));
				v29 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v31 = lt64(v27, splat64(v29 as u64));
				v32 = and_r(v15, v31);
				v33 = any(&v32);
				if v33 {
					'b11: {
						v36 = a0.wrapping_add(1360u64);
						v39 = add64(splat64(v36 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v41 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v32, v16), 16);
						v43 = ne64(v41, a1);
						v44 = and_r(v32, v43);
						v45 = bic_r(v32, v44);
						v46 = bic_r(v45, v17);
						v47 = any(&v46);
						if v47 {
							v50 = add64(v39, splat64(8u64 as u64));
							v51 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v16), 16);
							v53 = ge64s(splat64((0i64 as i64) as u64), v51);
							v54 = and_r(v46, v53);
							v56 = bsl_w(v54, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v57 = orr_r(v17, v54);
							v58 = bic_r(v46, v44);
							v59 = bic_r(v58, v57);
							v60 = any(&v59);
							if v60 {
								v68 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v71 = lt64s(splat64((0i64 as i64) as u64), sub64(v68, splat64(a2 as u64)));
								v72 = and_r(v59, v71);
								v73 = bic_r(v59, v71);
								v74 = ld_u64(base_on(&v72, 0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)), ix_on(v72, v16), 16);
								{ let i = words1(v16); stj_u64(v59, bsl_w(v73, splat64((0i64 as i64) as u64), sub64(v74, splat64(a2 as u64))), |j| ((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v78 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v79 = bsl_w(v59, v78, v56);
								v80 = orr_r(v57, v59);
								(v63, v64) = (v80, v79);
								break 'b11;
							} else {
								(v63, v64) = (v57, v56);
								break 'b11;
							}
						} else {
							(v63, v64) = (v17, v18);
							break 'b11;
						}
					}
					v65 = bic_r(v32, v63);
					v66 = any(&v65);
					if v66 {
						v84 = bsl_r(v65, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v65, v84, v63, v64);
						continue 'l1;
					} else {
						(v21, v22) = (v63, v64);
						break 'b6;
					}
				} else {
					(v21, v22) = (v17, v18);
					break 'b6;
				}
			} else {
				(v21, v22) = (v17, v18);
				break 'b6;
			}
		}
		v23 = bic_r(v2, v21);
		return bsl_w(v23, splat64((((-1i64 as i32) as i64)) as u64), v22);
	}
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i584051c64dc6a1c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i89298b486663546e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587d812feee64ea5(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58868a6664eb1dfb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58a952aed60b4b66(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v41: u32;
	let mut v48: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v65: u32;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v182: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v166: R<1>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v207: R<1>;
	v8 = k;
	v31 = (l64(a1)[first(&v8) & 15] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v8, v33);
	v35 = any(&v34);
	if v35 {
		v37 = a4.wrapping_add(40u32);
		v41 = (((a3.wrapping_add(((v37.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v41 == 0u32)) {
			return ;
		} else {
			v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v48 != 3u64)) {
				'b11: {
					v52 = ceq_r(a6, splat(0u32 as u32));
					v53 = and_r(v8, v52);
					v54 = any(&v53);
					if v54 {
						i2b8eaa771e8827c3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a0, a1, a2, a3, a4, a5, 0u32, v41);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				return ;
			} else {
				'b12: {
					v56 = (((a0 as u64)) as *const u64).read_unaligned();
					if ((v56 < ((v41 as u64)))) {
						v65 = (v56 as u32);
						v68 = v65;
						break 'b12;
					} else {
						v68 = v41;
						break 'b12;
					}
				}
				(v70, v71) = (v8, a6);
				'l13: loop {
					'b18: {
						v72 = any(&v70);
						if v72 {
							v81 = clt_r(v71, splat(v68 as u32));
							v82 = and_r(v70, v81);
							v83 = any(&v82);
							if v83 {
								'b23: {
									v86 = i7222eb0c88f4e0a3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v82, a3, v37, v71, 1u32);
									v88 = lo::<1, 2>(v86);
									v89 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, splat(a2 as u32), v88);
									v90 = fla((cx.fp as u64).wrapping_add(16128), 80);
									v91 = (l64(a1)[first(&v82) & 15] as u64);
									v93 = eq64(a1, splat64(v91 as u64));
									v94 = bic_r(v82, v93);
									v95 = any(&v94);
									if v95 {
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, v89);
										v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									} else {
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v91, v89);
										v103 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									}
								}
								v106 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v90, v88, splat(a5 as u32));
								v110 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v82, 0u64, 0u32, v106);
								v111 = a0.wrapping_add(336u64);
								v113 = v110;
								v116 = lo::<1, 2>(and_r(shr64(v113, (8u64 as u32) % 64), splat64(255u64 as u64)));
								v119 = add64(splat64(v111 as u64), mul64(cat_w(v116, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v122 = eq64(and_r(v113, splat64(1u64 as u64)), splat64(0u64 as u64));
								v123 = bic_r(v82, v122);
								{ let a = at(0u64.wrapping_add((v111 as u64)), v116, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v123, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v128 = a0.wrapping_add(51536u64);
								v130 = lo::<1, 2>(shr64(v113, (56u64 as u32) % 64));
								v132 = orr_r(shl64(v113, (8u64 as u32) % 64), splat64(128u64 as u64));
								(v134, v135, v136) = (v82, v132, splat(0u32 as u32));
								'l25: loop {
									'b34: {
										v137 = any(&v134);
										if v137 {
											v154 = eq64(and_r(v135, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
											v155 = and_r(v134, v154);
											v156 = any(&v155);
											if v156 {
												v160 = bsl_w(v155, shl64(v135, (1u64 as u32) % 64), v135);
												v162 = bsl_r(v155, add_r(v136, splat(1u32 as u32)), v136);
												(v134, v135, v136) = (v155, v160, v162);
												continue 'l25;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									}
									v139 = add_r(v136, splat(1u32 as u32));
									v140 = mul_r(v130, splat(32u32 as u32));
									v142 = clt_r(v139, splat(32u32 as u32));
									v143 = bic_r(v82, v142);
									i78468471d05215af(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v82, add64(splat64(v128 as u64), mul64(cat_w(sub_r(add_r(v140, bsl_r(v143, splat(32u32 as u32), v139)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
									if v83 {
										v166 = bsl_r(v82, add_r(v71, splat(a7 as u32)), v71);
										(v70, v71) = (v82, v166);
										continue 'l13;
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					'b24: {
						v76 = ceq_r(a6, splat(0u32 as u32));
						v77 = and_r(v8, v76);
						v78 = any(&v77);
						if v78 {
							(((a0 as u64)) as *mut u64).write_unaligned(v56.wrapping_sub(((v68 as u64))));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					'b31: {
						if ((v68 != 0u32)) {
							(v180, v181) = (v8, a6);
							'l30: loop {
								v182 = any(&v180);
								if v182 {
									v185 = clt_r(v181, splat(256u32 as u32));
									v186 = and_r(v180, v185);
									v187 = any(&v186);
									if v187 {
										'b43: {
											v190 = a0.wrapping_add(80u64);
											v192 = add64(splat64(v190 as u64), cat_w(v181, R([vdupq_n_u32(0); 1])));
											v193 = ld_u8((0u64.wrapping_add((v190 as u64))) as *const u8, ix_on(v186, v181), 1);
											v196 = cle_r(v193, splat(32u32 as u32));
											v197 = and_r(v186, v196);
											v198 = any(&v197);
											if v198 {
												v201 = icef323da7af5f139(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v197, a0, v181);
												{ let i = words1(v181); stj_u8(v197, v201, |j| ((0u64.wrapping_add((v190 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b43;
											} else {
												break 'b43;
											}
										}
										if v187 {
											v207 = bsl_r(v186, add_r(v181, splat(a7 as u32)), v181);
											(v180, v181) = (v186, v207);
											continue 'l30;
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
					}
					return ;
				}
			}
		}
	} else {
		i2310fc786d16f155(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, v31, a2, a3, a4, a5, a6, a7, a8);
		return ;
	}
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5919c260bc70b9f1(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `k0_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5925f3d69e210771(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i596d05c6f503d8cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59759e1d3f41e9a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	'b4: {
		v3 = k;
		v11 = (l64(a0)[first(&v3) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i216c819439033b32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v23, v24, v25) = (v3, splat(0u32 as u32), v17);
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v28 = clt_r(v24, a3);
					v31 = and_r(v28, cne_r(v25, splat(4294967295u32 as u32)));
					v32 = and_r(v23, v31);
					v33 = any(&v32);
					if v33 {
						v36 = i6fa49bf6378345d6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, v25);
						v37 = ib7bb0e65db1c5a84(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, v25);
						v38 = i216c819439033b32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v36, v37);
						v39 = bsl_r(v32, v38, v25);
						if v33 {
							v43 = bsl_r(v32, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25) = (v32, v43, v39);
							continue 'l3;
						} else {
							v21 = v39;
							break 'b4;
						}
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = i7f896a0cfb6869af(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c2d3e37f0336b7(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ic1d3466b64617e14(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c575e1fcb7d864(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v16: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v44: R<1>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(v12, a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v40 = bsl_w(v31, orr_r(v13, shlv64(v35, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v32 {
						v44 = bsl_r(v31, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v31, v44, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 368);
			v18 = (l64(a0)[first(&v1) & 15] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 15] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i18c5eedfe20b6a0f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v48 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			} else {
				id70074d8fdb499d2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v52 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			}
		}
		v55 = fla((cx.fp as u64).wrapping_add(18944), 368);
		cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
		return ;
	}
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59d2354594787dd1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `scan_marked`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59d6015a75006bd9(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59f5dec699cbfd9e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i65b6da3150c8ad18(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a040fc981a5d854(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	v9 = lo::<1, 2>(a2);
	v11 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v28);
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a04f653d5dd4023(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i02caab6e16ac5d50(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a61793aba75a38f(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i245b76ced144b002(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5abd9490dc951ef7(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v12: R<1>;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v86: u64;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: bool;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: i64;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v139: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v141: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v142: R<1>;
	let mut v218: u32;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v223: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v175: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v230: bool;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: u64;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v274: R<1>;
	let mut v289: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v291: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v354: bool;
	let mut v314: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v356: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v366: u32;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v383: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v385: R<1>;
	let mut v457: R<2>;
	let mut v459: u64;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v400: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: u64;
	let mut v414: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v482: R<2>;
	let mut v483: i64;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v418: R<1>;
	let mut v422: u32;
	let mut v423: u32;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v510: bool;
	let mut v501: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v512: R<1>;
	let mut v431: R<1>;
	let mut v528: u32;
	let mut v529: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: u32;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v545: bool;
	let mut v554: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v547: R<1>;
	let mut v562: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v569: u64;
	let mut v576: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v580: R<1>;
	let mut v585: R<1>;
	let mut v601: u32;
	let mut v594: R<2>;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v595: R<2>;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v617: R<1>;
	let mut v589: R<2>;
	let mut v590: i64;
	let mut v592: R<2>;
	let mut v607: u32;
	let mut v610: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				v44 = fla((cx.fp as u64).wrapping_add(768), 80);
				v45 = fla((cx.fp as u64).wrapping_add(3328), 80);
				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
				v47 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v40, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v40, 80);
				v50 = fla((cx.fp as u64).wrapping_add(816), 80);
				v51 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
				v52 = fla((cx.fp as u64).wrapping_add(812), 80);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
				v54 = sub_r(v51, v53);
				v55 = fla((cx.fp as u64).wrapping_add(820), 80);
				v56 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
				v57 = bsl_r(v40, v56, v34);
				v58 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v40) & 15] as *const u8, (v58 as u64) as *mut u8, 80); }
				v61 = ceq_r(v54, splat(0u32 as u32));
				v62 = and_r(v40, v61);
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v67 = fla((cx.fp as u64).wrapping_add(832), 80);
						v68 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v69 = v68;
						v70 = and_r(v63, v69);
						v71 = any(&v70);
						if v71 {
							'b13: {
								v74 = a0.wrapping_add(304u64);
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((v75 != 0u32)) {
									v84 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
									v86 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v94 = lda_u64(add64(v84, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v86.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v70);
									v97 = v94;
									break 'b13;
								} else {
									v97 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v99 = eq64(v97, splat64(0u64 as u64));
							v100 = and_r(v70, v99);
							v102 = bsl_r(v100, add_r(v35, v54), v35);
							v103 = orr_r(v62, v100);
							v104 = bic_r(v70, v103);
							v105 = any(&v104);
							if v105 {
								v107 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v109 = lda_u32(add64(v107, splat64(632u64 as u64)), v104);
								v111 = v97;
								v118 = mul64(shr64(add64(add64(v111, mul64(splat64(4u64 as u64), add64(cat_w(v109, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v119 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v120 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v104, a0, 0u32);
								v133 = lda_u32(add64(v119, add64(v97, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v120 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v109)), R([vdupq_n_u32(0); 1])))), v104);
								(v136, v137, v138) = (v104, v133, v102);
								'l20: loop {
									'b28: {
										v139 = any(&v136);
										if v139 {
											v145 = cne_r(v137, splat(0u32 as u32));
											v146 = and_r(v136, v145);
											v147 = any(&v146);
											if v147 {
												'b35: {
													v150 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v152 = sub_r(add_r(v150, v137), splat(1u32 as u32));
													v153 = (((v74 as u64)) as *const u32).read_unaligned();
													v154 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v146, splat64(a0 as u64), v44, v152, splat(v153 as u32));
													v155 = ceq_r(v154, splat((0i64 as i32) as u32));
													v156 = v155;
													v157 = and_r(v146, v156);
													v158 = any(&v157);
													if v158 {
														v161 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v164 = i7f554f2625b61238(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v157, splat64(a0 as u64), v44, sub_r(add_r(v161, v137), splat(1u32 as u32)));
														v166 = bsl_r(v157, ceq_r(v164, R([vdupq_n_u32(0); 1])), v155);
														v169 = v166;
														break 'b35;
													} else {
														v169 = v155;
														break 'b35;
													}
												}
												v170 = v169;
												v171 = and_r(v146, v170);
												v173 = bsl_r(v171, add_r(v138, splat(1u32 as u32)), v138);
												if v147 {
													v175 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
													v182 = lda_u32(add64(v175, add64(v118, cat_w(mul_r(splat(4u32 as u32), sub_r(v137, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v146);
													v183 = bsl_r(v146, v182, v137);
													(v136, v137, v138) = (v146, v183, v173);
													continue 'l20;
												} else {
													v141 = v173;
													break 'b28;
												}
											} else {
												v141 = v138;
												break 'b28;
											}
										} else {
											v141 = v138;
											break 'b28;
										}
									}
									v142 = orr_r(v103, v104);
									(v79, v80) = (v142, v141);
									break 'b12;
								}
							} else {
								(v79, v80) = (v103, v102);
								break 'b12;
							}
						} else {
							(v79, v80) = (v62, v35);
							break 'b12;
						}
					}
					v81 = bic_r(v63, v79);
					v82 = any(&v81);
					if v82 {
						'b21: {
							v186 = a0.wrapping_add(304u64);
							v187 = (((v186 as u64)) as *const u32).read_unaligned();
							v188 = (v187 != 0u32);
							if v188 {
								v191 = i3d14c0cf016c3409(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v81, a0, v34);
								v193 = bsl_r(v81, ceq_r(v191, R([vdupq_n_u32(0); 1])), splat(if v188 { u32::MAX } else { 0 }));
								v196 = v193;
								break 'b21;
							} else {
								v196 = splat(if v188 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v197 = v196;
						v198 = and_r(v81, v197);
						v199 = orr_r(v79, v198);
						v200 = bic_r(v81, v199);
						v201 = any(&v200);
						if v201 {
							v203 = i636b15ed0b3b9863(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v200, splat64(a0 as u64), v44);
							v204 = v203;
							v205 = and_r(v200, v204);
							v206 = a0.wrapping_add(332u64);
							v207 = (((base_on(&v205, (v206 as u64)) as u64)) as *const u32).read_unaligned();
							v208 = a0.wrapping_add(328u64);
							v209 = (((base_on(&v205, (v208 as u64)) as u64)) as *const u32).read_unaligned();
							v212 = bsl_r(v205, add_r(v80, splat(v207.wrapping_sub(v209) as u32)), v80);
							v213 = orr_r(v199, v205);
							v214 = bic_r(v200, v213);
							v215 = any(&v214);
							if v215 {
								v218 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v218 == 0u32)) {
									v223 = bsl_r(v214, add_r(v212, v54), v212);
									(v33, v34, v35) = (v40, v57, v223);
									continue 'l1;
								} else {
									if v215 {
										(v228, v229) = (v214, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v230 = any(&v228);
												if v230 {
													'b46: {
														v238 = (((v186 as u64)) as *const u32).read_unaligned();
														v239 = clt_r(v229, splat(v238 as u32));
														v240 = v239;
														v241 = and_r(v228, v240);
														v242 = fla((cx.fp as u64).wrapping_add(824), 80);
														v243 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
														v245 = and_r(v239, clt_r(v229, v243));
														v246 = v245;
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															v251 = fla((cx.fp as u64).wrapping_add(792), 80);
															v252 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
															v255 = lda_u8(add64(v252, cat_w(v229, R([vdupq_n_u32(0); 1]))), v247);
															v256 = v255;
															v258 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v265 = bsl_r(v247, ceq_r(v256, and_r((lo::<1, 2>(shrv64(splat64(v258 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v229), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v245);
															v268 = v265;
															break 'b46;
														} else {
															v268 = v245;
															break 'b46;
														}
													}
													v269 = v268;
													v270 = and_r(v228, v269);
													v271 = any(&v270);
													if v271 {
														v274 = bsl_r(v270, add_r(v229, splat(1u32 as u32)), v229);
														(v228, v229) = (v270, v274);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v232 = (((v186 as u64)) as *const u32).read_unaligned();
												v234 = ceq_r(v229, splat(v232 as u32));
												v235 = and_r(v214, v234);
												v236 = any(&v235);
												if v236 {
													v277 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
													(v286, v287, v288) = (v235, v277, v278);
													'l51: loop {
														'b59: {
															v289 = any(&v286);
															if v289 {
																v294 = clt_r(v287, v288);
																v295 = and_r(v286, v294);
																v296 = any(&v295);
																if v296 {
																	v300 = R(core::array::from_fn(|r| vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1))));
																	v301 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v295, splat64(a0 as u64), v44, v300, v229);
																	v303 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v304 = and_r(v295, v303);
																	v305 = bic_r(v295, v303);
																	v307 = bsl_r(v304, add_r(v300, splat(1u32 as u32)), v287);
																	v308 = bsl_r(v305, v300, v288);
																	(v286, v287, v288) = (v295, v307, v308);
																	continue 'l51;
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v291 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v311, v312, v313) = (v235, v287, v291);
														'l61: loop {
															'b71: {
																v314 = any(&v311);
																if v314 {
																	v322 = clt_r(v312, v313);
																	v323 = and_r(v311, v322);
																	v324 = any(&v323);
																	if v324 {
																		v328 = R(core::array::from_fn(|r| vshlq_u32(add_r(v312, v313).0[r], vdupq_n_s32(-1))));
																		v329 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v323, splat64(a0 as u64), v44, v328, v229);
																		v331 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v332 = and_r(v323, v331);
																		v333 = bic_r(v323, v331);
																		v335 = bsl_r(v332, add_r(v328, splat(1u32 as u32)), v312);
																		v336 = bsl_r(v333, v328, v313);
																		(v311, v312, v313) = (v323, v335, v336);
																		continue 'l61;
																	} else {
																		break 'b71;
																	}
																} else {
																	break 'b71;
																}
															}
															v318 = bsl_r(v235, add_r(v212, sub_r(v312, v287)), v212);
															v319 = orr_r(v213, v235);
															(v281, v282) = (v319, v318);
															break 'b52;
														}
													}
												} else {
													(v281, v282) = (v213, v212);
													break 'b52;
												}
											}
											v283 = bic_r(v214, v281);
											v284 = any(&v283);
											if v284 {
												v339 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
												v341 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v342 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v343 = v342;
												v344 = bic_r(v283, v343);
												v345 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v347 = lda_u32(add64(v345, splat64(36u64 as u64)), v344);
												v348 = bsl_r(v344, v347, splat(0u32 as u32));
												(v351, v352, v353) = (v283, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l60: loop {
													'b68: {
														v354 = any(&v351);
														if v354 {
															v358 = clt_r(v352, v348);
															v361 = and_r(v358, ceq_r(v353, splat(4294967295u32 as u32)));
															v362 = and_r(v351, v361);
															v363 = any(&v362);
															if v363 {
																v366 = (words1(v352)[first(&v362) & 15] as u32);
																v367 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v362, v44, v366);
																v369 = lda_u32(add64(v367, splat64(4u64 as u64)), v362);
																v370 = ceq_r(v369, splat(2u32 as u32));
																v371 = v370;
																v372 = and_r(v362, v371);
																v374 = lda_u32(add64(v367, splat64(0u64 as u64)), v372);
																v375 = (((base_on(&v372, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																v377 = and_r(v370, cge_r(v374, splat(v375 as u32)));
																(v380, v381, v382) = (v362, splat(0u32 as u32), v377);
																'l72: loop {
																	'b81: {
																		v383 = any(&v380);
																		if v383 {
																			v392 = (((v186 as u64)) as *const u32).read_unaligned();
																			v395 = and_r(clt_r(v381, splat(v392 as u32)), v382);
																			v396 = and_r(v380, v395);
																			v397 = any(&v396);
																			if v397 {
																				v400 = add64(v367, splat64(8u64 as u64));
																				v404 = lda_u16(add64(v400, cat_w(mul_r(splat(2u32 as u32), v381), R([vdupq_n_u32(0); 1]))), v396);
																				v405 = v404;
																				v407 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v414 = bsl_r(v396, ceq_r(v405, and_r((lo::<1, 2>(shrv64(splat64(v407 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v381), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v382);
																				if v397 {
																					v418 = bsl_r(v396, add_r(v381, splat(1u32 as u32)), v381);
																					(v380, v381, v382) = (v396, v418, v414);
																					continue 'l72;
																				} else {
																					v385 = v414;
																					break 'b81;
																				}
																			} else {
																				v385 = v382;
																				break 'b81;
																			}
																		} else {
																			v385 = v382;
																			break 'b81;
																		}
																	}
																	'b92: {
																		v387 = ceq_r(v385, R([vdupq_n_u32(0); 1]));
																		v388 = and_r(v362, v387);
																		v389 = bic_r(v362, v388);
																		v390 = any(&v389);
																		if v390 {
																			i523fbc6dd85233b7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v389, splat64(a0 as u64), v367);
																			v422 = (((v206 as u64)) as *const u32).read_unaligned();
																			v423 = (((v208 as u64)) as *const u32).read_unaligned();
																			v425 = bsl_r(v389, splat(v422.wrapping_sub(v423) as u32), v353);
																			v428 = v425;
																			break 'b92;
																		} else {
																			v428 = v353;
																			break 'b92;
																		}
																	}
																	if v363 {
																		v431 = bsl_r(v362, add_r(v352, splat(1u32 as u32)), v352);
																		(v351, v352, v353) = (v362, v431, v428);
																		continue 'l60;
																	} else {
																		v356 = v428;
																		break 'b68;
																	}
																}
															} else {
																v356 = v353;
																break 'b68;
															}
														} else {
															v356 = v353;
															break 'b68;
														}
													}
													if v284 {
														'b84: {
															v434 = ceq_r(v356, splat(4294967295u32 as u32));
															v435 = v434;
															v436 = and_r(v283, v435);
															v437 = (((base_on(&v436, (v186 as u64)) as u64)) as *const u32).read_unaligned();
															v439 = and_r(v434, splat(if ((v437 == 1u32)) { u32::MAX } else { 0 }));
															v440 = v439;
															v441 = and_r(v283, v440);
															v442 = fla((cx.fp as u64).wrapping_add(800), 80);
															v443 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
															v445 = and_r(v439, ne64(v443, splat64(0u64 as u64)));
															v446 = v445;
															v447 = and_r(v283, v446);
															v448 = fla((cx.fp as u64).wrapping_add(808), 80);
															v449 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
															v452 = and_r(v445, cne_r(v449, splat(2u32 as u32)));
															v453 = and_r(v283, v452);
															v454 = any(&v453);
															if v454 {
																v457 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v459 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v463 = ie0d73d43b57738e4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v453, v457, splat(((((v459.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v465 = v463;
																v467 = ne64(v465, splat64(0u64 as u64));
																v468 = and_r(v453, v467);
																v469 = any(&v468);
																if v469 {
																	'b93: {
																		v482 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v483 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, a0, 0u32);
																		v484 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v485 = (l64(v465)[first(&v468) & 15] as u64);
																		v487 = eq64(v465, splat64(v485 as u64));
																		v488 = bic_r(v468, v487);
																		v489 = any(&v488);
																		if v489 {
																			ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v465, splat64(v483 as u64));
																			v493 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		} else {
																			i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v485, splat64(v483 as u64));
																			v497 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v468, 8);
																	v501 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v502 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v503 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v505 = bsl_r(v468, sub_r(v502, v503), v356);
																	v472 = v505;
																	break 'b84;
																} else {
																	v472 = v356;
																	break 'b84;
																}
															} else {
																v472 = v356;
																break 'b84;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
														v474 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v475 = v474;
														v476 = bic_r(v283, v475);
														v477 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v479 = lda_u32(add64(v477, splat64(36u64 as u64)), v476);
														v480 = bsl_r(v476, v479, splat(0u32 as u32));
														(v507, v508, v509) = (v283, splat(0u32 as u32), v472);
														'l91: loop {
															'b100: {
																v510 = any(&v507);
																if v510 {
																	v520 = clt_r(v508, v480);
																	v523 = and_r(v520, ceq_r(v509, splat(4294967295u32 as u32)));
																	v524 = and_r(v507, v523);
																	v525 = any(&v524);
																	if v525 {
																		v528 = (words1(v508)[first(&v524) & 15] as u32);
																		v529 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v524, v44, v528);
																		v531 = lda_u32(add64(v529, splat64(4u64 as u64)), v524);
																		v532 = ceq_r(v531, splat(0u32 as u32));
																		v533 = v532;
																		v534 = and_r(v524, v533);
																		v536 = lda_u32(add64(v529, splat64(0u64 as u64)), v534);
																		v537 = (((base_on(&v534, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																		v539 = and_r(v532, ceq_r(v536, splat(v537 as u32)));
																		(v542, v543, v544) = (v524, splat(0u32 as u32), v539);
																		'l101: loop {
																			'b106: {
																				v545 = any(&v542);
																				if v545 {
																					v554 = (((v186 as u64)) as *const u32).read_unaligned();
																					v557 = and_r(clt_r(v543, splat(v554 as u32)), v544);
																					v558 = and_r(v542, v557);
																					v559 = any(&v558);
																					if v559 {
																						v562 = add64(v529, splat64(8u64 as u64));
																						v566 = lda_u16(add64(v562, cat_w(mul_r(splat(2u32 as u32), v543), R([vdupq_n_u32(0); 1]))), v558);
																						v567 = v566;
																						v569 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v576 = bsl_r(v558, ceq_r(v567, and_r((lo::<1, 2>(shrv64(splat64(v569 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v543), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v544);
																						if v559 {
																							v580 = bsl_r(v558, add_r(v543, splat(1u32 as u32)), v543);
																							(v542, v543, v544) = (v558, v580, v576);
																							continue 'l101;
																						} else {
																							v547 = v576;
																							break 'b106;
																						}
																					} else {
																						v547 = v544;
																						break 'b106;
																					}
																				} else {
																					v547 = v544;
																					break 'b106;
																				}
																			}
																			'b113: {
																				v549 = ceq_r(v547, R([vdupq_n_u32(0); 1]));
																				v550 = and_r(v524, v549);
																				v551 = bic_r(v524, v550);
																				v552 = any(&v551);
																				if v552 {
																					'b116: {
																						if v552 {
																							v601 = (((v186 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v601)) {
																								(v587, v588) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l119: loop {
																									v589 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																									v590 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, a0, v588);
																									v592 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v589, 0u32, v587, splat64(((v590 as u64)) as u64));
																									if v552 {
																										v607 = v588.wrapping_add(1u32);
																										if v552 {
																											v610 = (((v186 as u64)) as *const u32).read_unaligned();
																											if ((v607 < v610)) {
																												(v587, v588) = (v592, v607);
																												continue 'l119;
																											} else {
																												v594 = v592;
																												break 'b116;
																											}
																										} else {
																											v594 = v592;
																											break 'b116;
																										}
																									} else {
																										v594 = v592;
																										break 'b116;
																									}
																								}
																							} else {
																								v594 = splat64(2611923443488327891u64 as u64);
																								break 'b116;
																							}
																						} else {
																							v594 = splat64(2611923443488327891u64 as u64);
																							break 'b116;
																						}
																					}
																					v595 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																					v596 = (words1(v508)[first(&v551) & 15] as u32);
																					v597 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v595, 0u32, v596, v594);
																					v599 = bsl_r(v551, (lo::<1, 2>(v597)), v509);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v509;
																					break 'b113;
																				}
																			}
																			if v525 {
																				v617 = bsl_r(v524, add_r(v508, splat(1u32 as u32)), v508);
																				(v507, v508, v509) = (v524, v617, v585);
																				continue 'l91;
																			} else {
																				v512 = v585;
																				break 'b100;
																			}
																		}
																	} else {
																		v512 = v509;
																		break 'b100;
																	}
																} else {
																	v512 = v509;
																	break 'b100;
																}
															}
															v514 = ceq_r(v512, splat(4294967295u32 as u32));
															v515 = bic_r(v283, v514);
															v518 = bsl_r(v283, add_r(v282, bsl_r(v515, v512, v54)), v282);
															(v33, v34, v35) = (v40, v57, v518);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v57, v282);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v57, v282);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v57, v212);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v57, v212);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v57, v80);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v57, v80);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v57, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac50681fb3f0d2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xv`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7258c63d72100cb1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v17 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
		v19 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
		v22 = lda_u32_o(add64(v19, cat_w(v17, R([vdupq_n_u32(0); 1]))), v0);
		v24 = ceq_r(v22, splat(1u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v25);
			v31 = lda_u32(add64(a0, splat64(272u64 as u64)), v25);
			v33 = lda_u32(add64(a0, splat64(276u64 as u64)), v25);
			v35 = lda_u32(add64(a0, splat64(280u64 as u64)), v25);
			v36 = i1b4139bb4bf0425a(cx, fp.wrapping_add(10752), v25, a0, a2);
			v37 = i74f78bd38fddab03(cx, fp.wrapping_add(10752), v25, a0, v29, v31, v33, v35, v36);
			(v40, v41) = (v25, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = ieaddcdcf601f794e(cx, fp.wrapping_add(10752), v42, a0, v17);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i727335eb0e6d55f9(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: u32;
	let mut v156: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: bool;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v173: u32;
	let mut v169: u32;
	let mut v175: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v47 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v49)) {
					(v84, v85, v86) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v53) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(32512);
								i3856689e87f7b28e(cx, fp.wrapping_add(37888), v116, v147, v143, v146);
								v151 = (fp as u64).wrapping_add(52224);
								core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 144);
								v154 = (((v149.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
								v156 = ((((v149.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v157 = bsl_r(v116, splat(v154 as u32), v85);
								v158 = bsl_r(v116, splat(if v156 { u32::MAX } else { 0 }), v86);
								v160 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v161 = i3da52405010071fc(cx, fp.wrapping_add(37888), v116, v147, v160);
								v162 = v156;
								if v162 {
									(v165, v166, v167) = (0u32, v157, v158);
									break 'b27;
								} else {
									v173 = v154;
									(v165, v166, v167) = (v173, v157, v158);
									break 'b27;
								}
							} else {
								(v165, v166, v167) = (v46, v85, v86);
								break 'b27;
							}
						}
						v169 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v165 as u32)))[first(&v63) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v63, v93, v169);
						if v64 {
							v175 = v84.wrapping_add(1u32);
							if v64 {
								if ((v175 < v49)) {
									(v84, v85, v86) = (v175, v166, v167);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i727f6a65a36771cf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v242: R<1>;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u64;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v287: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: u32;
	let mut v303: u64;
	let mut v304: u64;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(27136), v14);
	v69 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v14, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				v119 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v120 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v119);
				v122 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v122);
				v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v106), splat(3u32 as u32))));
				v132 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v115, v129), 1);
				v133 = (((v83 as u64)) as *const u32).read_unaligned();
				v136 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
				v137 = and_r(v115, v136);
				v138 = orr_r(v114, v137);
				v139 = bic_r(v115, v138);
				v140 = any(&v139);
				if v140 {
					v143 = v80.wrapping_add(20u64);
					v144 = (((v143 as u64)) as *const u32).read_unaligned();
					v145 = i3da52405010071fc(cx, fp.wrapping_add(27136), v139, v66, v144);
					v146 = ifef9e95d9982f75f(cx, fp.wrapping_add(27136), v139, v120, v145, v123, v106, v133, 2u32);
					v148 = ceq_r(v146, splat(4294967295u32 as u32));
					v149 = and_r(v139, v148);
					v150 = orr_r(v138, v149);
					v151 = bic_r(v139, v150);
					v152 = any(&v151);
					if v152 {
						'b16: {
							v155 = (fp as u64).wrapping_add(21248);
							v156 = v80.wrapping_add(24u64);
							v157 = (((v156 as u64)) as *const u32).read_unaligned();
							v158 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v157);
							v160 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v161 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v160);
							v163 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v165 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v167 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v168 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v167);
							v169 = (fp as u64).wrapping_add(23040);
							i6ae44a80434143d0(cx, fp.wrapping_add(27136), v151, v80, v158, v161, 8u32, v163, v165, v168);
							v171 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v171 as u64) as *const u8, (v169 as u64) as *mut u8, 56);
							core::ptr::copy((v169 as u64) as *const u8, (v155 as u64) as *mut u8, 56);
							v174 = i10af047959be7e1d(cx, fp.wrapping_add(27136), v151, splat64(v120 as u64), v123, v106, v133);
							v175 = v174;
							v176 = and_r(v151, v175);
							v177 = bic_r(v151, v175);
							v178 = any(&v176);
							if v178 {
								v182 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v66, v182);
								v186 = v183;
								break 'b16;
							} else {
								v186 = v59;
								break 'b16;
							}
						}
						'b19: {
							v187 = any(&v177);
							if v187 {
								v190 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v191 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v66, v190);
								v192 = bsl_w(v177, splat64(v191 as u64), splat64(v186 as u64));
								v195 = v192;
								break 'b19;
							} else {
								v195 = splat64(v186 as u64);
								break 'b19;
							}
						}
						v196 = and_r(v132, splat(268435455u32 as u32));
						v197 = v80.wrapping_add(8u64);
						v198 = (((v197 as u64)) as *const u32).read_unaligned();
						v199 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v198);
						v200 = v80.wrapping_add(12u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v201);
						v203 = (((v143 as u64)) as *const u32).read_unaligned();
						v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v203);
						v205 = (((v156 as u64)) as *const u32).read_unaligned();
						v206 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v205);
						v207 = if7ae651d3a3b4872(cx, fp.wrapping_add(27136), v151, v66, v120, v199, v202, v204, v206, v155, v123, v106, v146, 2u32);
						v208 = (((v197 as u64)) as *const u32).read_unaligned();
						v209 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v208);
						v210 = (((v200 as u64)) as *const u32).read_unaligned();
						v211 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v210);
						v212 = (((v143 as u64)) as *const u32).read_unaligned();
						v213 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v212);
						v214 = (((v156 as u64)) as *const u32).read_unaligned();
						v215 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v214);
						v216 = i4a4e69178cff0cc5(cx, fp.wrapping_add(27136), v151, splat64(v66 as u64), splat64(v120 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v155 as u64), splat64(v123 as u64), v106, v146, 2u32, v195, v196);
						v217 = add_r(v196, v216);
						(v219, v220) = (v151, v217);
						'l20: loop {
							'b25: {
								v221 = any(&v219);
								if v221 {
									v232 = clt_r(v220, add_r(v196, v207));
									v233 = and_r(v219, v232);
									v234 = any(&v233);
									if v234 {
										i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v233, v195, v220);
										v238 = bic_r(v233, v150);
										v239 = any(&v238);
										if v239 {
											v242 = add_r(v220, splat(1u32 as u32));
											(v219, v220) = (v238, v242);
											continue 'l20;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							'b32: {
								v223 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v225 = and_r(v223, cne_r(v216, splat(0u32 as u32)));
								v226 = v225;
								v227 = and_r(v151, v226);
								v228 = any(&v227);
								if v228 {
									v245 = (((v156 as u64)) as *const u32).read_unaligned();
									v246 = i3da52405010071fc(cx, fp.wrapping_add(27136), v227, v66, v245);
									v247 = v246.wrapping_add(328u64);
									v248 = { let a = [(v247 as u64); 8]; let xs = words1(v216); let ys = [0; 8]; let b = bits(&v227); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v251 = clt_r(add_r(v248, v216), v248);
									v252 = and_r(v227, v251);
									v253 = any(&v252);
									if v253 {
										{ let b = bits(&v252); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										break 'b32;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							'b35: {
								if v228 {
									v261 = i6c311607dd8fb755(cx, fp.wrapping_add(27136), v227, v120, v146);
									v262 = bsl_r(v227, v261, v225);
									v265 = v262;
									break 'b35;
								} else {
									v265 = v225;
									break 'b35;
								}
							}
							'b40: {
								v266 = v265;
								v267 = and_r(v151, v266);
								v268 = any(&v267);
								if v268 {
									v270 = (((v156 as u64)) as *const u32).read_unaligned();
									v271 = i3da52405010071fc(cx, fp.wrapping_add(27136), v267, v66, v270);
									v272 = v271.wrapping_add(376u64);
									v273 = { let a = [(v272 as u64); 8]; let xs = words1(v216); let ys = [0; 8]; let b = bits(&v267); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v276 = clt_r(add_r(v273, v216), v273);
									v277 = and_r(v267, v276);
									v278 = any(&v277);
									if v278 {
										{ let b = bits(&v277); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v272.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										break 'b40;
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
							'b43: {
								v281 = v223;
								v282 = and_r(v151, v281);
								v283 = bic_r(v151, v281);
								v284 = any(&v282);
								if v284 {
									v290 = (((v143 as u64)) as *const u32).read_unaligned();
									v291 = i3da52405010071fc(cx, fp.wrapping_add(27136), v282, v66, v290);
									v292 = i63bbcabd01d54037(cx, fp.wrapping_add(27136), v282, v66, v120, v291, v155, v123, v106, v146);
									v295 = v292;
									break 'b43;
								} else {
									v295 = splat(v56 as u32);
									break 'b43;
								}
							}
							v296 = bsl_r(v283, splat(0u32 as u32), v295);
							v298 = cne_r(v296, splat(0u32 as u32));
							v299 = and_r(v151, v298);
							v300 = any(&v299);
							if v300 {
								v302 = (((v156 as u64)) as *const u32).read_unaligned();
								v303 = i3da52405010071fc(cx, fp.wrapping_add(27136), v299, v66, v302);
								v304 = v303.wrapping_add(336u64);
								v305 = { let a = [(v304 as u64); 8]; let xs = words1(v296); let ys = [0; 8]; let b = bits(&v299); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v308 = clt_r(add_r(v305, v296), v305);
								v309 = and_r(v299, v308);
								v310 = any(&v309);
								if v310 {
									{ let b = bits(&v309); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v304.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72d9f732de0b51c4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i45a6b89224e96933(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72fd0847422bef38(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i734da80121c0f068(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `enc_stats`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i738380096a4887aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v0: R<1>;
	let mut v28: i64;
	let mut v32: i64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v44: u64;
	let mut v48: i64;
	let mut v52: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: i64;
	let mut v68: i64;
	let mut v72: i64;
	let mut v73: u64;
	v0 = k;
	v28 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v32 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v36 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v40 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v44 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v52 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v60 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v64 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v68 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v72 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (fp as u64).wrapping_add(3584);
	(((v73.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v28);
	(((v73.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v32);
	(((v73.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v64);
	(((v73.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v68);
	(((v73.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v72);
	(((v73.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v36);
	(((v73.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v40);
	(((v73.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v44);
	(((v73.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v48);
	(((v73.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v52);
	(((v73.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v73.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	return ;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73a49023c42279a5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73a84396b6b664c8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v29: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v126: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v172: u32;
	let mut v196: R<1>;
	let mut v217: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v193: bool;
	let mut v199: u64;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v205: bool;
	let mut v206: R<1>;
	let mut v209: u32;
	let mut v236: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v262: u32;
	let mut v249: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v254: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v349: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v351: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v291: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v371: u32;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v399: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v381: u32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v439: bool;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v308: u32;
	let mut v309: bool;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v441: bool;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v314: u32;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v553: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v601: u32;
	let mut v975: u64;
	let mut v976: R<1>;
	let mut v1003: u64;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v655: bool;
	let mut v324: bool;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v458: u32;
	let mut v459: u32;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v657: bool;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v967: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v481: bool;
	let mut v660: R<1>;
	let mut v661: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v341: u32;
	let mut v545: u32;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v500: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v708: bool;
	let mut v524: u32;
	let mut v528: u32;
	let mut v529: bool;
	let mut v532: R<1>;
	let mut v505: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v712: u64;
	let mut v713: u32;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v542: R<1>;
	let mut v539: bool;
	let mut v540: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v510: R<1>;
	let mut v959: u32;
	let mut v719: bool;
	let mut v543: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v747: bool;
	let mut v721: R<1>;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v722: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: u32;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v745: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v808: bool;
	let mut v767: u32;
	let mut v774: R<1>;
	let mut v893: R<1>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v815: bool;
	let mut v818: R<1>;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v881: R<1>;
	let mut v882: u32;
	let mut v894: bool;
	let mut v828: R<1>;
	let mut v825: bool;
	let mut v826: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v778: u32;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v891: R<1>;
	let mut v909: R<1>;
	let mut v912: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v840: R<1>;
	let mut v901: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v841: bool;
	let mut v917: bool;
	let mut v920: R<1>;
	let mut v925: u32;
	let mut v929: u32;
	let mut v931: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v939: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v946: R<1>;
	let mut v944: R<1>;
	let mut v940: R<1>;
	let mut v951: R<1>;
	let mut v953: R<2>;
	let mut v954: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v949: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	v29 = k;
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(46080), v29);
	v94 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i1589d6829c219f01(cx, fp.wrapping_add(46080), v29, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v101 = i31c96e1c255d59d3(cx, fp.wrapping_add(46080), v29, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v117 = v116.wrapping_add(360u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = (v118 != 0u32);
			if v119 {
				v126 = v119;
				break 'b5;
			} else {
				v123 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v124 = (v123 != 0u32);
				v126 = v124;
				break 'b5;
			}
		}
		if v126 {
			return ;
		} else {
			v131 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v136 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v138 = cge_r(v131, splat(v136 as u32));
			v139 = and_r(v29, v138);
			v140 = bic_r(v29, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v143 = (fp as u64).wrapping_add(26880);
					i144cdde0eb2c3645(cx, fp.wrapping_add(46080), v140, v91, v108);
					v145 = (fp as u64).wrapping_add(60928);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 216);
					v148 = (((v143.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v151 = i3da52405010071fc(cx, fp.wrapping_add(46080), v140, v91, v150);
					v152 = if02c3fdb2beef035(cx, fp.wrapping_add(46080), v140, v91, v108);
					v154 = (((v151.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v155 = v151.wrapping_add(536u64);
					v156 = (((v155 as u64)) as *const u32).read_unaligned();
					if v141 {
						if ((0u32 < v152)) {
							v159 = 0u32;
							'l15: loop {
								'b25: {
									v161 = 2560u32.wrapping_add(24u32.wrapping_mul(v159));
									v164 = (((v151.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
									v168 = (((v151.wrapping_add(((v161.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = (((v151.wrapping_add(((v161.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										if ((v168 > 0u32)) {
											v188 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v164)) as u64))) as u64)) as *const u32).read_unaligned();
											v192 = (((v151.wrapping_add(((v188.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v193 = (v192 != 0u32);
											if v193 {
												v205 = i3ce3ad7665636a95(cx, fp.wrapping_add(46080), v140, v151, v188);
												v206 = bsl_r(v140, splat(if v205 { u32::MAX } else { 0 }), splat(if v193 { u32::MAX } else { 0 }));
												v196 = v206;
												break 'b25;
											} else {
												v196 = splat(if v193 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v196 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v196 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v199 = v151.wrapping_add(((v161.wrapping_add(8u32) as u64)));
								v200 = v196;
								v201 = bic_r(v140, v200);
								(((v199 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32)))[last(&v140)] as u32));
								if v141 {
									v209 = v159.wrapping_add(1u32);
									if v141 {
										if ((v209 < v152)) {
											v159 = v209;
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
					if v141 {
						if ((0u32 < v152)) {
							v217 = 0u32;
							'l26: loop {
								'b42: {
									v219 = 2560u32.wrapping_add(24u32.wrapping_mul(v217));
									v222 = v151.wrapping_add(((v219.wrapping_add(8u32) as u64)));
									v223 = (((v222 as u64)) as *const u32).read_unaligned();
									if ((((v223 & 1u32)) != 0u32)) {
										v236 = (((v151.wrapping_add(((v219 as u64))) as u64)) as *const u32).read_unaligned();
										v241 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
										v245 = (((v151.wrapping_add(((v241.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v246 = i2a6668ae7889e0cd(cx, fp.wrapping_add(48128), v140, v151, v152, v154, v245, v245);
										if v246 {
											v249 = (((v222 as u64)) as *const u32).read_unaligned();
											(((v222 as u64)) as *mut u32).write_unaligned(((v249 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v141 {
									v254 = v217.wrapping_add(1u32);
									if v141 {
										if ((v254 < v152)) {
											v217 = v254;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v141 {
						if ((0u32 < v152)) {
							v262 = 0u32;
							'l43: loop {
								'b57: {
									v264 = 2560u32.wrapping_add(24u32.wrapping_mul(v262));
									v267 = v151.wrapping_add(((v264.wrapping_add(12u32) as u64)));
									v268 = (((v267 as u64)) as *const u32).read_unaligned();
									v269 = (v268 == 0u32);
									if v269 {
										v281 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v283 = bsl_r(v140, splat(if ((v281 > 0u32)) { u32::MAX } else { 0 }), splat(if v269 { u32::MAX } else { 0 }));
										v286 = v283;
										break 'b57;
									} else {
										v286 = splat(if v269 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v287 = v286;
									v288 = and_r(v140, v287);
									v289 = any(&v288);
									if v289 {
										v291 = i07335a210b696de7(cx, fp.wrapping_add(46080), v288, v151, v152, v154, v262);
										v292 = bsl_r(v288, splat(if v291 { u32::MAX } else { 0 }), v286);
										v295 = v292;
										break 'b70;
									} else {
										v295 = v286;
										break 'b70;
									}
								}
								'b85: {
									v296 = v295;
									v297 = and_r(v140, v296);
									v298 = any(&v297);
									if v298 {
										v302 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v303 = (((v302 as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(((v303 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v308 = (((v267 as u64)) as *const u32).read_unaligned();
									v309 = (v308 == 0u32);
									if v309 {
										v314 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v316 = bsl_r(v140, splat(if ((v314 > 0u32)) { u32::MAX } else { 0 }), splat(if v309 { u32::MAX } else { 0 }));
										v319 = v316;
										break 'b105;
									} else {
										v319 = splat(if v309 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v320 = v319;
									v321 = and_r(v140, v320);
									v322 = any(&v321);
									if v322 {
										v324 = i0c7ac8de8d5647be(cx, fp.wrapping_add(46080), v321, v151, v152, v154, v262);
										v325 = bsl_r(v321, splat(if v324 { u32::MAX } else { 0 }), v319);
										v328 = v325;
										break 'b123;
									} else {
										v328 = v319;
										break 'b123;
									}
								}
								'b141: {
									v329 = v328;
									v330 = and_r(v140, v329);
									v331 = any(&v330);
									if v331 {
										v335 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v336 = (((v335 as u64)) as *const u32).read_unaligned();
										(((v335 as u64)) as *mut u32).write_unaligned(((v336 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v141 {
									v341 = v262.wrapping_add(1u32);
									if v141 {
										if ((v341 < v152)) {
											v262 = v341;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v141 {
						if ((0u32 < v152)) {
							v349 = 0u32;
							'l58: loop {
								'b71: {
									v351 = 2560u32.wrapping_add(24u32.wrapping_mul(v349));
									v354 = v151.wrapping_add(((v351.wrapping_add(8u32) as u64)));
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									if ((((v355 & 8u32)) != 0u32)) {
										(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v371 = (((v354 as u64)) as *const u32).read_unaligned();
										if ((((v371 & 16u32)) != 0u32)) {
											(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(13u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v141 {
									v381 = v349.wrapping_add(1u32);
									if v141 {
										if ((v381 < v152)) {
											v349 = v381;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v141 {
						if ((0u32 < v152)) {
							(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v140, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v399 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v402 = (((base_on(&v389, (v151.wrapping_add(((v399 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v406 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v410 != 0u32)) {
										(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
										break 'b88;
									} else {
										v439 = any(&v389);
										if v439 {
											v441 = i64635515be6744f9(cx, fp.wrapping_add(46080), v389, v151, v152, v154, v390);
											if v439 {
												if ((0u32 < v406)) {
													(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v389, 0u32, v391, v392, v393, v394, v395, v396, v397);
													'l118: loop {
														'b142: {
															'b136: {
																v458 = (((base_on(&v444, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v402.wrapping_add(v445))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v459 = ida6c081407406cb5(cx, fp.wrapping_add(46080), v444, v151, v458);
																if v441 {
																	if ((v459 == 3u32)) {
																		(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v481 = any(&v444);
															if v481 {
																'b160: {
																	if ((v459 == 0u32)) {
																		v487 = bsl_r(v444, add_r(v446, splat(1u32 as u32)), v446);
																		(v491, v492, v493, v494, v495, v496) = (v487, v447, v448, v449, v450, v451);
																		break 'b160;
																	} else {
																		if ((v459 == 1u32)) {
																			v500 = bsl_r(v444, add_r(v447, splat(1u32 as u32)), v447);
																			(v491, v492, v493, v494, v495, v496) = (v446, v500, v448, v449, v450, v451);
																			break 'b160;
																		} else {
																			if ((v459 == 2u32)) {
																				v505 = bsl_r(v444, add_r(v448, splat(1u32 as u32)), v448);
																				(v491, v492, v493, v494, v495, v496) = (v446, v447, v505, v449, v450, v451);
																				break 'b160;
																			} else {
																				if ((v459 == 3u32)) {
																					v510 = bsl_r(v444, add_r(v449, splat(1u32 as u32)), v449);
																					(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v510, v450, v451);
																					break 'b160;
																				} else {
																					if ((v459 == 4u32)) {
																						v515 = bsl_r(v444, add_r(v450, splat(1u32 as u32)), v450);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v515, v451);
																						break 'b160;
																					} else {
																						v518 = bsl_r(v444, add_r(v451, splat(1u32 as u32)), v451);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v450, v518);
																						break 'b160;
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v497 = (v459 == 2u32);
																	if v497 {
																		'b185: {
																			v524 = (((v151.wrapping_add(((v458.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v528 = (((v151.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v529 = (v524 == v528);
																			if v529 {
																				v542 = splat(if v529 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v539 = i2a6668ae7889e0cd(cx, fp.wrapping_add(48128), v444, v151, v152, v154, v524, v528);
																				v540 = bsl_r(v444, splat(if v539 { u32::MAX } else { 0 }), splat(if v529 { u32::MAX } else { 0 }));
																				v542 = v540;
																				break 'b185;
																			}
																		}
																		v543 = bsl_r(v444, v542, splat(if v497 { u32::MAX } else { 0 }));
																		v532 = v543;
																		break 'b179;
																	} else {
																		v532 = splat(if v497 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v533 = v532;
																v534 = and_r(v444, v533);
																v536 = bsl_r(v534, add_r(v452, splat(1u32 as u32)), v452);
																(v466, v467, v468, v469, v470, v471, v472) = (v491, v492, v493, v494, v495, v496, v536);
																break 'b142;
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																break 'b142;
															}
														}
														v473 = bic_r(v444, v139);
														v474 = any(&v473);
														if v474 {
															v545 = v445.wrapping_add(1u32);
															if v474 {
																if ((v545 < v406)) {
																	(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v473, v545, v466, v467, v468, v469, v470, v471, v472);
																	continue 'l118;
																} else {
																	(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b88;
																}
															} else {
																(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b88;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
															break 'b88;
														}
													}
												} else {
													(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
													break 'b88;
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
												break 'b88;
											}
										} else {
											(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
											break 'b88;
										}
									}
								}
								v435 = bic_r(v389, v139);
								v436 = any(&v435);
								if v436 {
									v553 = v390.wrapping_add(1u32);
									if v436 {
										if ((v553 < v152)) {
											(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v435, v553, v428, v429, v430, v431, v432, v433, v434);
											continue 'l74;
										} else {
											(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
											break 'b69;
										}
									} else {
										(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
										break 'b69;
									}
								} else {
									(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
									break 'b69;
								}
							}
						} else {
							(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v420 = bic_r(v140, v139);
				v421 = any(&v420);
				if v421 {
					'b93: {
						v562 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v413));
						v564 = add_r(v562, mul_r(splat(4u32 as u32), v414));
						v566 = add_r(v564, mul_r(splat(4u32 as u32), v415));
						v568 = add_r(v566, mul_r(splat(4u32 as u32), v416));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v417));
						if v421 {
							if ((0u32 < v152)) {
								(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v420, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v418, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v590 = 2560u32.wrapping_add(24u32.wrapping_mul(v574));
										v593 = (((base_on(&v573, (v151.wrapping_add(((v590 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v597 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v601 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v601 != 0u32)) {
											v637 = bsl_r(v573, add_r(v575, splat(1u32 as u32)), v575);
											v638 = i08f5074d942514be(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 0u32);
											v639 = lo::<1, 2>(v638);
											v640 = i08f5074d942514be(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 1u32);
											v641 = lo::<1, 2>(v640);
											v642 = ceq_r(v576, splat(0u32 as u32));
											v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(v577.0[r])))));
											v645 = ceq_r(v639, v577);
											v649 = orr_r(v644, and_r(v645, clt_r(v641, v578)));
											v650 = and_r(v573, v649);
											v651 = bsl_r(v650, v639, v577);
											v652 = bsl_r(v650, v641, v578);
											v653 = bsl_r(v650, splat(v601 as u32), v576);
											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v637, v653, v651, v652, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
											break 'b119;
										} else {
											v655 = any(&v573);
											if v655 {
												v657 = i64635515be6744f9(cx, fp.wrapping_add(46080), v573, v151, v152, v154, v574);
												if v655 {
													if ((0u32 < v597)) {
														(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v573, 0u32, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														'l147: loop {
															'b174: {
																'b165: {
																	v672 = v593.wrapping_add(v661);
																	v677 = (((base_on(&v660, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v672)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v681 = (((base_on(&v660, (v151.wrapping_add(((v677.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v682 = v677.wrapping_add(48u32);
																	v683 = ida6c081407406cb5(cx, fp.wrapping_add(46080), v660, v151, v677);
																	if v657 {
																		if ((v683 == 3u32)) {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v708 = any(&v660);
																if v708 {
																	v712 = v151.wrapping_add(((v677.wrapping_add(8u32) as u64)));
																	v713 = (((v712 as u64)) as *const u32).read_unaligned();
																	(v716, v717, v718) = (v660, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b196: {
																			v719 = any(&v716);
																			if v719 {
																				'b197: {
																					v747 = (v717 < 8u32);
																					if v747 {
																						v751 = bsl_r(v716, ceq_r(v718, splat(4294967295u32 as u32)), splat(if v747 { u32::MAX } else { 0 }));
																						v754 = v751;
																						break 'b197;
																					} else {
																						v754 = splat(if v747 { u32::MAX } else { 0 });
																						break 'b197;
																					}
																				}
																				v755 = v754;
																				v756 = and_r(v716, v755);
																				v757 = any(&v756);
																				if v757 {
																					'b213: {
																						if ((v713 != 0u32)) {
																							v767 = (((v151.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v717))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v767 == v713)) {
																								v771 = bsl_r(v756, splat(v717 as u32), v718);
																								v774 = v771;
																								break 'b213;
																							} else {
																								v774 = v718;
																								break 'b213;
																							}
																						} else {
																							v774 = v718;
																							break 'b213;
																						}
																					}
																					v775 = bic_r(v756, v139);
																					v776 = any(&v775);
																					if v776 {
																						v778 = v717.wrapping_add(1u32);
																						(v716, v717, v718) = (v775, v778, v774);
																						continue 'l184;
																					} else {
																						v721 = v774;
																						break 'b196;
																					}
																				} else {
																					v721 = v718;
																					break 'b196;
																				}
																			} else {
																				v721 = v718;
																				break 'b196;
																			}
																		}
																		'b202: {
																			v722 = bic_r(v660, v139);
																			if any(&v722) { (((v151.wrapping_add(((v677.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v721)[last(&v722)] as u32)); }
																			v727 = ceq_r(v721, splat(4294967295u32 as u32));
																			v728 = (v683 == 0u32);
																			v730 = and_r(v727, splat(if v728 { u32::MAX } else { 0 }));
																			v731 = and_r(v722, v730);
																			v733 = bsl_r(v731, add_r(v662, splat(1u32 as u32)), v662);
																			v736 = v151.wrapping_add(((v677.wrapping_add(28u32) as u64)));
																			v737 = (((base_on(&v722, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v739 = cgt_r(splat(v737 as u32), v663);
																			v740 = and_r(v722, v739);
																			v741 = (((base_on(&v740, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v742 = bsl_r(v740, splat(v741 as u32), v663);
																			v743 = ib66b28ff471ff25e(cx, fp.wrapping_add(46080), v722, v151, v677);
																			v745 = bsl_r(v722, add_r(v664, splat(v743 as u32)), v664);
																			if v728 {
																				v782 = bsl_r(v722, add_r(v665, splat(1u32 as u32)), v665);
																				v784 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v665));
																				{ let i = words1(v784); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v791, v792, v793, v794, v795, v796, v797) = (v782, v666, v667, v668, v669, v670, v671);
																				break 'b202;
																			} else {
																				if ((v683 == 1u32)) {
																					v801 = bsl_r(v722, add_r(v666, splat(1u32 as u32)), v666);
																					v803 = add_r(v562, mul_r(splat(4u32 as u32), v666));
																					{ let i = words1(v803); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v791, v792, v793, v794, v795, v796, v797) = (v665, v801, v667, v668, v669, v670, v671);
																					break 'b202;
																				} else {
																					'b219: {
																						v808 = (v683 == 2u32);
																						if v808 {
																							'b225: {
																								v813 = (((base_on(&v722, (v151.wrapping_add(((v682.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v814 = (((base_on(&v722, (v712 as u64)) as u64)) as *const u32).read_unaligned();
																								v815 = (v813 == v814);
																								if v815 {
																									v828 = splat(if v815 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v825 = i2a6668ae7889e0cd(cx, fp.wrapping_add(48128), v722, v151, v152, v154, v813, v814);
																									v826 = bsl_r(v722, splat(if v825 { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																									v828 = v826;
																									break 'b225;
																								}
																							}
																							v829 = bsl_r(v722, v828, splat(if v808 { u32::MAX } else { 0 }));
																							v818 = v829;
																							break 'b219;
																						} else {
																							v818 = splat(if v808 { u32::MAX } else { 0 });
																							break 'b219;
																						}
																					}
																					'b231: {
																						v819 = v818;
																						v820 = and_r(v722, v819);
																						v821 = bic_r(v722, v819);
																						v822 = any(&v820);
																						if v822 {
																							v832 = bsl_r(v820, add_r(v667, splat(1u32 as u32)), v667);
																							v834 = add_r(v564, mul_r(splat(4u32 as u32), v667));
																							{ let i = words1(v834); stj_u32(v820, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v840 = v832;
																							break 'b231;
																						} else {
																							v840 = v667;
																							break 'b231;
																						}
																					}
																					v841 = any(&v821);
																					if v841 {
																						if v808 {
																							v846 = bsl_r(v821, add_r(v668, splat(1u32 as u32)), v668);
																							v848 = add_r(v564, mul_r(splat(4u32 as u32), v668));
																							{ let i = words1(v848); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v846, v669, v670, v671);
																							break 'b202;
																						} else {
																							if ((v683 == 3u32)) {
																								v856 = bsl_r(v821, add_r(v669, splat(1u32 as u32)), v669);
																								v858 = add_r(v566, mul_r(splat(4u32 as u32), v669));
																								{ let i = words1(v858); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v856, v670, v671);
																								break 'b202;
																							} else {
																								if ((v683 == 4u32)) {
																									v866 = bsl_r(v821, add_r(v670, splat(1u32 as u32)), v670);
																									v868 = add_r(v568, mul_r(splat(4u32 as u32), v670));
																									{ let i = words1(v868); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v866, v671);
																									break 'b202;
																								} else {
																									v874 = bsl_r(v821, add_r(v671, splat(1u32 as u32)), v671);
																									v876 = add_r(v570, mul_r(splat(4u32 as u32), v671));
																									{ let i = words1(v876); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v874);
																									break 'b202;
																								}
																							}
																						}
																					} else {
																						(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v671);
																						break 'b202;
																					}
																				}
																			}
																		}
																		'b216: {
																			v798 = any(&v722);
																			if v798 {
																				if ((0u32 < v681)) {
																					(v881, v882) = (splat(v682 as u32), 0u32);
																					'l222: loop {
																						v883 = add_r(v881, splat(8u32 as u32));
																						v886 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v722, v883), 1);
																						v891 = bsl_r(v722, add_r(v881, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v881);
																						if v798 {
																							v901 = v882.wrapping_add(1u32);
																							if v798 {
																								if ((v901 < v681)) {
																									(v881, v882) = (v891, v901);
																									continue 'l222;
																								} else {
																									v893 = v891;
																									break 'b216;
																								}
																							} else {
																								v893 = v891;
																								break 'b216;
																							}
																						} else {
																							v893 = v891;
																							break 'b216;
																						}
																					}
																				} else {
																					v893 = splat(v682 as u32);
																					break 'b216;
																				}
																			} else {
																				v893 = splat(v682 as u32);
																				break 'b216;
																			}
																		}
																		'b230: {
																			v894 = (v683 < 4u32);
																			if v894 {
																				v909 = bsl_r(v722, splat(if v657 { u32::MAX } else { 0 }), splat(if v894 { u32::MAX } else { 0 }));
																				v912 = v909;
																				break 'b230;
																			} else {
																				v912 = splat(if v894 { u32::MAX } else { 0 });
																				break 'b230;
																			}
																		}
																		'b242: {
																			v913 = v912;
																			v914 = bic_r(v722, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b247: {
																					v917 = (v683 >= 4u32);
																					if v917 {
																						'b252: {
																							v925 = if1a3158b9d88b35e(cx, fp.wrapping_add(47616), v914, v151, v677);
																							v929 = (((v151.wrapping_add(((v925.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v931 = ((v929 & 234881024u32)).wrapping_shr(25u32 as u32);
																							v935 = (((v151.wrapping_add(((v677.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v936 = (v935 == 3u32);
																							if v936 {
																								v946 = splat(if v936 { u32::MAX } else { 0 });
																								break 'b252;
																							} else {
																								v944 = bsl_r(v914, splat(if ((v931 == 3u32)) { u32::MAX } else { 0 }), splat(if v936 { u32::MAX } else { 0 }));
																								v946 = v944;
																								break 'b252;
																							}
																						}
																						v949 = bsl_r(v914, orr_r(v946, splat(if ((v931 == 4u32)) { u32::MAX } else { 0 })), splat(if v917 { u32::MAX } else { 0 }));
																						v939 = v949;
																						break 'b247;
																					} else {
																						v939 = splat(if v917 { u32::MAX } else { 0 });
																						break 'b247;
																					}
																				}
																				v940 = bsl_r(v914, v939, v912);
																				v920 = v940;
																				break 'b242;
																			} else {
																				v920 = v912;
																				break 'b242;
																			}
																		}
																		v921 = v920;
																		v922 = and_r(v722, v921);
																		v923 = any(&v922);
																		if v923 {
																			v951 = add_r(v893, splat(12u32 as u32));
																			v953 = add64(splat64(v151 as u64), cat_w(v951, R([vdupq_n_u32(0); 1])));
																			v954 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v922, v951), 1);
																			{ let i = words1(v951); stj_u32(v922, orr_r(v954, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		} else {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		}
																	}
																} else {
																	(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																	break 'b174;
																}
															}
															v700 = bic_r(v660, v139);
															v701 = any(&v700);
															if v701 {
																v959 = v661.wrapping_add(1u32);
																if v701 {
																	if ((v959 < v597)) {
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v700, v959, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		continue 'l147;
																	} else {
																		(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		break 'b119;
																	}
																} else {
																	(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																	break 'b119;
																}
															} else {
																(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																break 'b119;
															}
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														break 'b119;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
													break 'b119;
												}
											} else {
												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
												break 'b119;
											}
										}
									}
									v633 = bic_r(v573, v139);
									v634 = any(&v633);
									if v634 {
										v967 = v574.wrapping_add(1u32);
										if v634 {
											if ((v967 < v152)) {
												(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v633, v967, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
												continue 'l102;
											} else {
												(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
												break 'b93;
											}
										} else {
											(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
											break 'b93;
										}
									} else {
										(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
										break 'b93;
									}
								}
							} else {
								(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v611 = bic_r(v420, v139);
					v612 = any(&v611);
					if v612 {
						'b122: {
							v975 = v151.wrapping_add(508u64);
							v976 = i40cfa871d5b2e13b(cx, fp.wrapping_add(46080), v611, v151, v152);
							(((v975 as u64)) as *mut u32).write_unaligned((words1(v976)[last(&v611)] as u32));
							(((v151.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v611)] as u32));
							(((v151.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v605)[last(&v611)] as u32));
							(((v151.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v611)] as u32));
							(((v155 as u64)) as *mut u32).write_unaligned(v156);
							(((v151.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v611)] as u32));
							(((v151.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v562)[last(&v611)] as u32));
							(((v151.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v611)] as u32));
							(((v151.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v564)[last(&v611)] as u32));
							(((v151.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v416)[last(&v611)] as u32));
							(((v151.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v566)[last(&v611)] as u32));
							(((v151.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v611)] as u32));
							(((v151.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v611)] as u32));
							(((v151.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v607)[last(&v611)] as u32));
							v1003 = v151.wrapping_add(576u64);
							(((v1003 as u64)) as *mut u32).write_unaligned((words1(add_r(v417, v419))[last(&v611)] as u32));
							(((v151.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v611)] as u32));
							v1009 = cne_r(v608, splat(0u32 as u32));
							v1010 = and_r(v611, v1009);
							v1011 = any(&v1010);
							if v1011 {
								(((v151.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v1010)] as u32));
								(((v151.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v609)[last(&v1010)] as i32));
								(((v151.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v1010)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1022 = v116.wrapping_add(412u64);
						v1024 = (((v151.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1022 as u64)) as *mut u32).write_unaligned(v1024.wrapping_sub(320u32));
						v1028 = cne_r(v604, splat(0u32 as u32));
						v1029 = and_r(v611, v1028);
						v1030 = any(&v1029);
						if v1030 {
							(((v117 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v608))[last(&v1029)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ca34d2db17a712(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i07d70297ea232136(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e4cf5adc7a590f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7401d9f7092c0361(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 376);
			v19 = (fp as u64).wrapping_add(41216);
			v20 = (fp as u64).wrapping_add(53248);
			i8c352619892a71d7(cx, fp.wrapping_add(77824), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(95744);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 376);
			v25 = (fp as u64).wrapping_add(41520);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(41496);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(41480);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(41488);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 376);
			v35 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 376), [(v35 as u64); 8], &v2, 376);
			v38 = iff322a4aee70ec69(cx, fp.wrapping_add(34304), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i71f9f898b0451e24(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = i71f9f898b0451e24(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 1])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = iff322a4aee70ec69(cx, fp.wrapping_add(34304), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74375bb5b31826c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v39: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v158: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v160: R<1>;
	let mut v176: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v193: u32;
	let mut v196: u32;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, 0u32, v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(splat(v35 as u32), a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, splat64(((v35 as u64)) as u64)), v50);
							v59 = v58;
							v61 = (4u32.wrapping_mul(v35) as u64);
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<1, 2>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v71 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v67, v71, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v74 = ceq_r(a2, splat(1u32 as u32));
						v75 = v74;
						v76 = and_r(v44, v75);
						v77 = add64(a0, splat64(32u64 as u64));
						v78 = lda_u64(v77, v76);
						v80 = and_r(v74, ne64(v78, splat64(0u64 as u64)));
						v81 = v80;
						v82 = and_r(v44, v81);
						v84 = lda_u32(add64(a0, splat64(40u64 as u64)), v82);
						v86 = and_r(v80, cne_r(v84, splat(2u32 as u32)));
						v87 = v86;
						v88 = and_r(v44, v87);
						v89 = any(&v88);
						if v89 {
							v92 = lda_u64(v77, v88);
							v95 = i5a70367540d01442(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
							v97 = bsl_r(v88, ne64(v95, splat64(0u64 as u64)), v86);
							v100 = v97;
							break 'b16;
						} else {
							v100 = v86;
							break 'b16;
						}
					}
					v101 = v100;
					v102 = and_r(v44, v101);
					v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v42);
					v104 = orr_r(v43, v102);
					v105 = bic_r(v44, v104);
					v106 = any(&v105);
					if v106 {
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 1]));
						v110 = v109;
						v111 = bic_r(v105, v110);
						v112 = lda_u64(a0, v111);
						v114 = lda_u32_o(add64(v112, splat64(36u64 as u64)), v111);
						v115 = bsl_r(v111, v114, splat(0u32 as u32));
						(v118, v119, v120, v121) = (v105, 0u32, v104, v103);
						'l19: loop {
							'b24: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v115);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										v135 = i649d2490b33c610e(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 1]));
										(v155, v156, v157) = (v131, 0u32, v152);
										'l25: loop {
											'b30: {
												v158 = any(&v155);
												if v158 {
													v171 = and_r(clt_r(splat(v156 as u32), a2), v157);
													v172 = and_r(v155, v171);
													v173 = any(&v172);
													if v173 {
														v176 = add64(v135, splat64(8u64 as u64));
														v180 = lda_u16(add64(v176, splat64(((2u32.wrapping_mul(v156) as u64)) as u64)), v172);
														v181 = v180;
														v183 = (4u32.wrapping_mul(v156) as u64);
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<1, 2>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
														v189 = bic_r(v172, v120);
														v190 = any(&v189);
														if v190 {
															v193 = v156.wrapping_add(1u32);
															(v155, v156, v157) = (v189, v193, v188);
															continue 'l25;
														} else {
															v160 = v188;
															break 'b30;
														}
													} else {
														v160 = v157;
														break 'b30;
													}
												} else {
													v160 = v157;
													break 'b30;
												}
											}
											v161 = bic_r(v131, v120);
											v162 = v160;
											v163 = and_r(v161, v162);
											v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v121);
											v165 = orr_r(v120, v163);
											v166 = bic_r(v131, v165);
											v167 = any(&v166);
											if v167 {
												v196 = v119.wrapping_add(1u32);
												(v118, v119, v120, v121) = (v166, v196, v165, v164);
												continue 'l19;
											} else {
												(v124, v125) = (v165, v164);
												break 'b24;
											}
										}
									} else {
										(v124, v125) = (v120, v121);
										break 'b24;
									}
								} else {
									(v124, v125) = (v120, v121);
									break 'b24;
								}
							}
							v126 = bic_r(v105, v124);
							v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v125);
							v32 = v127;
							break 'b4;
						}
					} else {
						v32 = v103;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}


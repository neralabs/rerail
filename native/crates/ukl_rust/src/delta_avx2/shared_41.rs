//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_single`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i927b11cdbe3bd432(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v44: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = (l64(a1)[first(&v3) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v3, v28, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v34);
					if v44 {
						v53 = cne_r(v35, splat(4294967295u32 as u32));
						v54 = and_r(v34, v53);
						v55 = any(&v54);
						if v55 {
							'b14: {
								v58 = add64(a0, splat64(180u64 as u64));
								v59 = lda_u32(v58, v54);
								v60 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v54, a0, v59, v35, splat(2u32 as u32));
								v61 = bsl_w(v54, v60, v36);
								v62 = lda_u32(v58, v54);
								v63 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v54, a0, v62, v35, splat(3u32 as u32));
								v64 = bsl_w(v54, v63, v37);
								v65 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v38);
								v66 = lda_u32(v58, v54);
								v67 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v54, a0, v66, v35, splat(4u32 as u32));
								v68 = ibf0aac7b214b037d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v54, a1, v67);
								v69 = v68;
								v70 = and_r(v54, v69);
								v71 = bic_r(v54, v70);
								v72 = bic_r(v71, v39);
								v73 = any(&v72);
								if v73 {
									v76 = lda_u32(v58, v72);
									v77 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a0, v76, v35, splat(5u32 as u32));
									v78 = iab7a5e3bae83f580(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a0, a2, a3, v61, v64);
									v79 = i1f2cbef78739ecbd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a1, v77, v78);
									v81 = ceq_r(v79, splat(4294967295u32 as u32));
									v82 = and_r(v72, v81);
									v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v40);
									v84 = orr_r(v39, v82);
									v85 = bic_r(v72, v70);
									v86 = bic_r(v85, v84);
									v87 = any(&v86);
									if v87 {
										v98 = i48572d7a11f34cb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v86, a0, a2, a3, v61, v64, splat64((0i64 as i64) as u64));
										v100 = ceq_r(v98, splat(4294967295u32 as u32));
										v101 = and_r(v86, v100);
										v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v83);
										v103 = orr_r(v84, v101);
										v104 = bic_r(v86, v70);
										v105 = bic_r(v104, v103);
										v106 = any(&v105);
										if v106 {
											v109 = cat_w(v98, R([vdupq_n_u32(0); 1]));
											v110 = fla((cx.fp as u64).wrapping_add(9728), 8);
											v111 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v105, a0, a2, v109, v110);
											v113 = cne_r(v111, splat(1u32 as u32));
											v114 = and_r(v105, v113);
											v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v102);
											v116 = orr_r(v103, v114);
											v117 = bic_r(v105, v70);
											v118 = bic_r(v117, v116);
											v119 = v41;
											v120 = and_r(v118, v119);
											v121 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
											v124 = and_r(v41, ne64(v42, v121));
											v125 = and_r(v118, v124);
											v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v115);
											v127 = orr_r(v116, v125);
											v128 = bic_r(v118, v70);
											v129 = bic_r(v128, v127);
											v130 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v43);
											v131 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v41);
											v132 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
											v133 = bsl_w(v129, v132, v42);
											(v90, v91, v92, v93, v94) = (v127, v126, v131, v133, v130);
											break 'b14;
										} else {
											(v90, v91, v92, v93, v94) = (v103, v102, v41, v42, v43);
											break 'b14;
										}
									} else {
										(v90, v91, v92, v93, v94) = (v84, v83, v41, v42, v43);
										break 'b14;
									}
								} else {
									(v90, v91, v92, v93, v94) = (v39, v40, v41, v42, v43);
									break 'b14;
								}
							}
							v95 = bic_r(v54, v90);
							v96 = any(&v95);
							if v96 {
								v136 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v95, a0, a2, a3, v65, v61, v64);
								(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v95, v136, v61, v64, v65, v90, v91, v92, v93, v94);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v90, v94, v91);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v39, v43, v40);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v39, v43, v40);
						break 'b9;
					}
				}
				v49 = bic_r(v3, v46);
				v50 = bsl_r(v49, v47, v48);
				v32 = v50;
				break 'b4;
			}
		} else {
			v30 = i40082d26b5f17611(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, v21, a2, a3);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92baad7e19270434(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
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
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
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

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i931ad01035a5cbd4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v90), splat(3u32 as u32))));
			v135 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v109, v132), 1);
			v136 = (((v79 as u64)) as *const u32).read_unaligned();
			v139 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v140 = and_r(v109, v139);
			v141 = orr_r(v108, v140);
			v142 = bic_r(v109, v141);
			v143 = any(&v142);
			if v143 {
				v146 = v76.wrapping_add(20u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v148 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v62, v147);
				v149 = i5fb876f8ac967a10(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v123, v148, v126, v90, v136, 5u32);
				v151 = ceq_r(v149, splat(4294967295u32 as u32));
				v152 = and_r(v142, v151);
				v153 = orr_r(v141, v152);
				v154 = bic_r(v142, v153);
				v155 = any(&v154);
				if v155 {
					'b17: {
						v158 = (cx.fp as u64).wrapping_add(21248);
						v159 = v76.wrapping_add(24u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v160);
						v163 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v163);
						v166 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v171 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v170);
						v172 = (cx.fp as u64).wrapping_add(23040);
						i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v76, v161, v164, 8u32, v166, v168, v171);
						v174 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 56);
						core::ptr::copy((v172 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v177 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v123, v126, v90, v136);
						v178 = v177;
						v179 = and_r(v154, v178);
						v180 = bic_r(v154, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v62, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v55;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v62, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v135, splat(268435455u32 as u32));
					v200 = v76.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v201);
					v203 = v76.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v204);
					v206 = (((v146 as u64)) as *const u32).read_unaligned();
					v207 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v206);
					v208 = (((v159 as u64)) as *const u32).read_unaligned();
					v209 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v208);
					v210 = i56883abd4d33d567(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v123, v202, v205, v207, v209, v158, v126, v90, v149, 5u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v213);
					v215 = (((v146 as u64)) as *const u32).read_unaligned();
					v216 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v215);
					v217 = (((v159 as u64)) as *const u32).read_unaligned();
					v218 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v217);
					v219 = id186aba18d0e2e94(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, splat64(v62 as u64), splat64(v123 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v158 as u64), splat64(v126 as u64), v90, v149, 5u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v154, v220);
					'l21: loop {
						v224 = any(&v222);
						if v224 {
							v228 = clt_r(v223, add_r(v199, v210));
							v229 = and_r(v222, v228);
							v230 = any(&v229);
							if v230 {
								ib4244bc04bf21cc1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v229, v198, v223);
								v234 = bic_r(v229, v153);
								v235 = any(&v234);
								if v235 {
									v238 = add_r(v223, splat(1u32 as u32));
									(v222, v223) = (v234, v238);
									continue 'l21;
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
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i932933706886ed91(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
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

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i934d7ae62d1de20a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i802b13e23115af99(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i90ae1411609ce249(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<1, 2>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<1, 2>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<1, 2>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words1(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<1, 2>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words1(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words1(add_r((lo::<1, 2>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9365540d1aecb547(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v79: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v97: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: bool;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v67: u32;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v138: R<1>;
	let mut v140: u32;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v241: u32;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v26 = (0u32 < a1);
				if v26 {
					v32 = 0u32;
					'l6: loop {
						'b12: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 7] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i8d77c9441117a4bb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							} else {
								i93d7eb7dc0115678(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				'b15: {
					v79 = any(&v75);
					if v79 {
						if v26 {
							(v81, v82, v83) = (v75, 0u32, splat(4294967295u32 as u32));
							'l18: loop {
								'b32: {
									v84 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v85 = (v82 as u64);
									v86 = v85.wrapping_mul(4u64);
									v87 = add64(v84, splat64(v86 as u64));
									v88 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v89 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v91 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v92 = clt_r(v88, v91);
									v93 = v92;
									v94 = and_r(v81, v93);
									v95 = any(&v94);
									if v95 {
										'b38: {
											v111 = ceq_r(v83, splat(4294967295u32 as u32));
											v112 = v111;
											v113 = bic_r(v94, v112);
											v114 = any(&v113);
											if v114 {
												v125 = add64(a0, splat64(v85.wrapping_mul(80u64) as u64));
												v126 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
												v127 = cat_w(v83, R([vdupq_n_u32(0); 1]));
												v129 = add64(a0, mul64(v127, splat64(80u64 as u64)));
												v132 = lda_u32(add64(v84, mul64(v127, splat64(4u64 as u64))), v113);
												v133 = ic47014bd0cd93e3f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v113, v125, v126, v129, v132);
												v134 = bsl_r(v113, v133, v111);
												v137 = v134;
												break 'b38;
											} else {
												v137 = v111;
												break 'b38;
											}
										}
										v138 = bsl_r(v94, v137, v92);
										v117 = v138;
										break 'b32;
									} else {
										v117 = v92;
										break 'b32;
									}
								}
								v118 = v117;
								v119 = and_r(v81, v118);
								v120 = bsl_r(v119, splat(v82 as u32), v83);
								v121 = bic_r(v81, v76);
								v122 = any(&v121);
								if v122 {
									v140 = v82.wrapping_add(1u32);
									if v122 {
										if ((v140 < a1)) {
											(v81, v82, v83) = (v121, v140, v120);
											continue 'l18;
										} else {
											v97 = v120;
											break 'b15;
										}
									} else {
										v97 = v120;
										break 'b15;
									}
								} else {
									v97 = v120;
									break 'b15;
								}
							}
						} else {
							v97 = splat(4294967295u32 as u32);
							break 'b15;
						}
					} else {
						v97 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				'b27: {
					v98 = bic_r(v75, v76);
					v100 = ceq_r(v97, splat(4294967295u32 as u32));
					v101 = and_r(v98, v100);
					v102 = bsl_r(v101, v77, v78);
					v103 = orr_r(v76, v101);
					v104 = bic_r(v98, v103);
					v105 = any(&v104);
					if v105 {
						'b35: {
							v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v149 = cat_w(v97, R([vdupq_n_u32(0); 1]));
							v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
							v152 = lda_u32(v151, v104);
							sta_u32(v151, v104, add_r(v152, splat(1u32 as u32)));
							v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
							v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v104), R([vdupq_n_u32(0); 1]));
							v159 = v158;
							v160 = and_r(v104, v159);
							v161 = any(&v160);
							if v161 {
								'b41: {
									v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
									cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
									v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
									v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
									v173 = ceq_r(v171, splat(4294967295u32 as u32));
									v174 = bic_r(v160, v173);
									v175 = any(&v174);
									if v175 {
										v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v186 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
										v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
										v190 = v187;
										break 'b41;
									} else {
										v190 = splat64((0i64 as i64) as u64);
										break 'b41;
									}
								}
								v192 = bsl_r(v160, ne64(v190, a2), v158);
								v178 = v192;
								break 'b35;
							} else {
								v178 = v158;
								break 'b35;
							}
						}
						v179 = v178;
						v180 = and_r(v104, v179);
						v181 = bic_r(v104, v180);
						v182 = bic_r(v181, v103);
						v183 = any(&v182);
						if v183 {
							v194 = i4c9e1e081a5d2299(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v97, a2, v152);
							v195 = v194;
							v196 = and_r(v182, v195);
							v197 = orr_r(v180, v196);
							v198 = bic_r(v182, v197);
							v199 = bic_r(v198, v103);
							v200 = any(&v199);
							if v200 {
								'b53: {
									if ((a3 != 0u64)) {
										(v211, v212) = (v199, 0u32);
										'l52: loop {
											'b58: {
												v213 = any(&v211);
												if v213 {
													v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
													v229 = clt_r(splat(v212 as u32), v227);
													v230 = and_r(v211, v229);
													v231 = any(&v230);
													if v231 {
														v234 = add_r(a4, v77);
														v235 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, splat(v212 as u32));
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
														v237 = bic_r(v230, v103);
														v238 = any(&v237);
														if v238 {
															v241 = v212.wrapping_add(1u32);
															(v211, v212) = (v237, v241);
															continue 'l52;
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												} else {
													break 'b58;
												}
											}
											v215 = add_r(a4, v77);
											v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
											v218 = mul_r(splat(4u32 as u32), v215);
											{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
								v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
								v164 = v209;
								break 'b27;
							} else {
								v164 = v77;
								break 'b27;
							}
						} else {
							v164 = v77;
							break 'b27;
						}
					} else {
						v164 = v77;
						break 'b27;
					}
				}
				v165 = bic_r(v75, v103);
				v166 = any(&v165);
				if v166 {
					(v75, v76, v77, v78) = (v165, v103, v164, v102);
					continue 'l7;
				} else {
					v30 = v102;
					break 'b5;
				}
			}
		} else {
			v28 = ie9e2f84eb440396c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i936bf2d52c986620(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v14 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words1(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93772844712ac6e2(cx: Cx, k: R<1>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<1>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93b841f0524a2625(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v127: R<2>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v163: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, v139);
													v142 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v138, ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v127);
							v131 = i15d8c8f0e7e2978f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, v23, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93cd12858e13c1f6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i2c8d275e8d423a76(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93d7eb7dc0115678(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = i0883b18ac6a0d43b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = ie28e000b26e792db(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = ie28e000b26e792db(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9402a4c20c28ee16(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v17: u32;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v76: R<1>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: u64;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: u64;
	let mut v205: i64;
	let mut v206: i64;
	let mut v207: i64;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: u64;
	let mut v266: u64;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: i64;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v332: bool;
	let mut v752: u64;
	let mut v753: u64;
	let mut v754: R<1>;
	let mut v755: u64;
	let mut v756: u64;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v359: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v372: u64;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v427: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v400: i64;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v469: u64;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v477: i64;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v679: i64;
	let mut v680: R<2>;
	let mut v681: i64;
	let mut v683: i64;
	let mut v685: u64;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v528: bool;
	let mut v705: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v541: i64;
	let mut v542: R<2>;
	let mut v543: i64;
	let mut v545: i64;
	let mut v547: u64;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v662: i64;
	let mut v663: R<2>;
	let mut v664: i64;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v594: i64;
	let mut v595: R<2>;
	let mut v596: i64;
	let mut v598: i64;
	let mut v600: u64;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v722: i64;
	let mut v723: i64;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v610: R<1>;
	let mut v611: u32;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v739: u32;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v637: i64;
	let mut v638: i64;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v57 = id429b68e09858c56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v57 {
			v59 = ib65d5e9141a1ce04(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v76 = v59;
			break 'b3;
		} else {
			'b6: {
				v61 = a0.wrapping_add(24u64);
				v62 = (((v61 as u64)) as *const u64).read_unaligned();
				v63 = a0.wrapping_add(8u64);
				v64 = (((v63 as u64)) as *const u64).read_unaligned();
				v65 = a0.wrapping_add(40u64);
				v66 = (((v63 as u64)) as *const u64).read_unaligned();
				v67 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v64, v65, v66, a2);
				v72 = (((v62.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((v72 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v81, v82, v83) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v81, v82, v83) = (v1, v6, v17);
					break 'b6;
				}
			}
			v84 = any(&v81);
			if v84 {
				v86 = (((v63 as u64)) as *const u64).read_unaligned();
				v87 = (((v63 as u64)) as *const u64).read_unaligned();
				v88 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v81, v86, v65, v87, splat(a2 as u32));
				(v91, v92, v93, v94) = (v81, v88, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v95 = any(&v91);
						if v95 {
							v106 = cne_r(v92, splat(4294967295u32 as u32));
							v107 = and_r(v91, v106);
							v108 = any(&v107);
							if v108 {
								v111 = (((v61 as u64)) as *const u64).read_unaligned();
								v112 = (((v63 as u64)) as *const u64).read_unaligned();
								v113 = (((v63 as u64)) as *const u64).read_unaligned();
								v114 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v107, v112, v65, v113, v92);
								v116 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v114));
								v119 = ld_u32((0u64.wrapping_add((v111 as u64))) as *const u8, ix_on(v107, v116), 1);
								v124 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v119, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v125 = and_r(v107, v124);
								v127 = ceq_r(v93, splat(0u32 as u32));
								v128 = bic_r(v125, v127);
								v130 = bsl_r(v125, bsl_r(v128, v94, v92), v94);
								v132 = bsl_r(v125, add_r(v93, splat(1u32 as u32)), v93);
								v133 = bic_r(v107, v82);
								v134 = any(&v133);
								if v134 {
									v137 = (((v63 as u64)) as *const u64).read_unaligned();
									v138 = (((v63 as u64)) as *const u64).read_unaligned();
									v139 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v137, v65, v138, v92);
									v140 = (((v63 as u64)) as *const u64).read_unaligned();
									v141 = (((v63 as u64)) as *const u64).read_unaligned();
									v142 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v140, v65, v141, splat(a2 as u32));
									v144 = clt_r(v139, v142);
									v145 = bic_r(v133, v144);
									v146 = bsl_r(v145, splat(4294967295u32 as u32), v139);
									(v91, v92, v93, v94) = (v133, v146, v132, v130);
									continue 'l9;
								} else {
									(v97, v98) = (v132, v130);
									break 'b14;
								}
							} else {
								(v97, v98) = (v93, v94);
								break 'b14;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b14;
						}
					}
					'b19: {
						v99 = bic_r(v81, v82);
						v101 = cne_r(v97, splat(1u32 as u32));
						v102 = and_r(v99, v101);
						v103 = any(&v102);
						if v103 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v150 = bsl_r(v102, splat(5u32 as u32), splat(v83 as u32));
							v151 = orr_r(v82, v102);
							(v154, v155) = (v151, v150);
							break 'b19;
						} else {
							(v154, v155) = (v82, splat(v83 as u32));
							break 'b19;
						}
					}
					v156 = bic_r(v99, v154);
					v157 = any(&v156);
					if v157 {
						'b24: {
							v159 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v156, a0, v98, 29u32);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v156, v161);
							v163 = any(&v162);
							if v163 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v98)[last(&v162)] as u32));
								v167 = bsl_r(v162, splat(6u32 as u32), v155);
								v168 = orr_r(v154, v162);
								(v171, v172) = (v168, v167);
								break 'b24;
							} else {
								(v171, v172) = (v154, v155);
								break 'b24;
							}
						}
						v173 = bic_r(v156, v171);
						v174 = any(&v173);
						if v174 {
							'b29: {
								v176 = i47fccd4b1fd6b0da(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v173, a0, a2, 28u32);
								v178 = cne_r(v176, splat(4294967295u32 as u32));
								v179 = and_r(v173, v178);
								v180 = any(&v179);
								if v180 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v184 = bsl_r(v179, splat(7u32 as u32), v172);
									v185 = orr_r(v171, v179);
									(v188, v189) = (v185, v184);
									break 'b29;
								} else {
									(v188, v189) = (v171, v172);
									break 'b29;
								}
							}
							v190 = bic_r(v173, v188);
							v191 = any(&v190);
							if v191 {
								v193 = (cx.fp as u64).wrapping_add(1792);
								v194 = ibf8741f24d97e90f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v190, a0, v98, v193, a3);
								v196 = cne_r(v194, splat(4294967295u32 as u32));
								v197 = and_r(v190, v196);
								v198 = bsl_r(v197, v194, v189);
								v199 = orr_r(v188, v197);
								v200 = bic_r(v190, v199);
								v201 = any(&v200);
								if v201 {
									'b36: {
										v204 = a0.wrapping_add(176u64);
										v205 = (((v204 as u64)) as *const i64).read_unaligned();
										v206 = (a2 as i64);
										v207 = (((v193 as u64)) as *const i64).read_unaligned();
										i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a1, 0u32, splat64(v205 as u64), splat64(v206 as u64), splat64(v207 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v209 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v98, 30u32);
										v211 = cne_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v200, v211);
										v213 = any(&v212);
										if v213 {
											v216 = i4d3fb36bd301f655(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v209, a3);
											v218 = cne_r(v216, splat(4294967295u32 as u32));
											v219 = and_r(v212, v218);
											v220 = bsl_r(v219, v216, v198);
											v221 = orr_r(v199, v219);
											(v224, v225) = (v221, v220);
											break 'b36;
										} else {
											(v224, v225) = (v199, v198);
											break 'b36;
										}
									}
									v226 = bic_r(v200, v224);
									v227 = any(&v226);
									if v227 {
										v229 = i47fccd4b1fd6b0da(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a2, 27u32);
										v231 = ceq_r(v229, splat(4294967295u32 as u32));
										v232 = and_r(v226, v231);
										v233 = bsl_r(v232, splat(4294967295u32 as u32), v225);
										v234 = orr_r(v224, v232);
										v235 = bic_r(v226, v234);
										v236 = any(&v235);
										if v236 {
											'b43: {
												v239 = (((v61 as u64)) as *const u64).read_unaligned();
												v240 = (((v63 as u64)) as *const u64).read_unaligned();
												v241 = (((v63 as u64)) as *const u64).read_unaligned();
												v242 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v235, v240, v65, v241, v229);
												v244 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v242));
												v247 = ld_u32((0u64.wrapping_add((v239 as u64))) as *const u8, ix_on(v235, v244), 1);
												v250 = cne_r(and_r(v247, splat(65535u32 as u32)), splat(23u32 as u32));
												v251 = and_r(v235, v250);
												v252 = any(&v251);
												if v252 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v229)[last(&v251)] as u32));
													v256 = bsl_r(v251, splat(8u32 as u32), v233);
													v257 = orr_r(v234, v251);
													(v260, v261) = (v257, v256);
													break 'b43;
												} else {
													(v260, v261) = (v234, v233);
													break 'b43;
												}
											}
											v262 = bic_r(v235, v260);
											v263 = any(&v262);
											if v263 {
												v265 = (((v63 as u64)) as *const u64).read_unaligned();
												v266 = (((v63 as u64)) as *const u64).read_unaligned();
												v267 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v262, v265, v65, v266, v229);
												(v270, v271, v272, v273, v274) = (v262, v267, v260, splat((0i64 as i32) as u32), v261);
												'l46: loop {
													'b51: {
														v275 = any(&v270);
														if v275 {
															v283 = cne_r(v271, splat(4294967295u32 as u32));
															v284 = and_r(v270, v283);
															v285 = any(&v284);
															if v285 {
																'b56: {
																	v288 = i0c233e87d8aa9942(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v284, a0, v271);
																	v290 = ceq_r(v288, R([vdupq_n_u32(0); 1]));
																	v291 = and_r(v284, v290);
																	v292 = bic_r(v284, v291);
																	v293 = bic_r(v292, v272);
																	v294 = any(&v293);
																	if v294 {
																		'b57: {
																			v297 = (((v61 as u64)) as *const u64).read_unaligned();
																			v298 = (((v63 as u64)) as *const u64).read_unaligned();
																			v299 = (((v63 as u64)) as *const u64).read_unaligned();
																			v300 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v293, v298, v65, v299, v271);
																			v302 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v300));
																			v305 = ld_u32((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v293, v302), 1);
																			v306 = and_r(v305, splat(65535u32 as u32));
																			v308 = ceq_r(v306, splat(25u32 as u32));
																			v309 = and_r(v293, v308);
																			v310 = bic_r(v293, v308);
																			v311 = any(&v309);
																			if v311 {
																				v321 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v322 = ie42b852fcb21ebc5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v309, a0, a1, a2, v273, v321, v271, a3);
																				v324 = cne_r(v322, splat(4294967295u32 as u32));
																				v325 = and_r(v309, v324);
																				v326 = bsl_r(v325, v322, v274);
																				v327 = orr_r(v272, v325);
																				(v330, v331) = (v326, v327);
																				break 'b57;
																			} else {
																				(v330, v331) = (v274, v272);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v332 = any(&v310);
																			if v332 {
																				'b67: {
																					v335 = ceq_r(v306, splat(26u32 as u32));
																					v336 = and_r(v310, v335);
																					v337 = bic_r(v310, v335);
																					v338 = any(&v336);
																					if v338 {
																						'b68: {
																							v350 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v336, a0, v271, 33u32);
																							v352 = ceq_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v336, v352);
																							v354 = any(&v353);
																							if v354 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v353)] as u32));
																								v362 = bsl_r(v353, splat(9u32 as u32), v330);
																								v363 = orr_r(v331, v353);
																								(v366, v367) = (v363, v362);
																								break 'b68;
																							} else {
																								(v366, v367) = (v331, v330);
																								break 'b68;
																							}
																						}
																						v368 = bic_r(v336, v291);
																						v369 = bic_r(v368, v366);
																						v370 = any(&v369);
																						if v370 {
																							'b80: {
																								v372 = (((v61 as u64)) as *const u64).read_unaligned();
																								v373 = (((v63 as u64)) as *const u64).read_unaligned();
																								v374 = (((v63 as u64)) as *const u64).read_unaligned();
																								v375 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v369, v373, v65, v374, v350);
																								v377 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v375));
																								v380 = ld_u32((0u64.wrapping_add((v372 as u64))) as *const u8, ix_on(v369, v377), 1);
																								v383 = cne_r(and_r(v380, splat(65535u32 as u32)), splat(25u32 as u32));
																								v384 = and_r(v369, v383);
																								v385 = any(&v384);
																								if v385 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v350)[last(&v384)] as u32));
																									v389 = bsl_r(v384, splat(10u32 as u32), v367);
																									v390 = orr_r(v366, v384);
																									(v393, v394) = (v390, v389);
																									break 'b80;
																								} else {
																									(v393, v394) = (v366, v367);
																									break 'b80;
																								}
																							}
																							v395 = bic_r(v369, v291);
																							v396 = bic_r(v395, v393);
																							v397 = any(&v396);
																							if v397 {
																								v400 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v401 = ie42b852fcb21ebc5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v396, a0, a1, a2, v273, v400, v350, a3);
																								v403 = cne_r(v401, splat(4294967295u32 as u32));
																								v404 = and_r(v396, v403);
																								v405 = bsl_r(v404, v401, v394);
																								v406 = orr_r(v393, v404);
																								(v357, v358) = (v405, v406);
																								break 'b67;
																							} else {
																								(v357, v358) = (v394, v393);
																								break 'b67;
																							}
																						} else {
																							(v357, v358) = (v367, v366);
																							break 'b67;
																						}
																					} else {
																						(v357, v358) = (v330, v331);
																						break 'b67;
																					}
																				}
																				v359 = any(&v337);
																				if v359 {
																					'b79: {
																						v410 = ceq_r(v306, splat(27u32 as u32));
																						v411 = and_r(v337, v410);
																						v412 = bic_r(v337, v410);
																						v413 = any(&v411);
																						if v413 {
																							'b81: {
																								v416 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v411, a0, v271, 35u32);
																								v418 = ceq_r(v416, splat(4294967295u32 as u32));
																								v419 = and_r(v411, v418);
																								v420 = any(&v419);
																								if v420 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v419)] as u32));
																									v430 = bsl_r(v419, splat(11u32 as u32), v357);
																									v431 = orr_r(v358, v419);
																									(v434, v435) = (v431, v430);
																									break 'b81;
																								} else {
																									(v434, v435) = (v358, v357);
																									break 'b81;
																								}
																							}
																							v436 = bic_r(v411, v291);
																							v437 = bic_r(v436, v434);
																							v438 = any(&v437);
																							if v438 {
																								'b90: {
																									v440 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v437, a0, v271, 36u32);
																									v442 = ceq_r(v440, splat(4294967295u32 as u32));
																									v443 = bic_r(v437, v442);
																									v444 = any(&v443);
																									if v444 {
																										v447 = (((v61 as u64)) as *const u64).read_unaligned();
																										v448 = (((v63 as u64)) as *const u64).read_unaligned();
																										v449 = (((v63 as u64)) as *const u64).read_unaligned();
																										v450 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v443, v448, v65, v449, v440);
																										v452 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v450));
																										v455 = ld_u32((0u64.wrapping_add((v447 as u64))) as *const u8, ix_on(v443, v452), 1);
																										v457 = bsl_r(v443, and_r(v455, splat(65535u32 as u32)), splat(0u32 as u32));
																										v460 = v457;
																										break 'b90;
																									} else {
																										v460 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v461 = ceq_r(v460, splat(31u32 as u32));
																									v463 = orr_r(v461, ceq_r(v460, splat(32u32 as u32)));
																									v464 = v463;
																									v465 = and_r(v437, v464);
																									v466 = any(&v465);
																									if v466 {
																										v469 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																										v471 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																										v474 = ld_u32((0u64.wrapping_add((v469 as u64))) as *const u8, ix_on(v465, v471), 1);
																										v475 = cat_w(v474, R([vdupq_n_u32(0); 1]));
																										v477 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v479 = bsl_r(v465, eq64(v475, splat64(v477 as u64)), v463);
																										v482 = v479;
																										break 'b93;
																									} else {
																										v482 = v463;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v483 = v482;
																									v484 = and_r(v437, v483);
																									v485 = any(&v484);
																									if v485 {
																										'b99: {
																											v487 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v271, 34u32);
																											v489 = ceq_r(v487, splat(4294967295u32 as u32));
																											v490 = and_r(v484, v489);
																											v491 = any(&v490);
																											if v491 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v490)] as u32));
																												v503 = bsl_r(v490, splat(12u32 as u32), v435);
																												v504 = orr_r(v434, v490);
																												(v507, v508) = (v504, v503);
																												break 'b99;
																											} else {
																												(v507, v508) = (v434, v435);
																												break 'b99;
																											}
																										}
																										v509 = bic_r(v484, v291);
																										v510 = bic_r(v509, v507);
																										v511 = any(&v510);
																										if v511 {
																											'b111: {
																												v513 = v461;
																												v514 = and_r(v510, v513);
																												v515 = bic_r(v510, v513);
																												v516 = any(&v514);
																												if v516 {
																													'b114: {
																														v519 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v514, a0, v440, 39u32);
																														v521 = ceq_r(v519, splat(4294967295u32 as u32));
																														v522 = and_r(v514, v521);
																														v523 = any(&v522);
																														if v523 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v522)] as u32));
																															v531 = bsl_r(v522, splat(16u32 as u32), v508);
																															v532 = orr_r(v507, v522);
																															(v535, v536) = (v532, v531);
																															break 'b114;
																														} else {
																															(v535, v536) = (v507, v508);
																															break 'b114;
																														}
																													}
																													v537 = bic_r(v514, v291);
																													v538 = bic_r(v537, v535);
																													v539 = any(&v538);
																													if v539 {
																														v541 = (((v204 as u64)) as *const i64).read_unaligned();
																														v542 = sx64(v273);
																														v543 = ((-1i64 as i32) as i64);
																														v545 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v547 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v549 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v519));
																														v552 = ld_u32((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v549), 1);
																														i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a1, 1u32, splat64(v541 as u64), splat64(v206 as u64), v542, splat64(v543 as u64), splat64(v545 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
																														v555 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a0, v440, 30u32);
																														v557 = cne_r(v555, splat(4294967295u32 as u32));
																														v558 = and_r(v538, v557);
																														v559 = any(&v558);
																														if v559 {
																															v562 = i4d3fb36bd301f655(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v558, a0, a1, splat(a2 as u32), v273, v555, a3);
																															v564 = cne_r(v562, splat(4294967295u32 as u32));
																															v565 = and_r(v558, v564);
																															v566 = bsl_r(v565, v562, v536);
																															v567 = orr_r(v535, v565);
																															(v526, v527) = (v566, v567);
																															break 'b111;
																														} else {
																															(v526, v527) = (v536, v535);
																															break 'b111;
																														}
																													} else {
																														(v526, v527) = (v536, v535);
																														break 'b111;
																													}
																												} else {
																													(v526, v527) = (v508, v507);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v528 = any(&v515);
																												if v528 {
																													'b127: {
																														v570 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v515, a0, v440, 35u32);
																														v572 = ceq_r(v570, splat(4294967295u32 as u32));
																														v573 = and_r(v515, v572);
																														v574 = any(&v573);
																														if v574 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v573)] as u32));
																															v584 = bsl_r(v573, splat(17u32 as u32), v526);
																															v585 = orr_r(v527, v573);
																															(v588, v589) = (v585, v584);
																															break 'b127;
																														} else {
																															(v588, v589) = (v527, v526);
																															break 'b127;
																														}
																													}
																													v590 = bic_r(v515, v291);
																													v591 = bic_r(v590, v588);
																													v592 = any(&v591);
																													if v592 {
																														v594 = (((v204 as u64)) as *const i64).read_unaligned();
																														v595 = sx64(v273);
																														v596 = ((-1i64 as i32) as i64);
																														v598 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v600 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v602 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v570));
																														v605 = ld_u32((0u64.wrapping_add((v600 as u64))) as *const u8, ix_on(v591, v602), 1);
																														i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v591, a1, 1u32, splat64(v594 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v598 as u64), cat_w(v605, R([vdupq_n_u32(0); 1])));
																														if v592 {
																															(v610, v611, v612, v613) = (v591, 0u32, v589, v588);
																															'l138: loop {
																																'b145: {
																																	if ((v611 == 0u32)) {
																																		v620 = 34u32;
																																		break 'b145;
																																	} else {
																																		v620 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v621 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v610, a0, v440, v620);
																																	v623 = ceq_r(v621, splat(4294967295u32 as u32));
																																	v624 = and_r(v610, v623);
																																	v625 = any(&v624);
																																	if v625 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v624)] as u32));
																																		v628 = bsl_r(v624, splat(18u32 as u32), v612);
																																		v629 = orr_r(v613, v624);
																																		(v632, v633) = (v629, v628);
																																		break 'b150;
																																	} else {
																																		(v632, v633) = (v613, v612);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v634 = bic_r(v610, v632);
																																	v635 = any(&v634);
																																	if v635 {
																																		v637 = (((v204 as u64)) as *const i64).read_unaligned();
																																		v638 = (v611 as i64);
																																		i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a1, 2u32, splat64(v637 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v638 as u64), cat_w(v621, R([vdupq_n_u32(0); 1])));
																																		v641 = ie03a4ea45322c842(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a0, a1, v621, a3);
																																		v643 = cne_r(v641, splat(4294967295u32 as u32));
																																		v644 = and_r(v634, v643);
																																		v645 = bsl_r(v644, v641, v633);
																																		v646 = orr_r(v632, v644);
																																		(v649, v650) = (v646, v645);
																																		break 'b153;
																																	} else {
																																		(v649, v650) = (v632, v633);
																																		break 'b153;
																																	}
																																}
																																v651 = bic_r(v610, v649);
																																v652 = any(&v651);
																																if v652 {
																																	v654 = v611.wrapping_add(1u32);
																																	if v652 {
																																		if ((v654 < 2u32)) {
																																			(v610, v611, v612, v613) = (v651, v654, v650, v649);
																																			continue 'l138;
																																		} else {
																																			(v577, v578) = (v649, v650);
																																			break 'b122;
																																		}
																																	} else {
																																		(v577, v578) = (v649, v650);
																																		break 'b122;
																																	}
																																} else {
																																	(v577, v578) = (v649, v650);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v577, v578) = (v588, v589);
																															break 'b122;
																														}
																													} else {
																														(v577, v578) = (v588, v589);
																														break 'b122;
																													}
																												} else {
																													(v577, v578) = (v527, v526);
																													break 'b122;
																												}
																											}
																											v579 = bic_r(v510, v291);
																											v580 = bic_r(v579, v577);
																											v581 = any(&v580);
																											if v581 {
																												v662 = (((v204 as u64)) as *const i64).read_unaligned();
																												v663 = sx64(v273);
																												v664 = ((-1i64 as i32) as i64);
																												i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a1, 2u32, splat64(v662 as u64), splat64(v206 as u64), v663, splat64(v664 as u64), splat64(v664 as u64), cat_w(v487, R([vdupq_n_u32(0); 1])));
																												v667 = ie03a4ea45322c842(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a0, a1, v487, a3);
																												v669 = cne_r(v667, splat(4294967295u32 as u32));
																												v670 = and_r(v580, v669);
																												v671 = bsl_r(v670, v667, v578);
																												v672 = orr_r(v577, v670);
																												v673 = bic_r(v580, v672);
																												v675 = bsl_r(v673, add_r(v273, splat((1i64 as i32) as u32)), v273);
																												v676 = orr_r(v291, v673);
																												(v494, v495, v496, v497) = (v676, v672, v675, v671);
																												break 'b98;
																											} else {
																												(v494, v495, v496, v497) = (v291, v577, v273, v578);
																												break 'b98;
																											}
																										} else {
																											(v494, v495, v496, v497) = (v291, v507, v273, v508);
																											break 'b98;
																										}
																									} else {
																										(v494, v495, v496, v497) = (v291, v434, v273, v435);
																										break 'b98;
																									}
																								}
																								v498 = bic_r(v437, v494);
																								v499 = bic_r(v498, v495);
																								v500 = any(&v499);
																								if v500 {
																									v679 = (((v204 as u64)) as *const i64).read_unaligned();
																									v680 = sx64(v496);
																									v681 = ((-1i64 as i32) as i64);
																									v683 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v685 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																									v687 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																									v690 = ld_u32((0u64.wrapping_add((v685 as u64))) as *const u8, ix_on(v499, v687), 1);
																									i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v499, a1, 1u32, splat64(v679 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v683 as u64), cat_w(v690, R([vdupq_n_u32(0); 1])));
																									if v500 {
																										(v695, v696, v697, v698) = (v499, 0u32, v497, v495);
																										'l108: loop {
																											'b117: {
																												if ((v696 == 0u32)) {
																													v705 = 34u32;
																													break 'b117;
																												} else {
																													v705 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v706 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v695, a0, v271, v705);
																												v708 = ceq_r(v706, splat(4294967295u32 as u32));
																												v709 = and_r(v695, v708);
																												v710 = any(&v709);
																												if v710 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v709)] as u32));
																													v713 = bsl_r(v709, splat(12u32 as u32), v697);
																													v714 = orr_r(v698, v709);
																													(v717, v718) = (v714, v713);
																													break 'b130;
																												} else {
																													(v717, v718) = (v698, v697);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v719 = bic_r(v695, v717);
																												v720 = any(&v719);
																												if v720 {
																													v722 = (((v204 as u64)) as *const i64).read_unaligned();
																													v723 = (v696 as i64);
																													i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a1, 2u32, splat64(v722 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v723 as u64), cat_w(v706, R([vdupq_n_u32(0); 1])));
																													v726 = ie03a4ea45322c842(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a0, a1, v706, a3);
																													v728 = cne_r(v726, splat(4294967295u32 as u32));
																													v729 = and_r(v719, v728);
																													v730 = bsl_r(v729, v726, v718);
																													v731 = orr_r(v717, v729);
																													(v734, v735) = (v731, v730);
																													break 'b137;
																												} else {
																													(v734, v735) = (v717, v718);
																													break 'b137;
																												}
																											}
																											v736 = bic_r(v695, v734);
																											v737 = any(&v736);
																											if v737 {
																												v739 = v696.wrapping_add(1u32);
																												if v737 {
																													if ((v739 < 2u32)) {
																														(v695, v696, v697, v698) = (v736, v739, v735, v734);
																														continue 'l108;
																													} else {
																														(v423, v424, v425, v426) = (v494, v735, v734, v496);
																														break 'b79;
																													}
																												} else {
																													(v423, v424, v425, v426) = (v494, v735, v734, v496);
																													break 'b79;
																												}
																											} else {
																												(v423, v424, v425, v426) = (v494, v735, v734, v496);
																												break 'b79;
																											}
																										}
																									} else {
																										(v423, v424, v425, v426) = (v494, v497, v495, v496);
																										break 'b79;
																									}
																								} else {
																									(v423, v424, v425, v426) = (v494, v497, v495, v496);
																									break 'b79;
																								}
																							} else {
																								(v423, v424, v425, v426) = (v291, v435, v434, v273);
																								break 'b79;
																							}
																						} else {
																							(v423, v424, v425, v426) = (v291, v357, v358, v273);
																							break 'b79;
																						}
																					}
																					v427 = any(&v412);
																					if v427 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v412)] as u32));
																						v748 = bsl_r(v412, splat(13u32 as u32), v424);
																						v749 = orr_r(v425, v412);
																						(v341, v342, v343, v344) = (v423, v749, v426, v748);
																						break 'b64;
																					} else {
																						(v341, v342, v343, v344) = (v423, v425, v426, v424);
																						break 'b64;
																					}
																				} else {
																					(v341, v342, v343, v344) = (v291, v358, v273, v357);
																					break 'b64;
																				}
																			} else {
																				(v341, v342, v343, v344) = (v291, v331, v273, v330);
																				break 'b64;
																			}
																		}
																		v345 = bic_r(v293, v341);
																		v346 = bic_r(v345, v342);
																		v348 = bsl_r(v346, add_r(v343, splat((1i64 as i32) as u32)), v343);
																		(v314, v315, v316) = (v342, v348, v344);
																		break 'b56;
																	} else {
																		(v314, v315, v316) = (v272, v273, v274);
																		break 'b56;
																	}
																}
																v317 = bic_r(v284, v314);
																v318 = any(&v317);
																if v318 {
																	v752 = (((v63 as u64)) as *const u64).read_unaligned();
																	v753 = (((v63 as u64)) as *const u64).read_unaligned();
																	v754 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v752, v65, v753, v271);
																	v755 = (((v63 as u64)) as *const u64).read_unaligned();
																	v756 = (((v63 as u64)) as *const u64).read_unaligned();
																	v757 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v755, v65, v756, v229);
																	v759 = clt_r(v754, v757);
																	v760 = bic_r(v317, v759);
																	v761 = bsl_r(v760, splat(4294967295u32 as u32), v754);
																	(v270, v271, v272, v273, v274) = (v317, v761, v314, v315, v316);
																	continue 'l46;
																} else {
																	(v277, v278) = (v314, v316);
																	break 'b51;
																}
															} else {
																(v277, v278) = (v272, v274);
																break 'b51;
															}
														} else {
															(v277, v278) = (v272, v274);
															break 'b51;
														}
													}
													v279 = bic_r(v262, v277);
													v280 = bsl_r(v279, splat(4294967295u32 as u32), v278);
													v76 = v280;
													break 'b3;
												}
											} else {
												v76 = v261;
												break 'b3;
											}
										} else {
											v76 = v233;
											break 'b3;
										}
									} else {
										v76 = v225;
										break 'b3;
									}
								} else {
									v76 = v198;
									break 'b3;
								}
							} else {
								v76 = v189;
								break 'b3;
							}
						} else {
							v76 = v172;
							break 'b3;
						}
					} else {
						v76 = v155;
						break 'b3;
					}
				}
			} else {
				v76 = splat(v83 as u32);
				break 'b3;
			}
		}
	}
	return v76;
}

/// `rel_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403162b5acd01c2(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403676859ec8fe0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}


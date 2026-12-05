//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3d490cc813a762(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v107 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v61, v64, false);
			v109 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v94, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v94, 216);
			v112 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v118 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v47, v123);
			i2058460060312e45(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a5940bfec63e571(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: u64;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ld_u32(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i74f6b65edc57b52c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = i61ffd20d10c41cd5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = iaab388137433bcad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = iaab388137433bcad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i3853ad3d66acd104(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = (((v39 as u64)) as *const u64).read_unaligned();
												v214 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v217 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v208, v214), 1);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = iaeb9584ebb0fa593(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, splat64(a1 as u64), a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = (((v39 as u64)) as *const u64).read_unaligned();
														v255 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v260 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v253 as u64))) as *const u8, ix_on(v243, v255), 1);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a5a89e50f95f365(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v124: bool;
	let mut v113: R<1>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v126: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v136: R<1>;
	let mut v143: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	'b5: {
		v2 = k;
		v23 = (l64(a0)[first(&v2) & 15] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a3)[first(&v2) & 15] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
			v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v2);
			v39 = ceq_r(v37, splat(0u32 as u32));
			v40 = and_r(v2, v39);
			v41 = bic_r(v2, v40);
			v42 = any(&v41);
			if v42 {
				v49 = lda_u64(add64(a0, splat64(224u64 as u64)), v41);
				v50 = add64(a0, splat64(176u64 as u64));
				v51 = lda_u64(v50, v41);
				v52 = i6e6b4084611a4eb7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v41, v51, a1);
				v54 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v37));
				v57 = lda_u32(add64(v49, cat_w(v54, R([vdupq_n_u32(0); 1]))), v41);
				(v60, v61, v62) = (v41, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								'b16: {
									v81 = add_r(v54, splat(4u32 as u32));
									v82 = mul_r(splat(5u32 as u32), v61);
									v88 = lda_u32(add64(v49, cat_w(add_r(v81, mul_r(splat(4u32 as u32), add_r(v82, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v77);
									v89 = ceq_r(v88, a2);
									v90 = v89;
									v91 = and_r(v77, v90);
									v92 = any(&v91);
									if v92 {
										v100 = lda_u32(add64(v49, cat_w(add_r(v81, mul_r(splat(4u32 as u32), add_r(v82, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v91);
										v102 = bsl_r(v91, ceq_r(v100, v52), v89);
										v105 = v102;
										break 'b16;
									} else {
										v105 = v89;
										break 'b16;
									}
								}
								v106 = v105;
								v107 = and_r(v77, v106);
								v108 = bsl_r(v107, v61, v62);
								v109 = bic_r(v77, v40);
								v110 = any(&v109);
								if v110 {
									v113 = bsl_r(v109, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v109, v113, v108);
									continue 'l6;
								} else {
									v65 = v108;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v41, v67);
					v69 = orr_r(v40, v68);
					v70 = bic_r(v41, v69);
					v71 = any(&v70);
					if v71 {
						v118 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v121, v122, v123) = (v70, splat(0u32 as u32), v118);
						'l17: loop {
							'b24: {
								v124 = any(&v121);
								if v124 {
									v156 = lda_u64(v50, v121);
									v160 = lda_u32(add64(v156, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
									v162 = clt_r(v122, v160);
									v163 = and_r(v121, v162);
									v164 = any(&v163);
									if v164 {
										'b27: {
											v170 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v122.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v171 = and_r(v163, v170);
											v172 = any(&v171);
											if v172 {
												v179 = iae2a99fcdb021095(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v171, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v122)))));
												v180 = v179;
												v184 = bsl_r(v171, mul_r(eor_r(v123, (lo::<1, 2>(v180))), splat(2246822519u32 as u32)), v123);
												v189 = bsl_r(v171, mul_r(eor_r(v184, (lo::<1, 2>(shr64(v180, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v123);
												v192 = v189;
												break 'b27;
											} else {
												v192 = v123;
												break 'b27;
											}
										}
										v193 = bic_r(v163, v69);
										v194 = any(&v193);
										if v194 {
											v197 = bsl_r(v193, add_r(v122, splat(1u32 as u32)), v122);
											(v121, v122, v123) = (v193, v197, v192);
											continue 'l17;
										} else {
											v126 = v192;
											break 'b24;
										}
									} else {
										v126 = v123;
										break 'b24;
									}
								} else {
									v126 = v123;
									break 'b24;
								}
							}
							v128 = eor_r(v126, R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v129 = add_r(v54, splat(4u32 as u32));
							v130 = mul_r(splat(5u32 as u32), v65);
							v136 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							sta_u32(a3, v70, v136);
							v143 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v149 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v154 = bsl_r(v70, add_r(v143, mul_r(splat(4u32 as u32), and_r(v128, sub_r(v149, splat(1u32 as u32))))), splat(4294967295u32 as u32));
							v46 = v154;
							break 'b5;
						}
					} else {
						v46 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v46 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v44 = ieb0ba38869bd284d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1, a2, v27);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a5b404992617db9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = id299375415d3197d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a6bdaf501cbb95e(cx: Cx) {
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
	ibc3693526c244d9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a7c31292a877f76(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	'b3: {
		v1 = k;
		v12 = fla((cx.fp as u64).wrapping_add(12800), 24);
		v13 = fla((cx.fp as u64).wrapping_add(13568), 24);
		v14 = (l64(a1)[first(&v1) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			ide4e30d68286616e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
			v21 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			i5919c260bc70b9f1(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v14, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(13568), &v1, 24);
	v29 = fla((cx.fp as u64).wrapping_add(14336), 48);
	zrob((cx.fp as u64).wrapping_add(14336), &v1, 48);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 24);
	v32 = i85342ddb96f2a7ee(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v31);
	{ let i = words1(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(14344), 48);
	v35 = fla((cx.fp as u64).wrapping_add(12804), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(12804)) as *const u8, iota(0), 24);
	v37 = i0e15186dfa563662(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v36);
	v38 = ld_u32(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 24);
	v39 = i0e15186dfa563662(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v38);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v37, v39), |j| (((cx.fp as u64).wrapping_add(14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14352), 48);
	v44 = fla((cx.fp as u64).wrapping_add(12812), 24);
	v45 = ld_u32(((cx.fp as u64).wrapping_add(12812)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v45, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14360), 48);
	v49 = fla((cx.fp as u64).wrapping_add(12816), 24);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v50, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = fla((cx.fp as u64).wrapping_add(14368), 48);
	v54 = fla((cx.fp as u64).wrapping_add(12808), 24);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v55, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(14376), 48);
	v59 = fla((cx.fp as u64).wrapping_add(12820), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(12820)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v60, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v64 = 0u32;
	'l4: loop {
		v66 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v67 = lo::<1, 2>(v66);
		v69 = ((v64 as u64)).wrapping_mul(8u64);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(14336).wrapping_add((v69 as u64))) as *const u8, iota(0), 48);
		v72 = add_r(v67, splat(40u32 as u32));
		v74 = i6bad62e78096314f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v72, a4, v64, v71);
		v75 = any(&v1);
		if v75 {
			v77 = v64.wrapping_add(1u32);
			if v75 {
				if ((v77 < 6u32)) {
					v64 = v77;
					continue 'l4;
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

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa327a03a2ef510(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i89e44b9696bbacef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac380a5609e4aff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ia999afa8a4f89186(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac762cdb779275b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, splat(0u32 as u32), splat(v11 as u32), v5);
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, splat(7u32 as u32));
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							'b12: {
								v47 = add64(a0, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1])));
								v48 = lda_u32(v47, v40);
								v50 = ne64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
								v51 = v50;
								v52 = and_r(v40, v51);
								v53 = any(&v52);
								if v53 {
									v56 = lda_u32(v47, v52);
									v59 = bsl_r(v52, eq64(cat_w(v56, R([vdupq_n_u32(0); 1])), a1), v50);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v50;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v40, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ceq_r(v28, splat(0u32 as u32));
									v69 = bic_r(v64, v68);
									v70 = ceq_r(v28, splat(2u32 as u32));
									v73 = orr_r(v70, ceq_r(v28, splat(3u32 as u32)));
									v74 = bic_r(v69, v73);
									v78 = bsl_r(v64, ceq_r(bsl_r(v69, bsl_r(v74, splat(3u32 as u32), splat(4u32 as u32)), splat(5u32 as u32)), a2), v62);
									v81 = v78;
									break 'b15;
								} else {
									v81 = v62;
									break 'b15;
								}
							}
							v82 = v81;
							v83 = and_r(v40, v82);
							v84 = bsl_r(v83, v28, v29);
							v85 = orr_r(v30, v83);
							v86 = bic_r(v40, v85);
							v87 = any(&v86);
							if v87 {
								v90 = bsl_r(v86, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29, v30) = (v86, v90, v84, v85);
								continue 'l3;
							} else {
								(v33, v34) = (v85, v84);
								break 'b9;
							}
						} else {
							(v33, v34) = (v30, v29);
							break 'b9;
						}
					} else {
						(v33, v34) = (v30, v29);
						break 'b9;
					}
				}
				v35 = bic_r(v1, v33);
				v36 = bsl_r(v35, splat(4294967295u32 as u32), v34);
				v25 = v36;
				break 'b4;
			}
		} else {
			v23 = i5faacd85f1ce78de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0603858af6afd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0b501919f192e5(cx: Cx) {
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
	i132d83812fc425c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b41b94906a4f2fc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	v3 = k;
	(v13, v14, v15) = (v3, a1, splat64(0u64 as u64));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v19 = cne_r(v14, splat(4294967295u32 as u32));
			v20 = and_r(v13, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v24 = fla((cx.fp as u64).wrapping_add(6912), 80);
					v25 = fla((cx.fp as u64).wrapping_add(9472), 80);
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v20, a0, v14);
					v27 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v20, 80);
					v31 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
					v32 = fla((cx.fp as u64).wrapping_add(6976), 80);
					v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v34 = v33;
					v35 = and_r(v20, v34);
					v36 = bic_r(v20, v34);
					v37 = cgt_r(a3, splat(0u32 as u32));
					v38 = v37;
					v39 = and_r(v35, v38);
					v40 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
					v45 = lda_u64(add64(v40, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v39);
					v48 = and_r(and_r(v37, ne64(v45, splat64(0u64 as u64))), splat(1));
					v49 = any(&v36);
					if v49 {
						v52 = i1084d29d491c50e6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v24, a2, a3);
						v54 = bsl_r(v36, and_r(v52, splat(1)), v48);
						v57 = v54;
						break 'b8;
					} else {
						v57 = v48;
						break 'b8;
					}
				}
				v59 = cne_r(v57, R([vdupq_n_u32(0); 1]));
				v60 = bic_r(v20, v59);
				v61 = fla((cx.fp as u64).wrapping_add(6960), 80);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 80);
				v63 = fla((cx.fp as u64).wrapping_add(6956), 80);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 80);
				v69 = bsl_w(v20, add64(v15, bsl_w(v60, cat_w(sub_r(v62, v64), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v15);
				v70 = fla((cx.fp as u64).wrapping_add(6964), 80);
				v71 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
				v72 = bsl_r(v20, v71, v14);
				(v13, v14, v15) = (v20, v72, v69);
				continue 'l1;
			} else {
				return v15;
			}
		} else {
			return v15;
		}
	}
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6d8cb8aa8ef176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ba11a64ffacdec3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i717062e2b934b09d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bd932060bbf28fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v9: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v63: u32;
	let mut v64: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v89: u32;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: u64;
	let mut v105: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v124: u32;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v139: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v155: u32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u64;
	'b3: {
		v9 = k;
		v29 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = (cx.fp as u64).wrapping_add(7424);
		(((v32 as u64)) as *mut u64).write_unaligned(a0);
		v34 = (cx.fp as u64).wrapping_add(10752);
		v35 = (cx.fp as u64).wrapping_add(17664);
		ib3b342454cef72dd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
		v37 = (cx.fp as u64).wrapping_add(45568);
		core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 216);
		core::ptr::copy((v35 as u64) as *const u8, (v34 as u64) as *mut u8, 216);
		v40 = (((v34 as u64)) as *const u32).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(10760);
		v42 = (((v41 as u64)) as *const u32).read_unaligned();
		v44 = v40.wrapping_add(v42).wrapping_mul(a2);
		v45 = (!63u32);
		v47 = ((383u32 & v45)).wrapping_add(4194304u32);
		v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v51 = (cx.fp as u64).wrapping_add(7432);
		(((v51 as u64)) as *mut u32).write_unaligned(v47);
		v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
		v57 = (cx.fp as u64).wrapping_add(7436);
		(((v57 as u64)) as *mut u32).write_unaligned(v56);
		v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
		v64 = (cx.fp as u64).wrapping_add(7440);
		(((v64 as u64)) as *mut u32).write_unaligned(v63);
		v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
		v73 = (cx.fp as u64).wrapping_add(7444);
		(((v73 as u64)) as *mut u32).write_unaligned(v72);
		v78 = (v72.wrapping_add(8u32.wrapping_mul(v44)).wrapping_add(63u32) & v45);
		v79 = (cx.fp as u64).wrapping_add(7448);
		(((v79 as u64)) as *mut u32).write_unaligned(v78);
		v81 = 4u32.wrapping_mul(v44);
		v84 = (v78.wrapping_add(v81).wrapping_add(63u32) & v45);
		v85 = (cx.fp as u64).wrapping_add(7452);
		(((v85 as u64)) as *mut u32).write_unaligned(v84);
		v89 = (v84.wrapping_add(v81).wrapping_add(63u32) & v45);
		v90 = (cx.fp as u64).wrapping_add(7488);
		(((v90 as u64)) as *mut u32).write_unaligned(a2);
		v92 = (cx.fp as u64).wrapping_add(7492);
		v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(7496);
		v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		(((v96 as u64)) as *mut u32).write_unaligned(v98);
		v100 = (cx.fp as u64).wrapping_add(7500);
		v101 = (cx.fp as u64).wrapping_add(10764);
		v102 = (((v101 as u64)) as *const u32).read_unaligned();
		(((v100 as u64)) as *mut u32).write_unaligned(v102);
		v104 = (cx.fp as u64).wrapping_add(7504);
		v105 = (((v41 as u64)) as *const u32).read_unaligned();
		(((v104 as u64)) as *mut u32).write_unaligned(v105);
		v107 = (cx.fp as u64).wrapping_add(7508);
		v108 = (((v34 as u64)) as *const u32).read_unaligned();
		(((v107 as u64)) as *mut u32).write_unaligned(v108);
		v110 = (cx.fp as u64).wrapping_add(7512);
		v111 = a2.wrapping_add(128u32);
		(((v110 as u64)) as *mut u32).write_unaligned(v111.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
		v115 = (cx.fp as u64).wrapping_add(7516);
		(((v115 as u64)) as *mut u32).write_unaligned(v111.checked_div(128u32).unwrap_or(0));
		v118 = (cx.fp as u64).wrapping_add(7520);
		v119 = (((v96 as u64)) as *const u32).read_unaligned();
		if ((v119 == 2u32)) {
			v124 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v127 = v124;
			break 'b3;
		} else {
			v127 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		(((v118 as u64)) as *mut u32).write_unaligned(v127);
		v129 = (cx.fp as u64).wrapping_add(7524);
		v130 = (((v96 as u64)) as *const u32).read_unaligned();
		if ((v130 == 0u32)) {
			v139 = 0u32;
			break 'b6;
		} else {
			v134 = (((v92 as u64)) as *const u32).read_unaligned();
			v135 = (((v104 as u64)) as *const u32).read_unaligned();
			v137 = v134.wrapping_add(2u32.wrapping_mul(v135));
			v139 = v137;
			break 'b6;
		}
	}
	'b9: {
		(((v129 as u64)) as *mut u32).write_unaligned(v139);
		v141 = (((v96 as u64)) as *const u32).read_unaligned();
		if ((v141 == 2u32)) {
			v144 = (((v92 as u64)) as *const u32).read_unaligned();
			v145 = 2u32.wrapping_mul(v144);
			v146 = (((v118 as u64)) as *const u32).read_unaligned();
			v147 = v145.wrapping_mul(v146);
			v155 = v147;
			break 'b9;
		} else {
			v149 = (((v92 as u64)) as *const u32).read_unaligned();
			v150 = 4u32.wrapping_mul(v149);
			v151 = (((v100 as u64)) as *const u32).read_unaligned();
			v153 = v150.wrapping_add(6u32.wrapping_mul(v151));
			v155 = v153;
			break 'b9;
		}
	}
	v156 = (cx.fp as u64).wrapping_add(7460);
	(((v156 as u64)) as *mut u32).write_unaligned(v89);
	v158 = (((v129 as u64)) as *const u32).read_unaligned();
	v159 = 384u32.wrapping_mul(v158);
	v160 = (((v110 as u64)) as *const u32).read_unaligned();
	v164 = (v89.wrapping_add(v159.wrapping_mul(v160)).wrapping_add(63u32) & v45);
	v165 = (cx.fp as u64).wrapping_add(7464);
	(((v165 as u64)) as *mut u32).write_unaligned(v164);
	v167 = (((v129 as u64)) as *const u32).read_unaligned();
	v168 = 768u32.wrapping_mul(v167);
	v169 = (((v118 as u64)) as *const u32).read_unaligned();
	v173 = (v164.wrapping_add(v168.wrapping_mul(v169)).wrapping_add(63u32) & v45);
	v174 = (cx.fp as u64).wrapping_add(7468);
	(((v174 as u64)) as *mut u32).write_unaligned(v173);
	v176 = (((v100 as u64)) as *const u32).read_unaligned();
	v177 = 128u32.wrapping_mul(v176);
	v178 = (((v115 as u64)) as *const u32).read_unaligned();
	v182 = (v173.wrapping_add(v177.wrapping_mul(v178)).wrapping_add(63u32) & v45);
	v183 = (cx.fp as u64).wrapping_add(7472);
	(((v183 as u64)) as *mut u32).write_unaligned(v182);
	v185 = (((v100 as u64)) as *const u32).read_unaligned();
	v189 = (v182.wrapping_add(256u32.wrapping_mul(v185)).wrapping_add(63u32) & v45);
	v190 = (cx.fp as u64).wrapping_add(7476);
	(((v190 as u64)) as *mut u32).write_unaligned(v189);
	v192 = (((v104 as u64)) as *const u32).read_unaligned();
	v193 = 4u32.wrapping_mul(v192);
	v198 = (v189.wrapping_add(v193.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v199 = (cx.fp as u64).wrapping_add(7480);
	(((v199 as u64)) as *mut u32).write_unaligned(v198);
	v201 = (((v104 as u64)) as *const u32).read_unaligned();
	v206 = (v198.wrapping_add(8u32.wrapping_mul(v201).wrapping_mul(a2)).wrapping_add(63u32) & v45);
	v207 = (cx.fp as u64).wrapping_add(7484);
	(((v207 as u64)) as *mut u32).write_unaligned(v206);
	v209 = v206.wrapping_add(64u32);
	v213 = (v209.wrapping_add(32u32.wrapping_mul(v155)).wrapping_add(63u32) & v45);
	v214 = (cx.fp as u64).wrapping_add(7456);
	(((v214 as u64)) as *mut u32).write_unaligned(v213);
	v216 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v32 as u64) as *const u8, (v216 as u64) as *mut u8, 104);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c36ca03f44db9be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c4154e28b29d9af(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v42: bool;
	let mut v33: R<1>;
	let mut v47: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: u8;
	let mut v66: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v68: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: u8;
	let mut v31: R<1>;
	let mut v52: u32;
	let mut v59: u32;
	'b5: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b8: {
				if v15 {
					'b9: {
						v42 = (a1 < 8u32);
						if v42 {
							v47 = a1;
							break 'b9;
						} else {
							v47 = 8u32;
							break 'b9;
						}
					}
					if ((0u32 < v47)) {
						(v21, v22) = (splat(if false { u32::MAX } else { 0 }), 0u32);
						'l15: loop {
							v23 = v21;
							v24 = bic_r(v14, v23);
							v28 = (((base_on(&v24, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v31 = orr_r(v21, ceq_r(splat(((v28 as u32)) as u32), a2));
							if v15 {
								v52 = v22.wrapping_add(1u32);
								if v15 {
									'b22: {
										if v42 {
											v59 = a1;
											break 'b22;
										} else {
											v59 = 8u32;
											break 'b22;
										}
									}
									if ((v52 < v59)) {
										(v21, v22) = (v31, v52);
										continue 'l15;
									} else {
										v33 = v31;
										break 'b8;
									}
								} else {
									v33 = v31;
									break 'b8;
								}
							} else {
								v33 = v31;
								break 'b8;
							}
						}
					} else {
						v33 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v33 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			}
			'b14: {
				v35 = ceq_r(v33, R([vdupq_n_u32(0); 1]));
				v36 = bic_r(v14, v35);
				v38 = (((base_on(&v36, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
				if ((((v38 as u32)) == 0u32)) {
					v66 = 1u32;
					break 'b14;
				} else {
					v66 = 0u32;
					break 'b14;
				}
			}
			v68 = bsl_r(v14, bsl_r(v36, splat(v66 as u32), splat(2u32 as u32)), splat(0u32 as u32));
			v19 = v68;
			break 'b5;
		} else {
			v19 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v19;
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c46b19e26643acb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v85: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v72: R<2>;
	let mut v75: u32;
	let mut v95: u32;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(7424), 12);
	zrob((cx.fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7428), 12);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v21, |j| (((cx.fp as u64).wrapping_add(7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7432), 12);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					'b10: {
						v33 = fla((cx.fp as u64).wrapping_add(8448), 32);
						v35 = ((v32 as u64)).wrapping_mul(8u64);
						v36 = add64(v33, splat64(v35 as u64));
						v37 = lda_u64(a1, v0);
						v38 = lo::<1, 2>(v37);
						v40 = ((v28 as u64)).wrapping_mul(4u64);
						v42 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add((v40 as u64))) as *const u8, iota(0), 12);
						v43 = add_r(v42, splat(v32 as u32));
						v44 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v38, a2);
						v45 = fla((cx.fp as u64).wrapping_add(17152), 80);
						v46 = (l64(a0)[first(&v0) & 15] as u64);
						v48 = eq64(a0, splat64(v46 as u64));
						v49 = bic_r(v0, v48);
						v50 = any(&v49);
						if v50 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v44);
							v65 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v46, v44);
							v69 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						}
					}
					v72 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v45, a2, v43);
					{ let i = words1(iota(0)); stj_u64(v0, v72, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v30 {
						v75 = v32.wrapping_add(1u32);
						if v30 {
							if ((v75 < 4u32)) {
								v32 = v75;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b11: {
			v53 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v54 = lo::<1, 2>(v53);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = i05aa3486bcadfe65(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v54, v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v85 = bsl_r(v59, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v88 = add64(a3, splat64((((v28 as u64)).wrapping_mul(4u64)) as u64));
				v89 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v88, v59, v89);
				v93 = v85;
				break 'b11;
			} else {
				v93 = v29;
				break 'b11;
			}
		}
		if v30 {
			v95 = v28.wrapping_add(1u32);
			if v30 {
				if ((v95 < 3u32)) {
					(v28, v29) = (v95, v93);
					continue 'l1;
				} else {
					return v93;
				}
			} else {
				return v93;
			}
		} else {
			return v93;
		}
	}
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c57ae6faa76ee88(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v149: u32;
	let mut v144: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v177: u32;
	let mut v203: u32;
	let mut v198: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v216: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u64;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v249: u32;
	let mut v231: u32;
	let mut v257: u32;
	let mut v252: u32;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v285: u32;
	let mut v311: u32;
	let mut v306: u32;
	let mut v313: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v324: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v388: u64;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: u32;
	let mut v411: u32;
	let mut v393: u32;
	let mut v419: u32;
	let mut v414: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v432: u32;
	let mut v435: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v455: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v459: u32;
	let mut v461: u32;
	let mut v465: u32;
	let mut v447: u32;
	let mut v473: u32;
	let mut v468: u32;
	let mut v475: u32;
	let mut v476: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v486: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v496: u64;
	let mut v509: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v513: u32;
	let mut v515: u32;
	let mut v519: u32;
	let mut v501: u32;
	let mut v522: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v535: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v545: u64;
	let mut v550: u32;
	v11 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v11, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v11, v110);
		v112 = bic_r(v11, v111);
		v113 = any(&v112);
		if v113 {
			'b15: {
				v124 = v82.wrapping_add(16u64);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v125.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v131 = v79.wrapping_add(0u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v132);
						v135 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v141 = v135.wrapping_add(128u32.wrapping_mul(v137.wrapping_mul(8u32).wrapping_add(0u32)));
						if v113 {
							v149 = 0u32;
							'l16: loop {
								v151 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v151);
								v153 = 4u32.wrapping_mul(v149);
								v156 = v152.wrapping_add(((344u32.wrapping_add(v153) as u64)));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v157);
								v162 = (((v158.wrapping_add(((v141.wrapping_add(v153) as u64))) as u64)) as *const u32).read_unaligned();
								(((v156 as u64)) as *mut u32).write_unaligned(v162);
								if v113 {
									v177 = v149.wrapping_add(1u32);
									if v113 {
										if ((v177 < 32u32)) {
											v149 = v177;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v165 = v79.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v166);
					v168 = (((v65 as u64)) as *const u64).read_unaligned();
					v169 = (((v165 as u64)) as *const u32).read_unaligned();
					v170 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v168, v169);
					v172 = (((v170.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v167, v172);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v144 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v185 = v79.wrapping_add(0u64);
						v186 = (((v185 as u64)) as *const u32).read_unaligned();
						v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v186);
						v189 = (((v187.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v191 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v195 = v189.wrapping_add(128u32.wrapping_mul(v191.wrapping_mul(8u32).wrapping_add(1u32)));
						if v113 {
							v203 = 0u32;
							'l27: loop {
								v205 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v205);
								v207 = 4u32.wrapping_mul(v203);
								v210 = v206.wrapping_add(((344u32.wrapping_add(v207) as u64)));
								v211 = (((v185 as u64)) as *const u32).read_unaligned();
								v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v211);
								v216 = (((v212.wrapping_add(((v195.wrapping_add(v207) as u64))) as u64)) as *const u32).read_unaligned();
								(((v210 as u64)) as *mut u32).write_unaligned(v216);
								if v113 {
									v231 = v203.wrapping_add(1u32);
									if v113 {
										if ((v231 < 32u32)) {
											v203 = v231;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v219 = v79.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v220);
					v222 = (((v65 as u64)) as *const u64).read_unaligned();
					v223 = (((v219 as u64)) as *const u32).read_unaligned();
					v224 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v222, v223);
					v226 = (((v224.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v221, v226);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v198 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v239 = v79.wrapping_add(0u64);
						v240 = (((v239 as u64)) as *const u32).read_unaligned();
						v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v240);
						v243 = (((v241.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v245 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v249 = v243.wrapping_add(128u32.wrapping_mul(v245.wrapping_mul(8u32).wrapping_add(2u32)));
						if v113 {
							v257 = 0u32;
							'l40: loop {
								v259 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v260 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v259);
								v261 = 4u32.wrapping_mul(v257);
								v264 = v260.wrapping_add(((344u32.wrapping_add(v261) as u64)));
								v265 = (((v239 as u64)) as *const u32).read_unaligned();
								v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v265);
								v270 = (((v266.wrapping_add(((v249.wrapping_add(v261) as u64))) as u64)) as *const u32).read_unaligned();
								(((v264 as u64)) as *mut u32).write_unaligned(v270);
								if v113 {
									v285 = v257.wrapping_add(1u32);
									if v113 {
										if ((v285 < 32u32)) {
											v257 = v285;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v273 = v79.wrapping_add(16u64);
					v274 = (((v273 as u64)) as *const u32).read_unaligned();
					v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v274);
					v276 = (((v65 as u64)) as *const u64).read_unaligned();
					v277 = (((v273 as u64)) as *const u32).read_unaligned();
					v278 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v276, v277);
					v280 = (((v278.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v275, v280);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v252 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v252.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v293 = v79.wrapping_add(0u64);
						v294 = (((v293 as u64)) as *const u32).read_unaligned();
						v295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v294);
						v297 = (((v295.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v299 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v303 = v297.wrapping_add(128u32.wrapping_mul(v299.wrapping_mul(8u32).wrapping_add(3u32)));
						if v113 {
							v311 = 0u32;
							'l53: loop {
								v313 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v314 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v313);
								v315 = 4u32.wrapping_mul(v311);
								v318 = v314.wrapping_add(((344u32.wrapping_add(v315) as u64)));
								v319 = (((v293 as u64)) as *const u32).read_unaligned();
								v320 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v319);
								v324 = (((v320.wrapping_add(((v303.wrapping_add(v315) as u64))) as u64)) as *const u32).read_unaligned();
								(((v318 as u64)) as *mut u32).write_unaligned(v324);
								if v113 {
									v339 = v311.wrapping_add(1u32);
									if v113 {
										if ((v339 < 32u32)) {
											v311 = v339;
											continue 'l53;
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
					}
					v327 = v79.wrapping_add(20u64);
					v328 = (((v327 as u64)) as *const u32).read_unaligned();
					v329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v328);
					v330 = (((v65 as u64)) as *const u64).read_unaligned();
					v331 = (((v327 as u64)) as *const u32).read_unaligned();
					v332 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v330, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v329, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v306 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v306.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v79.wrapping_add(0u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v113 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v368 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v113 {
									v393 = v365.wrapping_add(1u32);
									if v113 {
										if ((v393 < 32u32)) {
											v365 = v393;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v79.wrapping_add(24u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v382);
					v384 = (((v65 as u64)) as *const u64).read_unaligned();
					v385 = (((v381 as u64)) as *const u32).read_unaligned();
					v386 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v384, v385);
					v388 = (((v386.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v383, v388);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v401 = v79.wrapping_add(0u64);
						v402 = (((v401 as u64)) as *const u32).read_unaligned();
						v403 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v402);
						v405 = (((v403.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v407 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v411 = v405.wrapping_add(128u32.wrapping_mul(v407.wrapping_mul(8u32).wrapping_add(5u32)));
						if v113 {
							v419 = 0u32;
							'l79: loop {
								v421 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v422 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v421);
								v423 = 4u32.wrapping_mul(v419);
								v426 = v422.wrapping_add(((344u32.wrapping_add(v423) as u64)));
								v427 = (((v401 as u64)) as *const u32).read_unaligned();
								v428 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v427);
								v432 = (((v428.wrapping_add(((v411.wrapping_add(v423) as u64))) as u64)) as *const u32).read_unaligned();
								(((v426 as u64)) as *mut u32).write_unaligned(v432);
								if v113 {
									v447 = v419.wrapping_add(1u32);
									if v113 {
										if ((v447 < 32u32)) {
											v419 = v447;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v435 = v79.wrapping_add(28u64);
					v436 = (((v435 as u64)) as *const u32).read_unaligned();
					v437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v436);
					v438 = (((v65 as u64)) as *const u64).read_unaligned();
					v439 = (((v435 as u64)) as *const u32).read_unaligned();
					v440 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v438, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v437, v442);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v414 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v414.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v455 = v79.wrapping_add(0u64);
						v456 = (((v455 as u64)) as *const u32).read_unaligned();
						v457 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v456);
						v459 = (((v457.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v461 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v465 = v459.wrapping_add(128u32.wrapping_mul(v461.wrapping_mul(8u32).wrapping_add(6u32)));
						if v113 {
							v473 = 0u32;
							'l92: loop {
								v475 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v476 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v475);
								v477 = 4u32.wrapping_mul(v473);
								v480 = v476.wrapping_add(((344u32.wrapping_add(v477) as u64)));
								v481 = (((v455 as u64)) as *const u32).read_unaligned();
								v482 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v481);
								v486 = (((v482.wrapping_add(((v465.wrapping_add(v477) as u64))) as u64)) as *const u32).read_unaligned();
								(((v480 as u64)) as *mut u32).write_unaligned(v486);
								if v113 {
									v501 = v473.wrapping_add(1u32);
									if v113 {
										if ((v501 < 32u32)) {
											v473 = v501;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v489 = v79.wrapping_add(32u64);
					v490 = (((v489 as u64)) as *const u32).read_unaligned();
					v491 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v490);
					v492 = (((v65 as u64)) as *const u64).read_unaligned();
					v493 = (((v489 as u64)) as *const u32).read_unaligned();
					v494 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v492, v493);
					v496 = (((v494.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v491, v496);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v468 = (((v124 as u64)) as *const u32).read_unaligned();
			if ((((v468.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v509 = v79.wrapping_add(0u64);
					v510 = (((v509 as u64)) as *const u32).read_unaligned();
					v511 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v510);
					v513 = (((v511.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v515 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v519 = v513.wrapping_add(128u32.wrapping_mul(v515.wrapping_mul(8u32).wrapping_add(7u32)));
					if v113 {
						v522 = 0u32;
						'l104: loop {
							v524 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v524);
							v526 = 4u32.wrapping_mul(v522);
							v529 = v525.wrapping_add(((344u32.wrapping_add(v526) as u64)));
							v530 = (((v509 as u64)) as *const u32).read_unaligned();
							v531 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v530);
							v535 = (((v531.wrapping_add(((v519.wrapping_add(v526) as u64))) as u64)) as *const u32).read_unaligned();
							(((v529 as u64)) as *mut u32).write_unaligned(v535);
							if v113 {
								v550 = v522.wrapping_add(1u32);
								if v113 {
									if ((v550 < 32u32)) {
										v522 = v550;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v538 = v79.wrapping_add(36u64);
				v539 = (((v538 as u64)) as *const u32).read_unaligned();
				v540 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v539);
				v541 = (((v65 as u64)) as *const u64).read_unaligned();
				v542 = (((v538 as u64)) as *const u32).read_unaligned();
				v543 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v541, v542);
				v545 = (((v543.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v540, v545);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


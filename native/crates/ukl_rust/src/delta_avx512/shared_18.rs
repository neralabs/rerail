//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35096d9cdc7aa250(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u64;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v181: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v182: R<1>;
	let mut v233: bool;
	let mut v199: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v235: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v282: R<1>;
	'b3: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v40 = fla((fp as u64).wrapping_add(10240), 280);
		v41 = fla((fp as u64).wrapping_add(50176), 280);
		v42 = (l64(a0)[first(&v6) & 15] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			i337f638fd39f0a44(cx, fp.wrapping_add(68608), v6, a0, splat64(a1 as u64), splat64(a4 as u64), splat64(a7 as u64), splat64(a6 as u64), splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v49 = fla((fp as u64).wrapping_add(87552), 280);
			cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(87552), &v6, 280);
			break 'b3;
		} else {
			iae0f54e8afd14029(cx, fp.wrapping_add(68608), v6, v42, a1, a4, a7, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = (fp as u64).wrapping_add(87552);
			cpy(at((fp as u64).wrapping_add(50176), iota(0), 280), [(v53 as u64); 16], &v6, 280);
			break 'b3;
		}
	}
	'b8: {
		v56 = fla((fp as u64).wrapping_add(59392), 4);
		v58 = fla((fp as u64).wrapping_add(19200), 4);
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(50176), &v6, 280);
		v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v64 = ceq_r(v63, splat(6u32 as u32));
		v67 = orr_r(v64, ceq_r(v63, splat(8u32 as u32)));
		v68 = and_r(v6, v67);
		v69 = any(&v68);
		if v69 {
			if ((a11 != 0u64)) {
				ib1f1fa0279392e81(cx, fp.wrapping_add(41984), v68, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v74, v75) = (v68, 1u32);
				break 'b8;
			} else {
				(v74, v75) = (v68, 1u32);
				break 'b8;
			}
		} else {
			(v74, v75) = (v20, v27);
			break 'b8;
		}
	}
	'b13: {
		v76 = bic_r(v6, v74);
		v77 = any(&v76);
		if v77 {
			'b14: {
				v82 = a7.wrapping_add(324u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				v87 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v83 as u32), a8), splat(0u32 as u32))));
				v90 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v76, v87), 1);
				v92 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v94 = add_r(splat(v92 as u32), mul_r(splat(4u32 as u32), v90));
				v97 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v94), 1);
				v98 = add_r(v97, splat(20u32 as u32));
				v101 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v98), 1);
				v103 = cne_r(v101, splat(0u32 as u32));
				v104 = and_r(v76, v103);
				v105 = any(&v104);
				if v105 {
					v110 = i2cc51a9367537dbb(cx, fp.wrapping_add(41984), v104, v40, a8, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v111 = bsl_r(v104, v110, splat(v75 as u32));
					v112 = orr_r(v74, v104);
					(v115, v116) = (v112, v111);
					break 'b14;
				} else {
					(v115, v116) = (v74, splat(v75 as u32));
					break 'b14;
				}
			}
			v117 = bic_r(v76, v115);
			v118 = any(&v117);
			if v118 {
				'b19: {
					v120 = (((v82 as u64)) as *const u32).read_unaligned();
					v124 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v120 as u32), a8), splat(1u32 as u32))));
					v127 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v117, v124), 1);
					v128 = fla((fp as u64).wrapping_add(28416), 176);
					v129 = fla((fp as u64).wrapping_add(34048), 176);
					v130 = (l64(a0)[first(&v117) & 15] as u64);
					v132 = eq64(a0, splat64(v130 as u64));
					v133 = bic_r(v117, v132);
					v134 = (l64(a2)[first(&v117) & 15] as u64);
					v136 = eq64(a2, splat64(v134 as u64));
					v137 = bic_r(v117, v136);
					v138 = orr_r(v133, v137);
					v139 = any(&v138);
					if v139 {
						if9bab77838a63c3a(cx, fp.wrapping_add(41984), v117, a0, a2, v127, splat64(a3 as u64), splat64(v39 as u64));
						v143 = fla((fp as u64).wrapping_add(59904), 176);
						cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(59904), &v117, 176);
						break 'b19;
					} else {
						i6e453eaa5d334f5a(cx, fp.wrapping_add(41984), v117, v130, v134, v127, a3, v39);
						v147 = fla((fp as u64).wrapping_add(59904), 176);
						cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(59904), &v117, 176);
						break 'b19;
					}
				}
				'b22: {
					cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(34048), &v117, 176);
					v157 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v127), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
					v158 = v157;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v118 {
								'b36: {
									if ((a10 == 3u32)) {
										v216 = i10a7b6812975b714(cx, fp.wrapping_add(41984), v117, splat64(a1 as u64), v128, v158, splat64(a7 as u64), a8, a9);
										v217 = lo::<1, 2>(v216);
										v219 = lo::<1, 2>(shr64(v216, (32u64 as u32) % 64));
										v220 = i39ae2c9c65ee00fd(cx, fp.wrapping_add(41984), v117, v128, v219, v217);
										(v229, v230, v231, v232) = (v117, v220, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v233 = any(&v229);
												if v233 {
													v238 = cne_r(v230, splat(4294967295u32 as u32));
													v239 = and_r(v229, v238);
													v240 = any(&v239);
													if v240 {
														v243 = i6526851963361b7e(cx, fp.wrapping_add(41984), v239, splat64(a1 as u64), v128, v158, splat64(a7 as u64), a8, a9, v230);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = bsl_r(v245, splat(if true { u32::MAX } else { 0 }), v231);
														v247 = orr_r(v232, v245);
														v248 = bic_r(v239, v247);
														v249 = bic_r(v248, v115);
														v250 = any(&v249);
														if v250 {
															v253 = i9887933027fd4ea8(cx, fp.wrapping_add(41984), v249, v128, v219, v217, v230);
															(v229, v230, v231, v232) = (v249, v253, v246, v247);
															continue 'l35;
														} else {
															v235 = v246;
															break 'b48;
														}
													} else {
														v235 = v231;
														break 'b48;
													}
												} else {
													v235 = v231;
													break 'b48;
												}
											}
											if v118 {
												v256 = and_r(v235, splat(1));
												v257 = add_r(a9, splat(12u32 as u32));
												v260 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v257), 1);
												v266 = cne_r(v256, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v260.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v267 = bic_r(v117, v266);
												v268 = bsl_r(v267, splat(0u32 as u32), splat(1u32 as u32));
												v227 = v268;
												break 'b36;
											} else {
												v227 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v222 = i76f6515c092a7384(cx, fp.wrapping_add(41984), v117, splat64(a1 as u64), v128, v158, splat64(a7 as u64), a8, a9);
										v223 = v222;
										v224 = bic_r(v117, v223);
										v225 = bsl_r(v224, splat(0u32 as u32), splat(1u32 as u32));
										v227 = v225;
										break 'b36;
									}
								}
								if v118 {
									'b58: {
										v271 = ceq_r(v227, splat(1u32 as u32));
										v274 = and_r(v271, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v275 = and_r(v117, v274);
										v276 = any(&v275);
										if v276 {
											ib1f1fa0279392e81(cx, fp.wrapping_add(41984), v275, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v282 = bsl_r(v117, v227, v116);
									v108 = v282;
									break 'b13;
								} else {
									v108 = v116;
									break 'b13;
								}
							} else {
								v108 = v116;
								break 'b13;
							}
						}
					}
				}
				v161 = add_r(a9, splat(24u32 as u32));
				v164 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v161), 1);
				v165 = i10a7b6812975b714(cx, fp.wrapping_add(41984), v117, splat64(a1 as u64), v128, v158, splat64(a7 as u64), a8, a9);
				v166 = lo::<1, 2>(v165);
				v168 = lo::<1, 2>(shr64(v165, (32u64 as u32) % 64));
				v169 = i39ae2c9c65ee00fd(cx, fp.wrapping_add(41984), v117, v128, v168, v166);
				(v176, v177, v178) = (v117, v169, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v179 = any(&v176);
						if v179 {
							v185 = cne_r(v177, splat(4294967295u32 as u32));
							v186 = and_r(v176, v185);
							v187 = any(&v186);
							if v187 {
								'b45: {
									v190 = i6526851963361b7e(cx, fp.wrapping_add(41984), v186, splat64(a1 as u64), v128, v158, splat64(a7 as u64), a8, a9, v177);
									v191 = v190;
									v192 = and_r(v186, v191);
									v193 = any(&v192);
									if v193 {
										'b51: {
											if ((a11 != 0u64)) {
												i14ef264c289251a0(cx, fp.wrapping_add(41984), v192, a7, a8, a11, add_r(splat(a12 as u32), v178), splat((1i64 as i32) as u32), v164, v177);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v208 = bsl_r(v192, add_r(v178, splat(1u32 as u32)), v178);
										v199 = v208;
										break 'b45;
									} else {
										v199 = v178;
										break 'b45;
									}
								}
								v200 = bic_r(v186, v115);
								v201 = any(&v200);
								if v201 {
									v210 = i9887933027fd4ea8(cx, fp.wrapping_add(41984), v200, v128, v168, v166, v177);
									(v176, v177, v178) = (v200, v210, v199);
									continue 'l25;
								} else {
									v181 = v199;
									break 'b34;
								}
							} else {
								v181 = v178;
								break 'b34;
							}
						} else {
							v181 = v178;
							break 'b34;
						}
					}
					v182 = bsl_r(v117, v181, v116);
					v108 = v182;
					break 'b13;
				}
			} else {
				v108 = v116;
				break 'b13;
			}
		} else {
			v108 = splat(v75 as u32);
			break 'b13;
		}
	}
	return v108;
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35190e43b90c9d01(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v113: bool;
	let mut v110: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: u32;
	'b3: {
		v0 = k;
		v177 = fla((fp as u64).wrapping_add(0), 4);
		v178 = (fp as u64).wrapping_add(0);
		v179 = a3.wrapping_sub(v178);
		v180 = add64(v177, splat64(v179 as u64));
		v20 = i4a4f2b298cd52bb8(cx, fp.wrapping_add(29696), v0, a0, a1, a2);
		{ let v = v20; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		sta_u32(a4, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32_o(add64(v24, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v30 = R(core::array::from_fn(|r| vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v31 = lda_u64(v23, v0);
		v34 = lda_u32_o(add64(v31, cat_w(a2, R([vdupq_n_u32(0); 1]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i794091d56c54b96e(cx, fp.wrapping_add(29696), v39, a0, a1, a2);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((fp as u64).wrapping_add(10752), 280);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v58 = add64(a0, splat64(200u64 as u64));
				v59 = lda_u64(v23, v49);
				v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
				v64 = fla((fp as u64).wrapping_add(19712), 280);
				v65 = (l64(a0)[first(&v49) & 15] as u64);
				v67 = eq64(a0, splat64(v65 as u64));
				v68 = bic_r(v49, v67);
				v69 = (l64(v53)[first(&v49) & 15] as u64);
				v71 = eq64(v53, splat64(v69 as u64));
				v72 = bic_r(v49, v71);
				v73 = orr_r(v68, v72);
				v74 = (l64(v55)[first(&v49) & 15] as u64);
				v76 = eq64(v55, splat64(v74 as u64));
				v77 = bic_r(v49, v76);
				v78 = orr_r(v73, v77);
				v79 = (l64(v57)[first(&v49) & 15] as u64);
				v81 = eq64(v57, splat64(v79 as u64));
				v82 = bic_r(v49, v81);
				v83 = orr_r(v78, v82);
				v84 = (l64(v58)[first(&v49) & 15] as u64);
				v86 = eq64(v58, splat64(v84 as u64));
				v87 = bic_r(v49, v86);
				v88 = orr_r(v83, v87);
				v89 = any(&v88);
				if v89 {
					i337f638fd39f0a44(cx, fp.wrapping_add(29696), v49, a0, v53, v55, v57, v58, v63, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v95 = fla((fp as u64).wrapping_add(48640), 280);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(48640), &v49, 280);
					break 'b9;
				} else {
					i8db6c908ce34ad40(cx, fp.wrapping_add(29696), v49, v65, v69, v74, v79, v84, v63, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v99 = fla((fp as u64).wrapping_add(48640), 280);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(48640), &v49, 280);
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19712), &v49, 280);
			(v104, v105, v106, v107) = (v49, 0u32, a2, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v108 = any(&v104);
					if v108 {
						'b16: {
							v113 = (v105 < 8u32);
							if v113 {
								v118 = bsl_r(v104, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v105 as u32) % 32) as i32))))), splat(0u32 as u32)), splat(if v113 { u32::MAX } else { 0 }));
								v121 = v118;
								break 'b16;
							} else {
								v121 = splat(if v113 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v122 = v121;
						v123 = and_r(v104, v122);
						v124 = any(&v123);
						if v124 {
							'b21: {
								v126 = lda_u64(v23, v123);
								v130 = lda_u32(add64(v126, cat_w(add_r(v106, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v123);
								v135 = bsl_r(v123, add_r(v106, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v130)))), v106);
								v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v105 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v139 = v138;
								v140 = bic_r(v123, v139);
								v141 = any(&v140);
								if v141 {
									v144 = i794091d56c54b96e(cx, fp.wrapping_add(29696), v140, a0, a1, v135);
									v145 = bsl_r(v140, v144, v138);
									v148 = v145;
									break 'b21;
								} else {
									v148 = v138;
									break 'b21;
								}
							}
							'b26: {
								v149 = v148;
								v150 = and_r(v123, v149);
								v151 = bic_r(v123, v150);
								v152 = bic_r(v151, v48);
								v153 = any(&v152);
								if v153 {
									v155 = lda_u32(a4, v152);
									sta_u32(a4, v152, add_r(v155, splat(1u32 as u32)));
									v158 = i4a4f2b298cd52bb8(cx, fp.wrapping_add(29696), v152, v52, a1, v135);
									v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
									v161 = clt_r(v158, v159);
									v162 = and_r(v152, v161);
									v163 = any(&v162);
									if v163 {
										{ let v = v158; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v162, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v171 = bsl_r(v162, v135, v107);
										v166 = v171;
										break 'b26;
									} else {
										v166 = v107;
										break 'b26;
									}
								} else {
									v166 = v107;
									break 'b26;
								}
							}
							v167 = bic_r(v123, v48);
							v168 = any(&v167);
							if v168 {
								v174 = v105.wrapping_add(1u32);
								(v104, v105, v106, v107) = (v167, v174, v135, v166);
								continue 'l10;
							} else {
								v110 = v166;
								break 'b15;
							}
						} else {
							v110 = v107;
							break 'b15;
						}
					} else {
						v110 = v107;
						break 'b15;
					}
				}
				v111 = bsl_r(v49, v110, splat(4294967295u32 as u32));
				v92 = v111;
				break 'b8;
			}
		} else {
			v92 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v92;
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3540c816a06f3154(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v59: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((fp as u64).wrapping_add(1792), 4);
		v59 = (fp as u64).wrapping_add(1792);
		v15 = i8d8b772e852ad530(cx, fp.wrapping_add(3072), v0, a0, a5, v59, a6);
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u64(add64(a0, splat64(176u64 as u64)), v19);
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			iec742e59b75f5cc1(cx, fp.wrapping_add(3072), v19, a1, 1u32, v23, v24, v25, splat64(v26 as u64), a4, v27);
			v29 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v31 = lda_u64(add64(a0, splat64(184u64 as u64)), v19);
			v33 = ic46bd31e1138b8d0(cx, fp.wrapping_add(3072), v19, a0, a1, a2, a3, a5, v29, eq64(a4, v31), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = iaaf13424f91ee388(cx, fp.wrapping_add(3072), v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i48cacf554cef1faa(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3587a0eec0778429(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v141: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v245: bool;
	let mut v169: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v273: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v196: bool;
	let mut v287: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v289: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v305: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v314: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v324: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v344: bool;
	let mut v420: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v359: R<1>;
	let mut v367: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v396: R<1>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	'b5: {
		v9 = k;
		v35 = (l64(a0)[first(&v9) & 15] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v9, v37);
		v39 = (l64(a1)[first(&v9) & 15] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v9, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			v46 = add64(a0, splat64(352u64 as u64));
			v47 = lda_u32(v46, v9);
			v49 = ceq_r(v47, splat(4294967295u32 as u32));
			v50 = and_r(v9, v49);
			v51 = bic_r(v9, v50);
			v52 = any(&v51);
			if v52 {
				v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v51);
				(v62, v63) = (v51, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v64 = any(&v62);
						if v64 {
							'b12: {
								v88 = clt_r(v63, v59);
								v89 = v88;
								v90 = and_r(v62, v89);
								v92 = lda_u32(add64(a1, splat64(56u64 as u64)), v90);
								v94 = and_r(v88, clt_r(v63, v92));
								v95 = v94;
								v96 = and_r(v62, v95);
								v97 = any(&v96);
								if v97 {
									v101 = lda_u64(add64(a1, splat64(24u64 as u64)), v96);
									v104 = lda_u8(add64(v101, cat_w(v63, R([vdupq_n_u32(0); 1]))), v96);
									v105 = v104;
									v107 = lda_u64(add64(a0, splat64(280u64 as u64)), v96);
									v114 = bsl_r(v96, ceq_r(v105, and_r((lo::<1, 2>(shrv64(v107, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v63), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v94);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v94;
									break 'b12;
								}
							}
							v118 = v117;
							v119 = and_r(v62, v118);
							v120 = any(&v119);
							if v120 {
								v123 = bsl_r(v119, add_r(v63, splat(1u32 as u32)), v63);
								v124 = bic_r(v119, v50);
								(v62, v63) = (v124, v123);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v66 = ceq_r(v63, v59);
						v67 = v66;
						v68 = and_r(v51, v67);
						v70 = lda_u32(add64(a1, splat64(56u64 as u64)), v68);
						v72 = and_r(v66, clt_r(v59, v70));
						v73 = v72;
						v74 = and_r(v51, v73);
						v76 = lda_u64(add64(a1, splat64(24u64 as u64)), v74);
						v79 = lda_u8_o(add64(v76, cat_w(v59, R([vdupq_n_u32(0); 1]))), v74);
						v80 = v79;
						v81 = lda_u32(v46, v74);
						v84 = and_r(v72, ceq_r(v80, v81));
						v85 = and_r(v51, v84);
						v86 = any(&v85);
						if v86 {
							v128 = lda_u32(add64(a1, splat64(44u64 as u64)), v85);
							v129 = add64(a1, splat64(48u64 as u64));
							v130 = lda_u32(v129, v85);
							(v138, v139, v140) = (v85, v128, v130);
							'l17: loop {
								'b25: {
									v141 = any(&v138);
									if v141 {
										v148 = clt_r(v139, v140);
										v149 = and_r(v138, v148);
										v150 = any(&v149);
										if v150 {
											v154 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v140).0[r], vdupq_n_s32(-1))));
											v155 = id96fdf93cee7f9ce(cx, fp.wrapping_add(5632), v149, a0, a1, v154, v59);
											v157 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v155.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v158 = and_r(v149, v157);
											v159 = bic_r(v149, v157);
											v161 = bsl_r(v158, add_r(v154, splat(1u32 as u32)), v139);
											v162 = bsl_r(v159, v154, v140);
											v163 = bic_r(v149, v50);
											(v138, v139, v140) = (v163, v161, v162);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v143 = bic_r(v85, v50);
								v144 = lda_u32(v129, v143);
								v145 = bsl_r(v143, v144, v140);
								(v166, v167, v168) = (v143, v139, v145);
								'l27: loop {
									'b37: {
										v169 = any(&v166);
										if v169 {
											v175 = clt_r(v167, v168);
											v176 = and_r(v166, v175);
											v177 = any(&v176);
											if v177 {
												v181 = R(core::array::from_fn(|r| vshlq_u32(add_r(v167, v168).0[r], vdupq_n_s32(-1))));
												v182 = id96fdf93cee7f9ce(cx, fp.wrapping_add(5632), v176, a0, a1, v181, v59);
												v184 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v185 = and_r(v176, v184);
												v186 = bic_r(v176, v184);
												v188 = bsl_r(v185, add_r(v181, splat(1u32 as u32)), v167);
												v189 = bsl_r(v186, v181, v168);
												v190 = bic_r(v176, v50);
												(v166, v167, v168) = (v190, v188, v189);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v171 = bsl_r(v143, v139, v167);
									v172 = bsl_r(v143, v167, v168);
									(v193, v194, v195) = (v143, v171, v172);
									'l40: loop {
										'b48: {
											v196 = any(&v193);
											if v196 {
												v210 = clt_r(v194, v195);
												v211 = and_r(v193, v210);
												v212 = any(&v211);
												if v212 {
													v216 = R(core::array::from_fn(|r| vshlq_u32(add_r(v194, v195).0[r], vdupq_n_s32(-1))));
													v217 = lda_u32(v46, v211);
													v218 = i48914bcf376cec16(cx, fp.wrapping_add(5632), v211, a1, v216, v217);
													v220 = lda_u64(add64(a0, splat64(360u64 as u64)), v211);
													v222 = lt64s(v218, v220);
													v223 = and_r(v211, v222);
													v224 = bic_r(v211, v222);
													v226 = bsl_r(v223, add_r(v216, splat(1u32 as u32)), v194);
													v227 = bsl_r(v224, v216, v195);
													v228 = bic_r(v211, v50);
													(v193, v194, v195) = (v228, v226, v227);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v143, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v143, v59);
										sta_u32(add64(a0, splat64(328u64 as u64)), v143, v139);
										sta_u32(add64(a0, splat64(332u64 as u64)), v143, v194);
										v206 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v207 = orr_r(v50, v143);
										(v133, v134) = (v207, v206);
										break 'b18;
									}
								}
							}
						} else {
							(v133, v134) = (v50, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v135 = bic_r(v51, v133);
					v136 = any(&v135);
					if v136 {
						v232 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v135), R([vdupq_n_u32(0); 1]));
						v233 = v232;
						v234 = bic_r(v135, v233);
						v235 = lda_u64(a1, v234);
						v237 = lda_u32_o(add64(v235, splat64(36u64 as u64)), v234);
						v238 = bsl_r(v234, v237, splat(0u32 as u32));
						(v241, v242, v243, v244) = (v135, 0u32, v133, v134);
						'l26: loop {
							'b34: {
								v245 = any(&v241);
								if v245 {
									v253 = clt_r(splat(v242 as u32), v238);
									v254 = and_r(v241, v253);
									v255 = any(&v254);
									if v255 {
										'b41: {
											v258 = ia753f02077f7267c(cx, fp.wrapping_add(5632), v254, a1, v242);
											v260 = lda_u32(add64(v258, splat64(4u64 as u64)), v254);
											v261 = ceq_r(v260, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v254, v262);
											v265 = lda_u32(add64(v258, splat64(0u64 as u64)), v263);
											v267 = and_r(v261, cgt_r(v265, v59));
											v268 = v267;
											v269 = and_r(v254, v268);
											v270 = any(&v269);
											if v270 {
												v273 = add64(v258, splat64(8u64 as u64));
												v277 = lda_u16(add64(v273, cat_w(mul_r(splat(2u32 as u32), v59), R([vdupq_n_u32(0); 1]))), v269);
												v278 = v277;
												v279 = lda_u32(v46, v269);
												v281 = bsl_r(v269, ceq_r(v278, v279), v267);
												(v284, v285, v286) = (v254, 0u32, v281);
												break 'b41;
											} else {
												(v284, v285, v286) = (v254, 0u32, v267);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v287 = any(&v284);
												if v287 {
													v300 = and_r(clt_r(splat(v285 as u32), v59), v286);
													v301 = and_r(v284, v300);
													v302 = any(&v301);
													if v302 {
														v305 = add64(v258, splat64(8u64 as u64));
														v309 = lda_u16(add64(v305, splat64(((2u32.wrapping_mul(v285) as u64)) as u64)), v301);
														v310 = v309;
														v312 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
														v314 = (4u32.wrapping_mul(v285) as u64);
														v319 = bsl_r(v301, ceq_r(v310, and_r((lo::<1, 2>(shr64(v312, (v314 as u32) % 64))), splat(15u32 as u32))), v286);
														v320 = bic_r(v301, v243);
														v321 = any(&v320);
														if v321 {
															v324 = v285.wrapping_add(1u32);
															(v284, v285, v286) = (v320, v324, v319);
															continue 'l41;
														} else {
															v289 = v319;
															break 'b51;
														}
													} else {
														v289 = v286;
														break 'b51;
													}
												} else {
													v289 = v286;
													break 'b51;
												}
											}
											'b58: {
												v290 = bic_r(v254, v243);
												v292 = ceq_r(v289, R([vdupq_n_u32(0); 1]));
												v293 = and_r(v290, v292);
												v294 = bic_r(v290, v293);
												v295 = bic_r(v294, v243);
												v296 = any(&v295);
												if v296 {
													'b59: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v295, splat(4u32 as u32));
														v330 = cne_r(v59, splat(0u32 as u32));
														v331 = and_r(v295, v330);
														v332 = bic_r(v295, v330);
														v333 = any(&v331);
														if v333 {
															i4a8459761637c895(cx, fp.wrapping_add(5632), v331, a0, v258);
															break 'b59;
														} else {
															break 'b59;
														}
													}
													'b64: {
														v344 = any(&v332);
														if v344 {
															v346 = lda_u64(a1, v332);
															v347 = v258;
															v349 = sub64(v347, v346);
															v351 = lo::<1, 2>(({ let w0 = l64(v349); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
															v352 = add64(a0, splat64(340u64 as u64));
															v353 = add_r(v351, splat(40u32 as u32));
															v356 = cat_w(and_r(v353, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
															v359 = lda_u32(add64(v346, cat_w(v353, R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v352, v332, (lo::<1, 2>(add64(v356, mul64(sx64(v359), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v332, splat(0u32 as u32));
															v367 = add64(a0, splat64(332u64 as u64));
															v371 = lda_u32(add64(v346, cat_w(add_r(v353, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v367, v332, v371);
															break 'b64;
														} else {
															break 'b64;
														}
													}
													v376 = lda_u32(add64(a0, splat64(328u64 as u64)), v295);
													v377 = add64(a0, splat64(332u64 as u64));
													v378 = lda_u32(v377, v295);
													(v380, v381, v382) = (v295, v376, v378);
													'l65: loop {
														'b70: {
															v383 = any(&v380);
															if v383 {
																v390 = clt_r(v381, v382);
																v391 = and_r(v380, v390);
																v392 = any(&v391);
																if v392 {
																	v396 = R(core::array::from_fn(|r| vshlq_u32(add_r(v381, v382).0[r], vdupq_n_s32(-1))));
																	v398 = lda_u64(add64(a0, splat64(184u64 as u64)), v391);
																	v400 = lda_u32(add64(a0, splat64(340u64 as u64)), v391);
																	v405 = lda_u32(add64(v398, cat_w(add_r(v400, mul_r(splat(4u32 as u32), v396)), R([vdupq_n_u32(0); 1]))), v391);
																	v406 = lda_u32(v46, v391);
																	v407 = i48914bcf376cec16(cx, fp.wrapping_add(5632), v391, a1, v405, v406);
																	v409 = lda_u64(add64(a0, splat64(360u64 as u64)), v391);
																	v411 = lt64s(v407, v409);
																	v412 = and_r(v391, v411);
																	v413 = bic_r(v391, v411);
																	v415 = bsl_r(v412, add_r(v396, splat(1u32 as u32)), v381);
																	v416 = bsl_r(v413, v396, v382);
																	v417 = bic_r(v391, v243);
																	(v380, v381, v382) = (v417, v415, v416);
																	continue 'l65;
																} else {
																	break 'b70;
																}
															} else {
																break 'b70;
															}
														}
														sta_u32(v377, v295, v381);
														v386 = bsl_r(v295, splat(if true { u32::MAX } else { 0 }), v244);
														v387 = orr_r(v243, v295);
														(v336, v337) = (v387, v386);
														break 'b58;
													}
												} else {
													(v336, v337) = (v243, v244);
													break 'b58;
												}
											}
											v338 = bic_r(v254, v336);
											v339 = any(&v338);
											if v339 {
												v420 = v242.wrapping_add(1u32);
												(v241, v242, v243, v244) = (v338, v420, v336, v337);
												continue 'l26;
											} else {
												(v247, v248) = (v336, v337);
												break 'b34;
											}
										}
									} else {
										(v247, v248) = (v243, v244);
										break 'b34;
									}
								} else {
									(v247, v248) = (v243, v244);
									break 'b34;
								}
							}
							v249 = bic_r(v135, v247);
							v250 = bsl_r(v249, splat(if false { u32::MAX } else { 0 }), v248);
							v56 = v250;
							break 'b5;
						}
					} else {
						v56 = v134;
						break 'b5;
					}
				}
			} else {
				v56 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = i81f7979e1fcec014(cx, fp.wrapping_add(0), v9, v35, v39);
			v56 = splat(if v54 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v56;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i358ceca082217fc2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i1b05e6b88a41590e(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ica6ab8bd9023636d(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i1b05e6b88a41590e(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = ica6ab8bd9023636d(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = ice8362e82f90e8f6(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ice8362e82f90e8f6(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ie70e8496dbb276c8(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3599846889776303(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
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

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i359b985cbf317e5a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3605ef1166ac6c32(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3618b0345a45211f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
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
			v44 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3672ea096e0ad785(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i922f5364bad5fde4(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3699dccc1d213388(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v123: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v142: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v160: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v174: u32;
	let mut v200: u32;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v213: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u64;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v227: u32;
	let mut v253: u32;
	let mut v248: u32;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: u32;
	let mut v298: u32;
	let mut v280: u32;
	let mut v306: u32;
	let mut v301: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v319: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v328: u64;
	let mut v341: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	let mut v347: u32;
	let mut v351: u32;
	let mut v333: u32;
	let mut v359: u32;
	let mut v354: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v372: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v381: u64;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: u32;
	let mut v404: u32;
	let mut v386: u32;
	let mut v412: u32;
	let mut v407: u32;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v451: u32;
	let mut v453: u32;
	let mut v457: u32;
	let mut v439: u32;
	let mut v465: u32;
	let mut v460: u32;
	let mut v467: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v472: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v487: u64;
	let mut v500: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v504: u32;
	let mut v506: u32;
	let mut v510: u32;
	let mut v492: u32;
	let mut v513: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v520: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v535: u64;
	let mut v540: u32;
	v13 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (fp as u64).wrapping_add(7936);
	v69 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(20992), v13);
	v71 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	core::ptr::copy((v71 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v75 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v76 = if762121b01fc084b(cx, fp.wrapping_add(20992), v13, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = id2ad57e00e046617(cx, fp.wrapping_add(20992), v13, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v66) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v97 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(16u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v13, v117);
			v119 = bic_r(v13, v118);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v122 = v87.wrapping_add(16u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v129 = v84.wrapping_add(52u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v130);
							v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v135 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v139 = v133.wrapping_add(128u32.wrapping_mul(v135.wrapping_mul(8u32).wrapping_add(0u32)));
							if v120 {
								v147 = 0u32;
								'l15: loop {
									v149 = (((v84.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v150 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v149);
									v151 = 4u32.wrapping_mul(v147);
									v154 = v150.wrapping_add(((344u32.wrapping_add(v151) as u64)));
									v155 = (((v129 as u64)) as *const u32).read_unaligned();
									v156 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v155);
									v160 = (((v156.wrapping_add(((v139.wrapping_add(v151) as u64))) as u64)) as *const u32).read_unaligned();
									(((v154 as u64)) as *mut u32).write_unaligned(v160);
									if v120 {
										v174 = v147.wrapping_add(1u32);
										if v120 {
											if ((v174 < 32u32)) {
												v147 = v174;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v163 = v84.wrapping_add(20u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v164);
						v166 = (((v163 as u64)) as *const u32).read_unaligned();
						v167 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v166);
						v169 = (((v167.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v165, v169);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v142 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v142.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v182 = v84.wrapping_add(52u64);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v183);
							v186 = (((v184.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v188 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v192 = v186.wrapping_add(128u32.wrapping_mul(v188.wrapping_mul(8u32).wrapping_add(1u32)));
							if v120 {
								v200 = 0u32;
								'l26: loop {
									v202 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v202);
									v204 = 4u32.wrapping_mul(v200);
									v207 = v203.wrapping_add(((344u32.wrapping_add(v204) as u64)));
									v208 = (((v182 as u64)) as *const u32).read_unaligned();
									v209 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v208);
									v213 = (((v209.wrapping_add(((v192.wrapping_add(v204) as u64))) as u64)) as *const u32).read_unaligned();
									(((v207 as u64)) as *mut u32).write_unaligned(v213);
									if v120 {
										v227 = v200.wrapping_add(1u32);
										if v120 {
											if ((v227 < 32u32)) {
												v200 = v227;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v216 = v84.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v219);
						v222 = (((v220.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v218, v222);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v195 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v195.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v235 = v84.wrapping_add(52u64);
							v236 = (((v235 as u64)) as *const u32).read_unaligned();
							v237 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v236);
							v239 = (((v237.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v241 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v245 = v239.wrapping_add(128u32.wrapping_mul(v241.wrapping_mul(8u32).wrapping_add(2u32)));
							if v120 {
								v253 = 0u32;
								'l39: loop {
									v255 = (((v84.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v256 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v255);
									v257 = 4u32.wrapping_mul(v253);
									v260 = v256.wrapping_add(((344u32.wrapping_add(v257) as u64)));
									v261 = (((v235 as u64)) as *const u32).read_unaligned();
									v262 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v261);
									v266 = (((v262.wrapping_add(((v245.wrapping_add(v257) as u64))) as u64)) as *const u32).read_unaligned();
									(((v260 as u64)) as *mut u32).write_unaligned(v266);
									if v120 {
										v280 = v253.wrapping_add(1u32);
										if v120 {
											if ((v280 < 32u32)) {
												v253 = v280;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v269 = v84.wrapping_add(28u64);
						v270 = (((v269 as u64)) as *const u32).read_unaligned();
						v271 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v270);
						v272 = (((v269 as u64)) as *const u32).read_unaligned();
						v273 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v272);
						v275 = (((v273.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v271, v275);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v248 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v248.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v288 = v84.wrapping_add(52u64);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v290 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v289);
							v292 = (((v290.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v294 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v298 = v292.wrapping_add(128u32.wrapping_mul(v294.wrapping_mul(8u32).wrapping_add(3u32)));
							if v120 {
								v306 = 0u32;
								'l52: loop {
									v308 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v308);
									v310 = 4u32.wrapping_mul(v306);
									v313 = v309.wrapping_add(((344u32.wrapping_add(v310) as u64)));
									v314 = (((v288 as u64)) as *const u32).read_unaligned();
									v315 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v314);
									v319 = (((v315.wrapping_add(((v298.wrapping_add(v310) as u64))) as u64)) as *const u32).read_unaligned();
									(((v313 as u64)) as *mut u32).write_unaligned(v319);
									if v120 {
										v333 = v306.wrapping_add(1u32);
										if v120 {
											if ((v333 < 32u32)) {
												v306 = v333;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v322 = v84.wrapping_add(32u64);
						v323 = (((v322 as u64)) as *const u32).read_unaligned();
						v324 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v323);
						v325 = (((v322 as u64)) as *const u32).read_unaligned();
						v326 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v325);
						v328 = (((v326.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v324, v328);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v301 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v341 = v84.wrapping_add(52u64);
							v342 = (((v341 as u64)) as *const u32).read_unaligned();
							v343 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v342);
							v345 = (((v343.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v347 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v351 = v345.wrapping_add(128u32.wrapping_mul(v347.wrapping_mul(8u32).wrapping_add(4u32)));
							if v120 {
								v359 = 0u32;
								'l65: loop {
									v361 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v362 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v361);
									v363 = 4u32.wrapping_mul(v359);
									v366 = v362.wrapping_add(((344u32.wrapping_add(v363) as u64)));
									v367 = (((v341 as u64)) as *const u32).read_unaligned();
									v368 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v367);
									v372 = (((v368.wrapping_add(((v351.wrapping_add(v363) as u64))) as u64)) as *const u32).read_unaligned();
									(((v366 as u64)) as *mut u32).write_unaligned(v372);
									if v120 {
										v386 = v359.wrapping_add(1u32);
										if v120 {
											if ((v386 < 32u32)) {
												v359 = v386;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v375 = v84.wrapping_add(36u64);
						v376 = (((v375 as u64)) as *const u32).read_unaligned();
						v377 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v376);
						v378 = (((v375 as u64)) as *const u32).read_unaligned();
						v379 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v378);
						v381 = (((v379.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v377, v381);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v354 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v354.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v394 = v84.wrapping_add(52u64);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v395);
							v398 = (((v396.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v400 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v404 = v398.wrapping_add(128u32.wrapping_mul(v400.wrapping_mul(8u32).wrapping_add(5u32)));
							if v120 {
								v412 = 0u32;
								'l78: loop {
									v414 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v415 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v414);
									v416 = 4u32.wrapping_mul(v412);
									v419 = v415.wrapping_add(((344u32.wrapping_add(v416) as u64)));
									v420 = (((v394 as u64)) as *const u32).read_unaligned();
									v421 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v420);
									v425 = (((v421.wrapping_add(((v404.wrapping_add(v416) as u64))) as u64)) as *const u32).read_unaligned();
									(((v419 as u64)) as *mut u32).write_unaligned(v425);
									if v120 {
										v439 = v412.wrapping_add(1u32);
										if v120 {
											if ((v439 < 32u32)) {
												v412 = v439;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v428 = v84.wrapping_add(40u64);
						v429 = (((v428 as u64)) as *const u32).read_unaligned();
						v430 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v429);
						v431 = (((v428 as u64)) as *const u32).read_unaligned();
						v432 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v430, v434);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v407 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v407.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v447 = v84.wrapping_add(52u64);
							v448 = (((v447 as u64)) as *const u32).read_unaligned();
							v449 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v448);
							v451 = (((v449.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v453 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v457 = v451.wrapping_add(128u32.wrapping_mul(v453.wrapping_mul(8u32).wrapping_add(6u32)));
							if v120 {
								v465 = 0u32;
								'l91: loop {
									v467 = (((v84.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v468 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v467);
									v469 = 4u32.wrapping_mul(v465);
									v472 = v468.wrapping_add(((344u32.wrapping_add(v469) as u64)));
									v473 = (((v447 as u64)) as *const u32).read_unaligned();
									v474 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v473);
									v478 = (((v474.wrapping_add(((v457.wrapping_add(v469) as u64))) as u64)) as *const u32).read_unaligned();
									(((v472 as u64)) as *mut u32).write_unaligned(v478);
									if v120 {
										v492 = v465.wrapping_add(1u32);
										if v120 {
											if ((v492 < 32u32)) {
												v465 = v492;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v481 = v84.wrapping_add(44u64);
						v482 = (((v481 as u64)) as *const u32).read_unaligned();
						v483 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v482);
						v484 = (((v481 as u64)) as *const u32).read_unaligned();
						v485 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v484);
						v487 = (((v485.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v483, v487);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v460 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v460.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v500 = v84.wrapping_add(52u64);
						v501 = (((v500 as u64)) as *const u32).read_unaligned();
						v502 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v501);
						v504 = (((v502.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v506 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v510 = v504.wrapping_add(128u32.wrapping_mul(v506.wrapping_mul(8u32).wrapping_add(7u32)));
						if v120 {
							v513 = 0u32;
							'l103: loop {
								v515 = (((v84.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v516 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v515);
								v517 = 4u32.wrapping_mul(v513);
								v520 = v516.wrapping_add(((344u32.wrapping_add(v517) as u64)));
								v521 = (((v500 as u64)) as *const u32).read_unaligned();
								v522 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v521);
								v526 = (((v522.wrapping_add(((v510.wrapping_add(v517) as u64))) as u64)) as *const u32).read_unaligned();
								(((v520 as u64)) as *mut u32).write_unaligned(v526);
								if v120 {
									v540 = v513.wrapping_add(1u32);
									if v120 {
										if ((v540 < 32u32)) {
											v513 = v540;
											continue 'l103;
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
						} else {
							break 'b104;
						}
					}
					v529 = v84.wrapping_add(48u64);
					v530 = (((v529 as u64)) as *const u32).read_unaligned();
					v531 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v530);
					v532 = (((v529 as u64)) as *const u32).read_unaligned();
					v533 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v532);
					v535 = (((v533.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v531, v535);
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

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36ceefc8e60a7899(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v12: R<1>;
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
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: R<1>;
	v12 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(26112), v12);
	v68 = (fp as u64).wrapping_add(43008);
	core::ptr::copy((v68 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = if762121b01fc084b(cx, fp.wrapping_add(26112), v12, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = id2ad57e00e046617(cx, fp.wrapping_add(26112), v12, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v91 = v90.wrapping_add(360u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v12, v112);
			v114 = bic_r(v12, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v118 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v114, v65, v118);
					v121 = (((v79.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v114, v65, v121);
					v124 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v114, v65, v124);
					v127 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v128 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v114, v65, v127);
					v130 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v82 as u64)) as *const u32).read_unaligned();
					v132 = ibc3594eae077f997(cx, fp.wrapping_add(26112), v114, v125, v128, v119, v105, v131, v130);
					v133 = v119.wrapping_add(324u64);
					v134 = (((v133 as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v105), splat(3u32 as u32))));
					v140 = add64(splat64(v119 as u64), cat_w(v138, R([vdupq_n_u32(0); 1])));
					v141 = cne_r(v132, splat(4294967295u32 as u32));
					v143 = and_r(v141, cne_r(v132, splat(4294967294u32 as u32)));
					v145 = and_r(v143, cne_r(v132, splat(4294967293u32 as u32)));
					v148 = and_r(v145, cne_r(v132, splat(4294967292u32 as u32)));
					v149 = bic_r(v114, v148);
					stg_u32_o((0u64.wrapping_add((v119 as u64))) as *mut u8, v138, 1, v114, bsl_r(v149, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v153 = ceq_r(v132, splat(4294967294u32 as u32));
					v154 = and_r(v114, v153);
					v155 = bic_r(v114, v153);
					v156 = any(&v154);
					if v156 {
						v159 = (fp as u64).wrapping_add(21504);
						v161 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v154, v65, v161);
						v164 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v154, v65, v164);
						v166 = (fp as u64).wrapping_add(23296);
						i22c34b18c1947f56(cx, fp.wrapping_add(26112), v154, v79, v122, v162, 5u32, v130, 2u32, v165);
						v168 = (fp as u64).wrapping_add(29696);
						core::ptr::copy((v168 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v171 = v122.wrapping_add(480u64);
						v172 = (((v133 as u64)) as *const u32).read_unaligned();
						v176 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v172 as u32), v105), splat(1u32 as u32))));
						v179 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v154, v176), 1);
						v182 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)));
						v184 = add64(splat64(v171 as u64), cat_w(v182, R([vdupq_n_u32(0); 1])));
						v185 = icc49cb169ff1fb2b(cx, fp.wrapping_add(26112), v154, v65, v125, v128, v159, v119, v105);
						{ let a = at(0u64.wrapping_add((v171 as u64)), v182, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v185)))); let ys = [0; 16]; let b = bits(&v154); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v191 = any(&v155);
				if v191 {
					'b17: {
						v194 = ceq_r(v132, splat(4294967293u32 as u32));
						v195 = and_r(v155, v194);
						v196 = bic_r(v155, v194);
						v197 = any(&v195);
						if v197 {
							{ let a = [(v122.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v195); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v206 = any(&v196);
					if v206 {
						v209 = ceq_r(v132, splat(4294967292u32 as u32));
						v210 = and_r(v196, v209);
						v211 = any(&v210);
						if v211 {
							{ let a = [(v122.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v210); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							(((v91 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i371e22baf7d2de9c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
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
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v194: u32;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v325: u64;
	let mut v326: R<2>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<1>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v13, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v118) & 15] as u64);
							v217 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 1])))[first(&v118) & 15] as u64);
									v227 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v234);
											i4f1a9dd10109769c(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 3u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 1]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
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

/// `rx_out`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37817616066de849(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: bool;
	v3 = k;
	v12 = (l64(a0)[first(&v3) & 15] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v3, v14);
	v16 = any(&v15);
	if v16 {
		'b5: {
			v19 = ceq_r(a1, splat(92u32 as u32));
			v20 = and_r(v3, v19);
			v21 = bic_r(v3, v19);
			v22 = any(&v20);
			if v22 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v20, splat(1u32 as u32));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v30 = any(&v21);
		if v30 {
			'b10: {
				v33 = ceq_r(a1, splat(91u32 as u32));
				v34 = and_r(v21, v33);
				v35 = bic_r(v21, v33);
				v36 = any(&v34);
				if v36 {
					sta_u32(add64(a0, splat64(44u64 as u64)), v34, splat(1u32 as u32));
					sta_u32(add64(a0, splat64(40u64 as u64)), v34, splat(7u32 as u32));
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v45 = any(&v35);
			if v45 {
				'b15: {
					v48 = ceq_r(a1, splat(40u32 as u32));
					v49 = and_r(v35, v48);
					v50 = bic_r(v35, v48);
					v51 = any(&v49);
					if v51 {
						sta_u32(add64(a0, splat64(40u64 as u64)), v49, splat(2u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v58 = any(&v50);
				if v58 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v50, splat(0u32 as u32));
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
		i1e8f132a2e6de3fe(cx, fp.wrapping_add(0), v3, v12, a1);
		return ;
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37c35e2594783700(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}


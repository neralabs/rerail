//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `one_level`, called.
pub(super) unsafe extern "C" fn i6fd1dfaf56d6604d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v68: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v107: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v100: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v150: R<2>;
	let mut v157: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v182: bool;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v184: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v230: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v227: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v15 = false;
	v19 = 0i64;
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v32 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v33 = v32.wrapping_sub(1u32);
	v35 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), a2));
	v38 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v35), 1);
	v39 = add_r(a2, splat(1u32 as u32));
	v40 = if3a0f2f5a8609bd7(cx, fp.wrapping_add(34304), v3[0], v3[1], v21, v33);
	(v42, v43) = (v3, a2);
	'l1: loop {
		'b6: {
			v44 = any(&v42);
			if v44 {
				'b7: {
					v46 = cgt_r(v43, splat(0u32 as u32));
					v47 = v46;
					v48 = and_r(v42, v47);
					v49 = any(&v48);
					if v49 {
						v54 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), sub_r(v43, splat(1u32 as u32))));
						v57 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v48, v54), 1);
						v58 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v40 as u64); let c2: R<2> = splat(v33 as u32); i2d67dd73e3973cfa(cx, fp.wrapping_add(34304), v48[0], v48[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v57[0], v57[1], v38[0], v38[1]) };
						v59 = bsl_r(v48, v58, v46);
						v62 = v59;
						break 'b7;
					} else {
						v62 = v46;
						break 'b7;
					}
				}
				v63 = v62;
				v64 = and_r(v42, v63);
				v65 = any(&v64);
				if v65 {
					v68 = bsl_r(v64, sub_r(v43, splat(1u32 as u32)), v43);
					(v42, v43) = (v64, v68);
					continue 'l1;
				} else {
					(v71, v72, v73) = (v3, v39, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v71, v72, v73) = (v3, v39, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b15: {
						v77 = (((v22.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v78 = bsl_r(v71, splat(v77 as u32), v73);
						v79 = clt_r(v72, v78);
						v80 = v79;
						v81 = and_r(v71, v80);
						v82 = any(&v81);
						if v82 {
							v86 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v72));
							v89 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v81, v86), 1);
							v90 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v40 as u64); let c2: R<2> = splat(v33 as u32); i2d67dd73e3973cfa(cx, fp.wrapping_add(34304), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v89[0], v89[1], v38[0], v38[1]) };
							v91 = bsl_r(v81, v90, v79);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v79;
							break 'b15;
						}
					}
					v95 = v94;
					v96 = and_r(v71, v95);
					v97 = any(&v96);
					if v97 {
						v100 = bsl_r(v96, add_r(v72, splat(1u32 as u32)), v72);
						(v71, v72, v73) = (v96, v100, v78);
						continue 'l6;
					} else {
						(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v107 = any(&v103);
					if v107 {
						v115 = clt_r(v104, v72);
						v116 = and_r(v103, v115);
						v117 = any(&v116);
						if v117 {
							v120 = cne_r(v104, a2);
							v121 = v120;
							v122 = and_r(v116, v121);
							v124 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), v104));
							v127 = ld_u32(base_on(&v122, 0u64.wrapping_add((v22 as u64))), ix_on(v122, v124), 1);
							v130 = and_r(v120, ceq_r(v127, splat(1u32 as u32)));
							v131 = and_r(v116, v130);
							v132 = bsl_r(v131, splat(if false { u32::MAX } else { 0 }), v105);
							v133 = orr_r(v106, v131);
							v134 = bic_r(v116, v133);
							v135 = any(&v134);
							if v135 {
								v138 = add_r(v104, splat(1u32 as u32));
								(v103, v104, v105, v106) = (v134, v138, v132, v133);
								continue 'l14;
							} else {
								(v109, v110) = (v133, v132);
								break 'b22;
							}
						} else {
							(v109, v110) = (v106, v105);
							break 'b22;
						}
					} else {
						(v109, v110) = (v106, v105);
						break 'b22;
					}
				}
				'b28: {
					v111 = bic_r(v3, v109);
					v112 = any(&v111);
					if v112 {
						v141 = fla((fp as u64).wrapping_add(10240), 352);
						v142 = fla((fp as u64).wrapping_add(21504), 4);
						idd0bfde3acb0575a(cx, fp.wrapping_add(34304), v111[0], v111[1], a0, v28, v30, v38[0], v38[1], v40, v33);
						v144 = fla((fp as u64).wrapping_add(64000), 352);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(64000), &v111, 352);
						v147 = i92b26267cd749373(cx, fp.wrapping_add(34304), v111[0], v111[1], v141[0], v141[1], v141[2], v141[3]);
						(v152, v153, v154, v155, v156) = (v111, v147, splat64(v19 as u64), v109, v110);
						'l27: loop {
							'b33: {
								v157 = any(&v152);
								if v157 {
									v165 = cne_r(v153, splat(4294967295u32 as u32));
									v166 = and_r(v152, v165);
									v167 = any(&v166);
									if v167 {
										v170 = i4ae91675fdedd301(cx, fp.wrapping_add(44032), v166[0], v166[1], a0, v28, v153[0], v153[1]);
										v171 = fla((fp as u64).wrapping_add(40704), 80);
										i203b8aaa65fa6a26(cx, fp.wrapping_add(44032), v166[0], v166[1], a0, v170[0], v170[1]);
										v173 = fla((fp as u64).wrapping_add(52736), 80);
										cpyb((fp as u64).wrapping_add(40704), (fp as u64).wrapping_add(52736), &v166, 80);
										v175 = { let c0: R<2> = splat(v33 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(44032), v166[0], v166[1], v171[0], v171[1], v171[2], v171[3], v153[0], v153[1], c0[0], c0[1]) };
										v176 = bsl_w(v166, v175, v154);
										(v179, v180, v181) = (v166, v43, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v182 = any(&v179);
												if v182 {
													v194 = clt_r(v180, v72);
													v197 = and_r(v194, ceq_r(v181, R([vdupq_n_u32(0); 2])));
													v198 = and_r(v179, v197);
													v199 = any(&v198);
													if v199 {
														'b44: {
															v202 = mul_r(splat(4u32 as u32), v180);
															v203 = add_r(splat(v26 as u32), v202);
															v206 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v198, v203), 1);
															v207 = cne_r(v206, splat(1u32 as u32));
															v208 = v207;
															v209 = and_r(v198, v208);
															v210 = any(&v209);
															if v210 {
																v213 = add_r(splat(v24 as u32), v202);
																v216 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v209, v213), 1);
																v217 = i1fe44ec770163ef1(cx, fp.wrapping_add(34304), v209[0], v209[1], a0, v216[0], v216[1], v33);
																v219 = bsl_r(v209, eq64(v217, v176), v207);
																v222 = v219;
																break 'b44;
															} else {
																v222 = v207;
																break 'b44;
															}
														}
														v223 = bsl_r(v198, v222, v181);
														v224 = bic_r(v198, v155);
														v225 = any(&v224);
														if v225 {
															v227 = add_r(v180, splat(1u32 as u32));
															(v179, v180, v181) = (v224, v227, v223);
															continue 'l34;
														} else {
															v184 = v223;
															break 'b39;
														}
													} else {
														v184 = v181;
														break 'b39;
													}
												} else {
													v184 = v181;
													break 'b39;
												}
											}
											v185 = bic_r(v166, v155);
											v187 = ceq_r(v184, R([vdupq_n_u32(0); 2]));
											v188 = and_r(v185, v187);
											v189 = bsl_r(v188, splat(if false { u32::MAX } else { 0 }), v156);
											v190 = orr_r(v155, v188);
											v191 = bic_r(v166, v190);
											v192 = any(&v191);
											if v192 {
												v230 = i92b26267cd749373(cx, fp.wrapping_add(34304), v191[0], v191[1], v141[0], v141[1], v141[2], v141[3]);
												(v152, v153, v154, v155, v156) = (v191, v230, v176, v190, v189);
												continue 'l27;
											} else {
												(v159, v160) = (v190, v189);
												break 'b33;
											}
										}
									} else {
										(v159, v160) = (v155, v156);
										break 'b33;
									}
								} else {
									(v159, v160) = (v155, v156);
									break 'b33;
								}
							}
							v161 = bic_r(v111, v159);
							v162 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), v160);
							v150 = v162;
							break 'b28;
						}
					} else {
						v150 = v110;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `merge_encruns_inner`, called.
pub(super) unsafe extern "C" fn i70289b60f7c68e26(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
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
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(56320), v6[0], v6[1]);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56320), v6[0], v6[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56320), v6[0], v6[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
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
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (fp as u64).wrapping_add(19968);
				v102 = (fp as u64).wrapping_add(26624);
				i7da6701b559a7de3(cx, fp.wrapping_add(56320), v98[0], v98[1], v49, v63, v66, false);
				v104 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v104 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v98[0], v98[1], v49, v111);
				v113 = (fp as u64).wrapping_add(35328);
				i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56320), v98[0], v98[1], v112, v108);
				v115 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v98[0], v98[1], v49, v118);
				v120 = (fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v98[0], v98[1], v49, v122);
				v124 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (fp as u64).wrapping_add(40960);
				if646ffe564e7d69c(cx, fp.wrapping_add(56320), v98[0], v98[1], v123, v101, v128);
				v131 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (fp as u64).wrapping_add(44288);
				i402566d93651d4cf(cx, fp.wrapping_add(56320), v98[0], v98[1], v101, v109, v119, v120);
				v136 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i813fe213c81cc945(cx, fp.wrapping_add(56320), v98[0], v98[1], v134, v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe extern "C" fn i703169638b860bd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = i87d1d70fc91f41ac(cx, fp.wrapping_add(3072), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = { let c0: R<2> = splat(0u32 as u32); idb86b833c9d4c261(cx, fp.wrapping_add(3072), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v12[0], v12[1], c0[0], c0[1], 4u32) };
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = add_r(sub_r(a3, v13), splat(v18 as u32)); i90ff50761f9c1b3e(cx, fp.wrapping_add(3072), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v12[0], v12[1], c0[0], c0[1], 1u32, 2u32, c1[0], c1[1]) };
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `intern_hash_inner`, called.
pub(super) unsafe extern "C" fn i7092e01a8c69f5a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(36864), v7[0], v7[1]);
	v59 = (fp as u64).wrapping_add(53760);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(36864), v7[0], v7[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(36864), v7[0], v7[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 168);
					v109 = fla((fp as u64).wrapping_add(25344), 4);
					i7a4bca3a77f9c242(cx, fp.wrapping_add(36864), v105[0], v105[1], v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(49664), 168);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v105, 168);
					v114 = (fp as u64).wrapping_add(30720);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = ie1a04c412fb097b9(cx, fp.wrapping_add(36864), v105[0], v105[1], v56, v116);
					v118 = (fp as u64).wrapping_add(37120);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37128);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(37888);
					v127 = (fp as u64).wrapping_add(31232);
					core::ptr::copy((v118 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(31744), 56);
					v131 = fla((fp as u64).wrapping_add(33536), 56);
					i6111b1bc7ae61729(cx, fp.wrapping_add(36864), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3], v96[0], v96[1]);
					v133 = fla((fp as u64).wrapping_add(40448), 56);
					cpyb((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(40448), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(31744).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(33536).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(31744).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(33536).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = ic7369d3db24e2874(cx, fp.wrapping_add(36864), v148[0], v148[1], v130[0], v130[1], v130[2], v130[3]);
						v153 = ib52aff5fa80d35a8(cx, fp.wrapping_add(36864), v148[0], v148[1], v114, v130[0], v130[1], v130[2], v130[3], v152[0], v152[1], v152[2], v152[3]);
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = ic7369d3db24e2874(cx, fp.wrapping_add(36864), v166[0], v166[1], v138[0], v138[1], v138[2], v138[3]);
						v170 = ib52aff5fa80d35a8(cx, fp.wrapping_add(36864), v166[0], v166[1], v114, v138[0], v138[1], v138[2], v138[3], v169[0], v169[1], v169[2], v169[3]);
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = ie1a04c412fb097b9(cx, fp.wrapping_add(36864), v105[0], v105[1], v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words2(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `chains_count_items_inner`, called.
pub(super) unsafe extern "C" fn i70c17abbebd1920c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
				if ((v65 != 0u64)) {
					(((v65 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v73, v74, v75, v76) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v82 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v116 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v57, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v117 = bsl_r(v57, v116, v74);
								v118 = (words2(v117)[first(&v57) & 7] != 0);
								v120 = bsl_r(v57, splat(if ((!v118)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
								(v104, v105) = (v120, v117);
								break 'b18;
							} else {
								(v104, v105) = (splat(if v90 { u32::MAX } else { 0 }), v74);
								break 'b18;
							}
						}
						'b22: {
							v106 = v104;
							v107 = and_r(v57, v106);
							v108 = any(&v107);
							if v108 {
								v125 = v83.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v106);
							if v108 {
								v135 = a2.wrapping_add(((v73.wrapping_mul(v47) as u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v138 = ie2c6b9a1bf34344d(cx, fp.wrapping_add(28672), v107[0], v107[1], v136, v135);
								v139 = bsl_r(v107, splat(v138 as u32), v75);
								v140 = v138;
								v141 = bsl_r(v107, splat(v140 as u32), v76);
								(v144, v145) = (v141, v139);
								break 'b25;
							} else {
								(v144, v145) = (v76, v75);
								break 'b25;
							}
						}
						v146 = bsl_r(v131, splat(0u32 as u32), v144);
						v147 = (words2(v146)[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v83, v147);
						if v58 {
							v150 = v73.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									(v73, v74, v75, v76) = (v150, v105, v145, v146);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn i70deb56cdbebd844(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i9bbcb5db194e96f2(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `clif_tape_end`, called.
pub(super) unsafe extern "C" fn i70e0a48ce8e45566(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ifca20b26a4225d36(cx, fp.wrapping_add(1536), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i0143ed92b2c4d9a0(cx, fp.wrapping_add(1536), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `clif_f16_width`, called.
#[inline]
pub(super) unsafe extern "C" fn i714a28c407b99ab6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `consolidate_ranges_items`'s chunk of every lane.
pub(super) unsafe fn i715e7cd24b07a2e9(cx: Cx) {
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
	i5813ea793a174d20(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `k0_pass_count_items_inner`, called.
pub(super) unsafe extern "C" fn i7182edc081a53f6c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i4e06abac65b27099(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe extern "C" fn i71b77df53d5e168a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn i728e0eb191f338b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64_o(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32_o(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i9561afe9d339cb2e(cx, fp.wrapping_add(0), v0[0], v0[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
		return ;
	}
}

/// `ic_runs`, called.
#[inline]
pub(super) unsafe extern "C" fn i729336f92c7873b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn i72956fcfd1d38e18(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `extra_col`, called.
pub(super) unsafe extern "C" fn i72bd78d93b9165bb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v6);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v19, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v19, v35, v18);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v19, v17, v18);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v49, v47);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v6, a1, v5);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `layer_kills`, called.
pub(super) unsafe extern "C" fn i731d16205ff8ff59(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v12: i64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v42: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<2>;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v90: R<2>;
	'b4: {
		v3 = k;
		v12 = 0i64;
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v23 = i731f542ac0616b7e(cx, fp.wrapping_add(5120), v3[0], v3[1], a0, a1[0], a1[1], a1[2], a1[3]);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v32 = { let c0: R<2> = splat(5u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6656), v27[0], v27[1], v20, 0u32, v23[0], v23[1], c0[0], c0[1], 0u64) };
			v35 = add_r(splat(v31 as u32), (lo::<2, 4>(v32)));
			v36 = { let c0: R<2> = splat(3u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6656), v27[0], v27[1], v20, 0u32, v23[0], v23[1], c0[0], c0[1], 0u64) };
			v39 = add_r(v35, (lo::<2, 4>(v36)));
			(v44, v45, v46, v47) = (v27, v35, v39, splat64(v12 as u64));
			'l3: loop {
				'b9: {
					v48 = any(&v44);
					if v48 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b14: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								if ((v22 != 0u64)) {
									{ let b = bits(&v57); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v22 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v69 = { let c0: R<2> = splat(1u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6656), v57[0], v57[1], v18, 0u32, v62[0], v62[1], c0[0], c0[1], 0u64) };
							v71 = bsl_w(v57, v69, v47);
							v74 = clt_r((lo::<2, 4>(v71)), a2);
							v75 = and_r(v57, v74);
							v76 = bic_r(v57, v74);
							v78 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v45);
							v79 = bsl_r(v76, v62, v46);
							v80 = bic_r(v57, v26);
							(v44, v45, v46, v47) = (v80, v78, v79, v71);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v50 = clt_r(v45, v39);
					v51 = v50;
					v52 = and_r(v27, v51);
					v53 = any(&v52);
					if v53 {
						v82 = { let c0: R<2> = splat(1u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6656), v52[0], v52[1], v18, 0u32, v45[0], v45[1], c0[0], c0[1], 0u64) };
						v86 = bsl_r(v52, ceq_r((lo::<2, 4>(v82)), a2), v50);
						v89 = v86;
						break 'b15;
					} else {
						v89 = v50;
						break 'b15;
					}
				}
				v90 = bsl_r(v27, v89, splat(if false { u32::MAX } else { 0 }));
				v42 = v90;
				break 'b4;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v42;
}

/// `layer_part`, called.
pub(super) unsafe extern "C" fn i731f542ac0616b7e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = idba2a47d9283e500(cx, fp.wrapping_add(4608), v1[0], v1[1], v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = { let c0: R<2> = splat(0u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6144), v29[0], v29[1], v11, 0u32, v34[0], v34[1], c0[0], c0[1], 0u64) };
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = { let c0: R<2> = splat(0u32 as u32); i58cd278a9a552bbe(cx, fp.wrapping_add(6144), v24[0], v24[1], v11, 0u32, v17[0], v17[1], c0[0], c0[1], 0u64) };
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `clif_rows_width`, called.
pub(super) unsafe extern "C" fn i7363a7cb2ce4dfaf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `clif_rows_put`, called.
pub(super) unsafe extern "C" fn i739c82ed702232e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v52: R<2>;
	let mut v42: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	'b5: {
		v3 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = and_r(clt_r(a2, splat(v15 as u32)), splat(1));
		v28 = cne_r(and_r(and_r(v21, splat(((((a3 < v19)) as i32)) as u32)), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = id79f3b4f210c6b6d(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, a1, a2[0], a2[1], a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i41c10e635762a804(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, a1, a3);
				if ((((((v35 == 4u32)) as i32)) != (0i64 as i32))) {
					v44 = lo::<2, 4>(a4);
					v45 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					{ let c0: R<4> = cat_w(v44, R([vdupq_n_u32(0); 2])); ibf4d4eba4e05e1fa(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, v45[0], v45[1], v45[2], v45[3], c0[0], c0[1], c0[2], c0[3]) };
					v48 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
					v54 = v48;
					break 'b6;
				} else {
					{ let c0: R<4> = cat_w(v34, R([vdupq_n_u32(0); 2])); i1c5215ffc2074d3e(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], a4[2], a4[3]) };
					v52 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
					v54 = v52;
					break 'b6;
				}
			}
			v55 = bsl_r(v29, v54, splat(0u32 as u32));
			v41 = v55;
			break 'b5;
		} else {
			v41 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b9: {
		v42 = any(&v30);
		if v42 {
			v59 = i8c981f16b485b271(cx, fp.wrapping_add(6144), v30[0], v30[1], a0, ((a1.wrapping_add(16u32) as u64)), 1u32);
			v60 = bsl_r(v30, splat(0u32 as u32), v41);
			v63 = v60;
			break 'b9;
		} else {
			v63 = v41;
			break 'b9;
		}
	}
	return v63;
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn i741877c56ca3341d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `phase_parts`, called.
pub(super) unsafe extern "C" fn i746e90b0e015997c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v84: u64;
	let mut v63: R<4>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	v1 = k;
	v17 = fla((fp as u64).wrapping_add(13312), 4);
	i543bca6e5128b3d5(cx, fp.wrapping_add(16384), v1[0], v1[1], a1, a4[0], a4[1]);
	v19 = fla((fp as u64).wrapping_add(19456), 4);
	cpyw((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(19456), &v1, 24);
	v22 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v26 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v28 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v30 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v33 = fla((fp as u64).wrapping_add(14080), 4);
	zrow((fp as u64).wrapping_add(14080), &v1, 48);
	v35 = i432148b7fa26de5d(cx, fp.wrapping_add(16384), v1[0], v1[1], a0, a1, v22[0], v22[1]);
	{ let v: R<4> = v35; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v37 = fla((fp as u64).wrapping_add(14336), 4);
	v38 = i6161f98cd74db45a(cx, fp.wrapping_add(16384), v1[0], v1[1], a1, a2, v24[0], v24[1]);
	v39 = i6161f98cd74db45a(cx, fp.wrapping_add(16384), v1[0], v1[1], a1, a2, v22[0], v22[1]);
	{ let v: R<4> = sub64(v38, v39); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v43 = fla((fp as u64).wrapping_add(14592), 4);
	{ let v: R<4> = cat_w(v28, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v46 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<4> = cat_w(v30, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v49 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<4> = cat_w(v26, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v52 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<4> = cat_w(v32, R([vdupq_n_u32(0); 2])); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v56 = 0u32;
	'l1: loop {
		v58 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v61 = ((v56 as u64)).wrapping_mul(8u64);
		v84 = v61.wrapping_shl(5u64 as u32);
		v63 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v84 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v64 = v59.wrapping_add(40u32);
		v66 = i739c82ed702232e4(cx, fp.wrapping_add(18432), v1[0], v1[1], a3, v64, a4[0], a4[1], v56, v63[0], v63[1], v63[2], v63[3]);
		v67 = any(&v1);
		if v67 {
			v69 = v56.wrapping_add(1u32);
			if v67 {
				if ((v69 < 6u32)) {
					v56 = v69;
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

/// `ic_get`, called.
pub(super) unsafe extern "C" fn i74f47aa062c12d2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v17: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<4>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v471: R<4>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = if2266261b7333192(cx, fp.wrapping_add(4096), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3]);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<2, 4>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<2, 4>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
						v87 = shrv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 2]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = iee8076d2b723c679(cx, fp.wrapping_add(4096), v169[0], v169[1], a0[0], a0[1], a0[2], a0[3], v174[0], v174[1]);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = if2266261b7333192(cx, fp.wrapping_add(4096), v125[0], v125[1], a0[0], a0[1], a0[2], a0[3]);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 2]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<2, 4>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<2, 4>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v154 = shrv64(v148, and_r(lo::<2, 4>(cat_w(v144, R([vdupq_n_u32(0); 2]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 2]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = if2266261b7333192(cx, fp.wrapping_add(4096), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3]);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 2]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 2]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<2, 4>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<2, 4>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
										v228 = shrv64(v222, and_r(lo::<2, 4>(cat_w(v218, R([vdupq_n_u32(0); 2]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<2, 4>(v243)), R([vdupq_n_u32(0); 2])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v266[0], v266[1], a0[0], a0[1], a0[2], a0[3]);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<2, 4>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<2, 4>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64_o(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 2]))), v266);
									v307 = lda_u64_o(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v309 = shrv64(v303, and_r(lo::<2, 4>(cat_w(v299, R([vdupq_n_u32(0); 2]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 2]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<2, 4>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64_o(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 2]))), v266);
									v340 = lda_u64_o(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v342 = shrv64(v336, and_r(lo::<2, 4>(cat_w(v332, R([vdupq_n_u32(0); 2]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 2]))), splat(63)))), v328);
									v350 = lo::<2, 4>(and_r(v348, splat64(127u64 as u64)));
									v351 = if2266261b7333192(cx, fp.wrapping_add(4096), v266[0], v266[1], a0[0], a0[1], a0[2], a0[3]);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 2]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<2, 4>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<2, 4>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64_o(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 2]))), v266);
									v379 = lda_u64_o(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v381 = shrv64(v375, and_r(lo::<2, 4>(cat_w(v371, R([vdupq_n_u32(0); 2]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 2]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = if2266261b7333192(cx, fp.wrapping_add(4096), v398[0], v398[1], a0[0], a0[1], a0[2], a0[3]);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<2, 4>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<2, 4>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64_o(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 2]))), v398);
								v427 = lda_u64_o(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v429 = shrv64(v423, and_r(lo::<2, 4>(cat_w(v419, R([vdupq_n_u32(0); 2]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
								v436 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v398[0], v398[1], a0[0], a0[1], a0[2], a0[3]);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<2, 4>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<2, 4>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64_o(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 2]))), v398);
								v460 = lda_u64_o(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v462 = shrv64(v456, and_r(lo::<2, 4>(cat_w(v452, R([vdupq_n_u32(0); 2]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 2]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = if0d2b15ff25703d7(cx, fp.wrapping_add(0), v17[0], v17[1], v29, a1[0], a1[1]);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `wave_retract_clear_inner`, called.
pub(super) unsafe extern "C" fn i7571ff55c68f6a92(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v12: R<2>;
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
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v153: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v227: u32;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v264: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v274: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<2>;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v332: R<2>;
	let mut v338: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v392: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v398: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v12[0], v12[1]);
	v65 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v12[0], v12[1], a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v12[0], v12[1], v68);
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
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				'b12: {
					v114 = v79.wrapping_add(20u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v115.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v122 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v123 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v122);
						v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v126 = 320u32.wrapping_add(v125);
						v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
						v133 = v130;
						break 'b12;
					} else {
						v133 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v135 = clt_r(v102, splat(v133 as u32));
					v136 = and_r(v111, v135);
					v137 = any(&v136);
					if v137 {
						v139 = v76.wrapping_add(8u64);
						v140 = (((v139 as u64)) as *const u32).read_unaligned();
						v141 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v136[0], v136[1], v62, v140);
						v142 = (((v139 as u64)) as *const u32).read_unaligned();
						v143 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v136[0], v136[1], v62, v142);
						v145 = (((v143.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v147 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v147, 1, v136, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v153 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v159 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v159);
						v162 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v163 = 320u32.wrapping_add(v162);
						v165 = (((v160.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v167 = v163.wrapping_sub(v165).checked_div(4u32).unwrap_or(0);
						v170 = v167;
						break 'b18;
					} else {
						v170 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v172 = clt_r(v102, splat(v170 as u32));
					v173 = and_r(v111, v172);
					v174 = any(&v173);
					if v174 {
						v176 = v76.wrapping_add(12u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						v178 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v173[0], v173[1], v62, v177);
						v179 = (((v176 as u64)) as *const u32).read_unaligned();
						v180 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v173[0], v173[1], v62, v179);
						v182 = (((v180.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v184 = add_r(splat(v182 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v178 as u64))) as *mut u8, v184, 1, v173, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v190 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v190.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v196 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v197 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = 320u32.wrapping_add(v199);
						v202 = (((v197.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v204 = v200.wrapping_sub(v202).checked_div(4u32).unwrap_or(0);
						v207 = v204;
						break 'b24;
					} else {
						v207 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v209 = clt_r(v102, splat(v207 as u32));
					v210 = and_r(v111, v209);
					v211 = any(&v210);
					if v211 {
						v213 = v76.wrapping_add(16u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v210[0], v210[1], v62, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v210[0], v210[1], v62, v216);
						v219 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v221 = add_r(splat(v219 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v215 as u64))) as *mut u8, v221, 1, v210, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v227 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v227.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v233 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v234 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v233);
						v236 = (((v234.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v237 = 320u32.wrapping_add(v236);
						v239 = (((v234.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v241 = v237.wrapping_sub(v239).checked_div(4u32).unwrap_or(0);
						v244 = v241;
						break 'b30;
					} else {
						v244 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v246 = clt_r(v102, splat(v244 as u32));
					v247 = and_r(v111, v246);
					v248 = any(&v247);
					if v248 {
						v250 = v76.wrapping_add(20u64);
						v251 = (((v250 as u64)) as *const u32).read_unaligned();
						v252 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v247[0], v247[1], v62, v251);
						v253 = (((v250 as u64)) as *const u32).read_unaligned();
						v254 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v247[0], v247[1], v62, v253);
						v256 = (((v254.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v258 = add_r(splat(v256 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v252 as u64))) as *mut u8, v258, 1, v247, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v264 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v264.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v270 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v271 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v270);
						v273 = (((v271.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v274 = 320u32.wrapping_add(v273);
						v276 = (((v271.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v278 = v274.wrapping_sub(v276).checked_div(4u32).unwrap_or(0);
						v281 = v278;
						break 'b36;
					} else {
						v281 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v283 = clt_r(v102, splat(v281 as u32));
					v284 = and_r(v111, v283);
					v285 = any(&v284);
					if v285 {
						v287 = v76.wrapping_add(24u64);
						v288 = (((v287 as u64)) as *const u32).read_unaligned();
						v289 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v284[0], v284[1], v62, v288);
						v290 = (((v287 as u64)) as *const u32).read_unaligned();
						v291 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v284[0], v284[1], v62, v290);
						v293 = (((v291.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v289 as u64))) as *mut u8, v295, 1, v284, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v301 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v307 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v308 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v307);
						v310 = (((v308.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v311 = 320u32.wrapping_add(v310);
						v313 = (((v308.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v315 = v311.wrapping_sub(v313).checked_div(4u32).unwrap_or(0);
						v318 = v315;
						break 'b42;
					} else {
						v318 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v320 = clt_r(v102, splat(v318 as u32));
					v321 = and_r(v111, v320);
					v322 = any(&v321);
					if v322 {
						v324 = v76.wrapping_add(28u64);
						v325 = (((v324 as u64)) as *const u32).read_unaligned();
						v326 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v321[0], v321[1], v62, v325);
						v327 = (((v324 as u64)) as *const u32).read_unaligned();
						v328 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v321[0], v321[1], v62, v327);
						v330 = (((v328.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v332 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v326 as u64))) as *mut u8, v332, 1, v321, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v338 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v338.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v344 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v345 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v344);
						v347 = (((v345.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v348 = 320u32.wrapping_add(v347);
						v350 = (((v345.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v352 = v348.wrapping_sub(v350).checked_div(4u32).unwrap_or(0);
						v355 = v352;
						break 'b48;
					} else {
						v355 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v357 = clt_r(v102, splat(v355 as u32));
					v358 = and_r(v111, v357);
					v359 = any(&v358);
					if v359 {
						v361 = v76.wrapping_add(32u64);
						v362 = (((v361 as u64)) as *const u32).read_unaligned();
						v363 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v358[0], v358[1], v62, v362);
						v364 = (((v361 as u64)) as *const u32).read_unaligned();
						v365 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v358[0], v358[1], v62, v364);
						v367 = (((v365.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v363 as u64))) as *mut u8, v369, 1, v358, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v375 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v375.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v381 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v382 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v111[0], v111[1], v62, v381);
						v384 = (((v382.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v385 = 320u32.wrapping_add(v384);
						v387 = (((v382.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v389 = v385.wrapping_sub(v387).checked_div(4u32).unwrap_or(0);
						v392 = v389;
						break 'b54;
					} else {
						v392 = 0u32;
						break 'b54;
					}
				}
				v394 = clt_r(v102, splat(v392 as u32));
				v395 = and_r(v111, v394);
				v396 = any(&v395);
				if v396 {
					v398 = v76.wrapping_add(36u64);
					v399 = (((v398 as u64)) as *const u32).read_unaligned();
					v400 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v395[0], v395[1], v62, v399);
					v401 = (((v398 as u64)) as *const u32).read_unaligned();
					v402 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v395[0], v395[1], v62, v401);
					v404 = (((v402.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v406 = add_r(splat(v404 as u32), mul_r(splat(4u32 as u32), v102));
					stg_u32_o((0u64.wrapping_add((v400 as u64))) as *mut u8, v406, 1, v395, splat(0u32 as u32));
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


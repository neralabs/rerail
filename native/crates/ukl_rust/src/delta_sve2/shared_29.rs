//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i61735257f9085410(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v10: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v263: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v241: R<2>;
	let mut v274: u32;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(35840), v10);
	v61 = (fp as u64).wrapping_add(52736);
	core::ptr::copy((v61 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(35840), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(35840), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = if4d177b29973b08b(cx, fp.wrapping_add(35840), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35840);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = if4d177b29973b08b(cx, fp.wrapping_add(42496), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = if4d177b29973b08b(cx, fp.wrapping_add(35840), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 436u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = if537d84ca135c3d2(cx, fp.wrapping_add(35840), v10, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 176);
				v175 = fla((fp as u64).wrapping_add(28160), 4);
				i14e60b59df05d639(cx, fp.wrapping_add(35840), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(48128), 176);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(48128), &v10, 176);
				v180 = i17fb5f96b73f8571(cx, fp.wrapping_add(35840), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b36: {
							v195 = add_r(splat(v193 as u32), a30);
							v196 = clt_r(v195, splat(v180 as u32));
							v197 = v196;
							v198 = and_r(v10, v197);
							v199 = any(&v198);
							if v199 {
								'b37: {
									v203 = cne_r(v195, splat(0u32 as u32));
									v204 = v203;
									v205 = and_r(v198, v204);
									v206 = any(&v205);
									if v206 {
										v222 = add64(v174, splat64(8u64 as u64));
										v223 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v224 = add64(v174, splat64(40u64 as u64));
										v225 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v226 = i4a2aeb1c52f1062b(cx, fp.wrapping_add(36864), v205, v223, v224, v225, v195);
										v228 = bsl_r(v205, ceq_r(v226, splat(0u32 as u32)), v203);
										v231 = v228;
										break 'b37;
									} else {
										v231 = v203;
										break 'b37;
									}
								}
								'b43: {
									v232 = v231;
									v233 = and_r(v198, v232);
									v234 = any(&v233);
									if v234 {
										v236 = i08369f29905d1dbc(cx, fp.wrapping_add(36864), v233, v174, v195);
										v237 = bsl_r(v233, v236, v231);
										v240 = v237;
										break 'b43;
									} else {
										v240 = v231;
										break 'b43;
									}
								}
								v241 = bsl_r(v198, v240, v196);
								v209 = v241;
								break 'b36;
							} else {
								v209 = v196;
								break 'b36;
							}
						}
						'b42: {
							v210 = fla((fp as u64).wrapping_add(34816), 8);
							v211 = v209;
							v212 = bic_r(v10, v211);
							v213 = bsl_r(v212, splat(0u32 as u32), splat(1u32 as u32));
							v214 = fla((fp as u64).wrapping_add(35072), 4);
							i1f91447c56ef8ac8(cx, fp.wrapping_add(35840), v10, v213, a30, a31, a27);
							v216 = fla((fp as u64).wrapping_add(38912), 8);
							cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(38912), &v10, 8);
							v219 = and_r(v10, v211);
							v220 = any(&v219);
							if v220 {
								v243 = (((v144 as u64)) as *const u32).read_unaligned();
								v245 = v148.wrapping_add(36u32.wrapping_mul(v243));
								v246 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v251 = add_r(splat(v245 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v246)), splat(0u32 as u32))));
								{ let i = words2(v251); stj_u32(v219, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v255 = (((v144 as u64)) as *const u32).read_unaligned();
								v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
								v258 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v258)), splat(1u32 as u32))));
								{ let i = words2(v263); stj_u32(v219, v195, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b42;
							} else {
								break 'b42;
							}
						}
						v269 = fla((fp as u64).wrapping_add(34820), 8);
						v270 = ld_u32(((fp as u64).wrapping_add(34820)) as *const u8, iota(0), 8);
						v271 = add_r(v194, v270);
						v272 = any(&v10);
						if v272 {
							v274 = v193.wrapping_add(a31);
							if v272 {
								if ((v274 < v180)) {
									(v193, v194) = (v274, v271);
									continue 'l29;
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
		}
	}
}

/// `po_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i61a8bd6aeb2071b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: u64;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v348: u64;
	let mut v131: R<4>;
	let mut v339: u64;
	let mut v133: R<4>;
	let mut v342: u64;
	let mut v135: R<4>;
	let mut v345: u64;
	let mut v137: R<4>;
	let mut v350: u64;
	let mut v139: R<4>;
	let mut v341: u64;
	let mut v141: R<4>;
	let mut v344: u64;
	let mut v143: R<4>;
	let mut v347: u64;
	let mut v145: R<4>;
	let mut v340: u64;
	let mut v147: R<4>;
	let mut v343: u64;
	let mut v149: R<4>;
	let mut v346: u64;
	let mut v151: R<4>;
	let mut v349: u64;
	let mut v162: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v169: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v286: R<2>;
	let mut v287: u32;
	let mut v288: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v289: bool;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v291: R<2>;
	let mut v207: u32;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v292: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v208: bool;
	let mut v327: u32;
	let mut v330: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v335: R<2>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v269: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words2(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ldg_u32_o(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v86, 1, v83, splat(0u32 as u32));
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla((fp as u64).wrapping_add(10240), 64);
			v97 = fla((fp as u64).wrapping_add(12288), 64);
			v98 = (l64(a0)[first(&v93) & 7] as u64);
			v100 = eq64(a0, splat64(v98 as u64));
			v101 = bic_r(v93, v100);
			v102 = any(&v101);
			if v102 {
				i2bfdff6d49ad0403(cx, fp.wrapping_add(20480), v93, a0, splat64(a1 as u64), splat64(a3 as u64), splat64(a2 as u64), a5, v47);
				v106 = fla((fp as u64).wrapping_add(31232), 64);
				cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v93, 64);
				break 'b8;
			} else {
				i731724b39d7d864c(cx, fp.wrapping_add(20480), v93, v98, a1, a3, a2, a5, v47);
				v110 = fla((fp as u64).wrapping_add(31232), 64);
				cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v93, 64);
				break 'b8;
			}
		}
		'b11: {
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(12288), &v93, 64);
			v115 = ceq_r(v53, splat(4294967295u32 as u32));
			v116 = bic_r(v93, v115);
			v119 = bsl_w(v116, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v53, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v120 = add_r(v49, splat(420u32 as u32));
			v123 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v120), 1);
			v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
			v126 = eq64(v124, splat64(0u64 as u64));
			v127 = and_r(v93, v126);
			v128 = bsl_w(v127, splat64(1u64 as u64), v124);
			v129 = fla((fp as u64).wrapping_add(14848), 4);
			v348 = (fp as u64).wrapping_add(14848);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(15104), 4);
			v339 = (fp as u64).wrapping_add(15104);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(15360), 4);
			v342 = (fp as u64).wrapping_add(15360);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(15616), 4);
			v345 = (fp as u64).wrapping_add(15616);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(16128), 4);
			v350 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(16384), 4);
			v341 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v141 = fla((fp as u64).wrapping_add(16640), 4);
			v344 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v143 = fla((fp as u64).wrapping_add(16896), 4);
			v347 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v145 = fla((fp as u64).wrapping_add(17152), 4);
			v340 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v147 = fla((fp as u64).wrapping_add(17408), 4);
			v343 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(17664), 4);
			v346 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v151 = fla((fp as u64).wrapping_add(17920), 4);
			v349 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				ida8619cb529ddf36(cx, fp.wrapping_add(20480), v93, splat64(a2 as u64), v49, a6, a5);
				v162 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v157 = icac58565d640b77c(cx, fp.wrapping_add(20480), v93, a0, v96, v119, splat(0u32 as u32), v339, v340, splat64(a2 as u64), false, v341);
					v158 = v157;
					v159 = and_r(v93, v158);
					v160 = any(&v159);
					if v160 {
						v190 = icac58565d640b77c(cx, fp.wrapping_add(20480), v159, a0, v96, v119, splat(1u32 as u32), v342, v343, splat64(a2 as u64), false, v344);
						v191 = bsl_r(v159, v190, v157);
						v194 = v191;
						break 'b15;
					} else {
						v194 = v157;
						break 'b15;
					}
				}
				'b23: {
					v195 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
					v198 = orr_r(v195, ceq_r(v194, R([vdupq_n_u32(0); 2])));
					v199 = and_r(v93, v198);
					v200 = bic_r(v93, v198);
					v201 = any(&v199);
					if v201 {
						i32dc5d4a9bda4482(cx, fp.wrapping_add(20480), v199, a2, v49);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v199, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v199, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v207 = 3u32;
						break 'b23;
					} else {
						v207 = v32;
						break 'b23;
					}
				}
				v208 = any(&v200);
				if v208 {
					'b33: {
						v210 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r))));
						v211 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
						v212 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r))));
						v213 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
						v214 = clt_r(v210, v212);
						v215 = ceq_r(v210, v212);
						v219 = orr_r(v214, and_r(v215, lt64(v211, v213)));
						v220 = bic_r(v200, v219);
						v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
						v222 = and_r(v200, v219);
						v223 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
						v224 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
						v225 = bsl_w(v220, v224, v223);
						v226 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r))));
						v227 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r))));
						v228 = bsl_r(v220, v227, v226);
						v230 = bsl_r(v200, bsl_r(v220, splat(1u32 as u32), splat(2u32 as u32)), splat(v207 as u32));
						v231 = ceq_r(v69, splat(2u32 as u32));
						v232 = v231;
						v233 = bic_r(v200, v232);
						v234 = any(&v233);
						if v234 {
							v237 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v239 = ida1944dd57e9d62b(cx, fp.wrapping_add(20480), v233, shr64(v237, (16u64 as u32) % 64), v128);
							v241 = bsl_r(v233, ge64(v239, splat64(250u64 as u64)), v231);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v231;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v200, v245);
						v247 = any(&v246);
						if v247 {
							v251 = ic89f6ba2608bbce6(cx, fp.wrapping_add(20480), v246, a0, v96, v119, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v252 = bsl_r(v246, v251, v244);
							v255 = v252;
							break 'b36;
						} else {
							v255 = v244;
							break 'b36;
						}
					}
					'b39: {
						v256 = v255;
						v257 = and_r(v200, v256);
						v258 = any(&v257);
						if v258 {
							v260 = icac58565d640b77c(cx, fp.wrapping_add(20480), v257, a0, v96, v119, splat(2u32 as u32), v345, v346, splat64(a2 as u64), false, v347);
							v261 = bsl_r(v257, v260, v255);
							v264 = v261;
							break 'b39;
						} else {
							v264 = v255;
							break 'b39;
						}
					}
					'b42: {
						v265 = v264;
						v266 = and_r(v200, v265);
						v267 = any(&v266);
						if v267 {
							v269 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r))));
							v270 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v271 = clt_r(v269, v228);
							v272 = ceq_r(v269, v228);
							v276 = bsl_r(v266, orr_r(v271, and_r(v272, lt64(v270, v225))), v264);
							v279 = v276;
							break 'b42;
						} else {
							v279 = v264;
							break 'b42;
						}
					}
					v280 = v279;
					v281 = and_r(v200, v280);
					v282 = bsl_r(v281, splat(2u32 as u32), v221);
					v283 = bsl_r(v281, splat(5u32 as u32), v230);
					v284 = icac58565d640b77c(cx, fp.wrapping_add(20480), v200, a0, v96, v119, v282, v348, v349, splat64(a2 as u64), true, v350);
					v162 = v283;
					break 'b11;
				} else {
					v162 = splat(v207 as u32);
					break 'b11;
				}
			}
		}
		v163 = add_r(v49, splat(0u32 as u32));
		v165 = add64(splat64(a2 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
		v166 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v163, 1, v93, shr64(v166, (16u64 as u32) % 64));
		v169 = add_r(v49, splat(8u32 as u32));
		v171 = add64(splat64(a2 as u64), cat_w(v169, R([vdupq_n_u32(0); 2])));
		v172 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v169, 1, v93, shr64(v172, (16u64 as u32) % 64));
		v175 = add_r(v49, splat(16u32 as u32));
		v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v175); stj_u32(v93, v162, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v179 = add_r(v49, splat(20u32 as u32));
		v181 = add64(splat64(a2 as u64), cat_w(v179, R([vdupq_n_u32(0); 2])));
		v182 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r))));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v179, 1, v93, v182);
		v184 = add_r(v47, splat(44u32 as u32));
		v186 = add64(splat64(a1 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
		v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v184), 1);
		v188 = add_r(v47, splat(48u32 as u32));
		(v286, v287, v288) = (v93, 0u32, v188);
		'l14: loop {
			'b22: {
				v289 = any(&v286);
				if v289 {
					v304 = add_r(v47, splat(24u32 as u32));
					v307 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v286, v304), 1);
					v309 = clt_r(splat(v287 as u32), v307);
					v310 = and_r(v286, v309);
					v311 = any(&v310);
					if v311 {
						v314 = add_r(v288, splat(8u32 as u32));
						v317 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v310, v314), 1);
						v322 = bsl_r(v310, add_r(v288, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v317)))), v288);
						v323 = bic_r(v310, v92);
						v324 = any(&v323);
						if v324 {
							v327 = v287.wrapping_add(1u32);
							(v286, v287, v288) = (v323, v327, v322);
							continue 'l14;
						} else {
							v291 = v322;
							break 'b22;
						}
					} else {
						v291 = v288;
						break 'b22;
					}
				} else {
					v291 = v288;
					break 'b22;
				}
			}
			'b30: {
				v292 = add_r(v291, splat(12u32 as u32));
				v294 = add64(splat64(a1 as u64), cat_w(v292, R([vdupq_n_u32(0); 2])));
				v295 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v292), 1);
				v296 = and_r(v295, splat(16777216u32 as u32));
				v297 = add_r(v49, splat(24u32 as u32));
				v298 = i82d6c2c5def11e01(cx, fp.wrapping_add(20480), v93, a0, splat64(a1 as u64), v61, v65, v47, splat64(a2 as u64), v297, true);
				v300 = cne_r(v298, splat(0u32 as u32));
				v301 = and_r(v93, v300);
				v302 = any(&v301);
				if v302 {
					v330 = i82d6c2c5def11e01(cx, fp.wrapping_add(20480), v301, a0, splat64(a1 as u64), v61, v65, v47, splat64(a2 as u64), v297, false);
					{ let i = words2(v175); stj_u32(v301, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			{ let i = words2(v184); stj_u32(v93, v187, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v335 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v292), 1);
			{ let i = words2(v292); stj_u32(v93, orr_r(v335, v296), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `rel_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i61e78de255832a42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: bool) -> R<2> {
	let mut v4: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v94: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v113: R<2>;
	let mut v119: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i9db69c62d4c4c733(cx, fp.wrapping_add(4096), v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i12229ade444f0843(cx, fp.wrapping_add(4096), v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words2(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words2(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0967eea251c46f29(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i69dd83b011613682(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i9db69c62d4c4c733(cx, fp.wrapping_add(4096), v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words2(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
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
								v121 = add_r(a3, splat(216u32 as u32));
								i0967eea251c46f29(cx, fp.wrapping_add(4096), v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `probe_of_words`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i620447919ff3f8cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v41: R<4>;
	let mut v60: u32;
	'b3: {
		v0 = k;
		v10 = fla((fp as u64).wrapping_add(6656), 368);
		v11 = fla((fp as u64).wrapping_add(18432), 368);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i86b2e97bcd0a1571(cx, fp.wrapping_add(42496), v0, a0, a1);
			v19 = fla((fp as u64).wrapping_add(60416), 368);
			cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			i132e64be3254b9d7(cx, fp.wrapping_add(42496), v0, v12, a1);
			v23 = fla((fp as u64).wrapping_add(60416), 368);
			cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v0, 368);
	v28 = ld_u64(((fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v29 = fla((fp as u64).wrapping_add(6960), 368);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(6832), 368);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 368)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(6956), 368);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 368)) as *mut u8);
	(v36, v37, v38) = (v0, 0u32, v28);
	'l4: loop {
		'b9: {
			v39 = any(&v36);
			if v39 {
				v45 = clt_r(splat(v37 as u32), a4);
				v46 = and_r(v36, v45);
				v47 = any(&v46);
				if v47 {
					v50 = fla((fp as u64).wrapping_add(6936), 368);
					v51 = (v37 as u64);
					v55 = orr_r(v38, splat64(v51.wrapping_shl(((4u32.wrapping_mul(v37) as u64)) as u32) as u64));
					stj_u64(v46, v55, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 368)) as *mut u8);
					v57 = bsl_w(v46, v55, v38);
					if v47 {
						v60 = v37.wrapping_add(1u32);
						(v36, v37, v38) = (v46, v60, v57);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v41 = fla((fp as u64).wrapping_add(30720), 368);
		cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i624b1e9436a558de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i627408af4c431ea6(cx: Cx) {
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
	iaa0eba35ad0ca7f6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i629276bbbb8a3630(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i32 {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u64;
	let mut v24: i64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: i32;
	let mut v42: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: i32;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v80: bool;
	let mut v103: u32;
	let mut v67: u32;
	let mut v75: bool;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: bool;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v84: u32;
	let mut v97: i32;
	let mut v98: i32;
	let mut v99: R<2>;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v24 = ia441a663eb7900e7(cx, fp.wrapping_add(7680), v4, a1, a2, v23);
				v26 = id83468113ef9772d(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v22, ((v24 as u64)));
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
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
			v29 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v30 = id83468113ef9772d(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = (((v30 as u32)) & v36);
	(v50, v51, v52) = (v38, v10, v16);
	'l7: loop {
		'b14: {
			v56 = (if true { AtomicU32::from_ptr((v34.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v4);
				(v62, v63) = (v59, (0i64 as i32));
				break 'b14;
			} else {
				'b19: {
					if v20 {
						v80 = true;
						break 'b19;
					} else {
						v80 = v20;
						break 'b19;
					}
				}
				'b25: {
					if v80 {
						v67 = 0u32;
						'l24: loop {
							v69 = i2b0e86c58884f0fd(cx, fp.wrapping_add(7680), v4, v19, v56.wrapping_sub(1u32), v67);
							v70 = ia441a663eb7900e7(cx, fp.wrapping_add(7680), v4, a1, a2, v67);
							v71 = (v69 == v70);
							v72 = bic_r(v4, v51);
							v73 = any(&v72);
							if v73 {
								v84 = v67.wrapping_add(1u32);
								if v73 {
									'b34: {
										v87 = (v84 < v18);
										if v87 {
											v90 = if any(&v72) { v71 } else { v87 };
											v93 = v90;
											break 'b34;
										} else {
											v93 = v87;
											break 'b34;
										}
									}
									if v93 {
										v67 = v84;
										continue 'l24;
									} else {
										v75 = v71;
										break 'b25;
									}
								} else {
									v75 = v71;
									break 'b25;
								}
							} else {
								v75 = v71;
								break 'b25;
							}
						}
					} else {
						v75 = true;
						break 'b25;
					}
				}
				v76 = bic_r(v4, v51);
				if v75 {
					v97 = i8b7827c7e8b13de2(cx, fp.wrapping_add(7680), v76, v19, v50);
					v98 = if any(&v76) { v97 } else { v52 };
					v99 = orr_r(v51, v76);
					(v62, v63) = (v99, v98);
					break 'b14;
				} else {
					(v62, v63) = (v51, v52);
					break 'b14;
				}
			}
		}
		v64 = bic_r(v4, v62);
		v65 = any(&v64);
		if v65 {
			v103 = (v50.wrapping_add(1u32) & v36);
			if v65 {
				(v50, v51, v52) = (v103, v62, v63);
				continue 'l7;
			} else {
				return v63;
			}
		} else {
			return v63;
		}
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i62979e47e5a21a59(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = id1a1286ff603dfeb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i19efa8fdeccb2b45(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `po_free`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i62d59b3fe9cfe0fd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i76517e9d747aaec5(cx, fp.wrapping_add(10752), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(9984), 8);
					stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(9984)).wrapping_add(j as u64 * 8)) as *mut u8);
					v26 = ic3863ad712add64a(cx, fp.wrapping_add(10752), v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wv_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i62dd46784fee6197(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = id9c2061abe392fe3(cx, fp.wrapping_add(3584), v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = i99181a855574700e(cx, fp.wrapping_add(3584), v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i630c613cb4f913a0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v42: u32;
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
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i631131e0d3021c52(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v60: i32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: i64;
	let mut v93: bool;
	let mut v96: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v127: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: bool;
	let mut v146: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v106: u64;
	let mut v110: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: u32;
	let mut v175: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v114: R<2>;
	let mut v120: R<2>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v219: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v215: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v223: bool;
	let mut v301: u32;
	let mut v302: u32;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: i32;
	let mut v251: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v247: u64;
	let mut v257: u32;
	let mut v258: i64;
	let mut v260: i64;
	let mut v262: bool;
	let mut v265: bool;
	let mut v270: R<2>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v298: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v25 = 0u32;
	(v33, v34) = (v4, v25);
	'l1: loop {
		'b4: {
			v35 = a0.wrapping_add(320u64);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 3u32);
			if v37 {
				v69 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
				v70 = (v69 != 0u32);
				v73 = v70;
				break 'b4;
			} else {
				v73 = v37;
				break 'b4;
			}
		}
		'b8: {
			if v73 {
				(v39, v40) = (v33, v34);
				'l7: loop {
					'b13: {
						v41 = a0.wrapping_add(328u64);
						v42 = (((v41 as u64)) as *const u32).read_unaligned();
						v43 = v42.wrapping_sub(1u32);
						v44 = a0.wrapping_add(184u64);
						v46 = (((v44.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v47 = v46.wrapping_add(v43);
						v48 = (((v44 as u64)) as *const u64).read_unaligned();
						v50 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v56 = (((v48.wrapping_add(((v50.wrapping_add(((4u32.wrapping_mul(v43) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v41 as u64)) as *mut u32).write_unaligned(v56);
						v59 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v60 = i6bcecfb04f07675d(cx, fp.wrapping_add(1536), v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = ia441a663eb7900e7(cx, fp.wrapping_add(5120), v2, v83, v47, v89);
									v92 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
									v93 = (v90 >= v92);
									v96 = v93;
									break 'b21;
								} else {
									v96 = v87;
									break 'b21;
								}
							}
							if v96 {
								(v77, v78) = (v39, v40);
								break 'b13;
							} else {
								v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
								v103 = i81f1807d1be8b13a(cx, fp.wrapping_add(1536), v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v117 = orr_r(v39, v2);
									(v77, v78) = (v117, v47);
									break 'b13;
								} else {
									v110 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v110 != 0u64)) {
										{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v77, v78) = (v39, v40);
										break 'b13;
									} else {
										(v77, v78) = (v39, v40);
										break 'b13;
									}
								}
							}
						}
					}
					v79 = bic_r(v2, v77);
					v80 = any(&v79);
					if v80 {
						'b34: {
							v123 = (((v35 as u64)) as *const u32).read_unaligned();
							v124 = (v123 == 3u32);
							if v124 {
								v127 = (((v41 as u64)) as *const u32).read_unaligned();
								v129 = if any(&v79) { ((v127 != 0u32)) } else { v124 };
								v132 = v129;
								break 'b34;
							} else {
								v132 = v124;
								break 'b34;
							}
						}
						if v132 {
							(v39, v40) = (v77, v78);
							continue 'l7;
						} else {
							(v63, v64) = (v77, v78);
							break 'b8;
						}
					} else {
						(v63, v64) = (v77, v78);
						break 'b8;
					}
				}
			} else {
				(v63, v64) = (v33, v34);
				break 'b8;
			}
		}
		'b18: {
			v65 = bic_r(v2, v63);
			v66 = any(&v65);
			if v66 {
				'b24: {
					if v66 {
						v154 = a0.wrapping_add(328u64);
						v155 = (((v154 as u64)) as *const u32).read_unaligned();
						v156 = a0.wrapping_add(332u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						if ((v155 < v157)) {
							(v143, v144, v145) = (v65, v64, v63);
							'l31: loop {
								'b47: {
									v146 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
									if ((v146 == 1u32)) {
										v169 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
										v171 = (((base_on(&v143, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v172 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
										v173 = i184abddaef3631ac(cx, fp.wrapping_add(1536), v143, v169, 0u32, v171, v172);
										v178 = v173;
										break 'b47;
									} else {
										v175 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v175 == 4u32)) {
											v187 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
											v189 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v191 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v196 = (((base_on(&v143, (v189.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v178 = v196;
											break 'b47;
										} else {
											v198 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v198 == 5u32)) {
												v201 = a0.wrapping_add(184u64);
												v203 = (((base_on(&v143, (v201.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
												v205 = (((base_on(&v143, (v201.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
												v207 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = v205.wrapping_add(((v207 as u64)));
												v210 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v211 = ib50e698e647b39d4(cx, fp.wrapping_add(1536), v143, v209, v210);
												v213 = v203.wrapping_add(((v211 as u32)));
												v178 = v213;
												break 'b47;
											} else {
												v215 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v178 = v215;
												break 'b47;
											}
										}
									}
								}
								'b57: {
									v179 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
									if any(&v143) { (((v154 as u64)) as *mut u32).write_unaligned(v179.wrapping_add(1u32)); }
									v182 = a0.wrapping_add(184u64);
									v184 = (((base_on(&v143, (v182.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v178 < v184)) {
										(v163, v164) = (v145, v144);
										break 'b57;
									} else {
										v219 = (((base_on(&v143, (v182.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v178 >= v219)) {
											(v163, v164) = (v145, v144);
											break 'b57;
										} else {
											v223 = any(&v143);
											if v223 {
												'b70: {
													v225 = (((v35 as u64)) as *const u32).read_unaligned();
													if ((v225 == 0u32)) {
														v230 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v231 = i6bcecfb04f07675d(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v230);
														if ((v231 != (0i64 as i32))) {
															v235 = (((v156 as u64)) as *const u32).read_unaligned();
															(((v154 as u64)) as *mut u32).write_unaligned(v235);
															(v163, v164) = (v145, v144);
															break 'b57;
														} else {
															break 'b70;
														}
													} else {
														break 'b70;
													}
												}
												if v223 {
													'b75: {
														v241 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
														v242 = i6bcecfb04f07675d(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = ia441a663eb7900e7(cx, fp.wrapping_add(5120), v143, v251, v178, v257);
																	v260 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																	v262 = if any(&v143) { ((v258 >= v260)) } else { v255 };
																	v265 = v262;
																	break 'b80;
																} else {
																	v265 = v255;
																	break 'b80;
																}
															}
															if v265 {
																break 'b75;
															} else {
																if v223 {
																	v274 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
																	v276 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
																	v277 = i81f1807d1be8b13a(cx, fp.wrapping_add(1536), v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				break 'b91;
																			} else {
																				break 'b91;
																			}
																		}
																		v289 = if any(&v143) { v178 } else { v144 };
																		v290 = orr_r(v145, v143);
																		(v163, v164) = (v290, v289);
																		break 'b57;
																	} else {
																		if v223 {
																			v293 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v293 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			} else {
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			}
																		} else {
																			(v163, v164) = (v145, v144);
																			break 'b57;
																		}
																	}
																} else {
																	(v163, v164) = (v145, v144);
																	break 'b57;
																}
															}
														}
													}
													v247 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
													if ((v247 != 0u64)) {
														{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														(v163, v164) = (v145, v144);
														break 'b57;
													} else {
														(v163, v164) = (v145, v144);
														break 'b57;
													}
												} else {
													(v163, v164) = (v145, v144);
													break 'b57;
												}
											} else {
												(v163, v164) = (v145, v144);
												break 'b57;
											}
										}
									}
								}
								v165 = bic_r(v143, v163);
								v166 = any(&v165);
								if v166 {
									v301 = (((v154 as u64)) as *const u32).read_unaligned();
									v302 = (((v156 as u64)) as *const u32).read_unaligned();
									if ((v301 < v302)) {
										(v143, v144, v145) = (v165, v164, v163);
										continue 'l31;
									} else {
										(v149, v150) = (v163, v164);
										break 'b24;
									}
								} else {
									(v149, v150) = (v163, v164);
									break 'b24;
								}
							}
						} else {
							(v149, v150) = (v63, v64);
							break 'b24;
						}
					} else {
						(v149, v150) = (v63, v64);
						break 'b24;
					}
				}
				v151 = bic_r(v65, v149);
				v152 = any(&v151);
				if v152 {
					v308 = a0.wrapping_add(316u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					if ((v309 == 4294967295u32)) {
						v313 = if any(&v151) { 4294967295u32 } else { v150 };
						v314 = orr_r(v149, v151);
						(v138, v139) = (v314, v313);
						break 'b18;
					} else {
						if v152 {
							v317 = (((v308 as u64)) as *const u32).read_unaligned();
							i6374438c29c57cb0(cx, fp.wrapping_add(1536), v151, a0, v317);
							(v138, v139) = (v149, v150);
							break 'b18;
						} else {
							(v138, v139) = (v149, v150);
							break 'b18;
						}
					}
				} else {
					(v138, v139) = (v149, v150);
					break 'b18;
				}
			} else {
				(v138, v139) = (v63, v64);
				break 'b18;
			}
		}
		v140 = bic_r(v2, v138);
		v141 = any(&v140);
		if v141 {
			(v33, v34) = (v138, v139);
			continue 'l1;
		} else {
			return v139;
		}
	}
}

/// `po_rows`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63283418a7856f37(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v39: u64;
	let mut v8: R<4>;
	let mut v40: u64;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	'b5: {
		v1 = k;
		v7 = fla((fp as u64).wrapping_add(9216), 4);
		v39 = (fp as u64).wrapping_add(9216);
		v8 = fla((fp as u64).wrapping_add(9472), 4);
		v40 = (fp as u64).wrapping_add(9472);
		v9 = iadb5b535ca76e927(cx, fp.wrapping_add(10752), v1, a0, a1, splat(a2 as u32), v39, v40);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r))));
				v22 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(4 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i5bd277a9795e85a0(cx, fp.wrapping_add(10752), v26, a0, v23, 0u64, 0u32);
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6329945fc6b1094c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i632ebb94fd286dbf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i635d36c0e12c8fb5(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib72fabe3c0631188(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i635efe266b54b76e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	iad9e486a0ca9127d(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ieb18acef1b9e67bd(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = i1a5a4f341866adb9(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63613a44bf6c304f(cx: Cx) {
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
	ic087f906c3459a4d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}


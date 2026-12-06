//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95ed96cc6be16844(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v10: R<1>;
	let mut v42: u32;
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
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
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
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: u32;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	if62cd387a848791b(cx, fp.wrapping_add(35328), v10);
	v61 = (fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = if762121b01fc084b(cx, fp.wrapping_add(35328), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = id2ad57e00e046617(cx, fp.wrapping_add(35328), v10, v64);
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
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 15] as u32);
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
				v129 = ifb8ac3a607b61b54(cx, fp.wrapping_add(35328), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ifb8ac3a607b61b54(cx, fp.wrapping_add(41984), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb8ac3a607b61b54(cx, fp.wrapping_add(35328), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i26bf367cc1e72c2e(cx, fp.wrapping_add(35328), v10, v83, 2u32, ((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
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
				v174 = fla((fp as u64).wrapping_add(22528), 168);
				v175 = fla((fp as u64).wrapping_add(27904), 4);
				i99955ab3c6124c3c(cx, fp.wrapping_add(35328), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(47104), 168);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(47104), &v10, 168);
				v180 = idd21e929a1985e34(cx, fp.wrapping_add(35328), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194, v195, v196, v197, v198, v199) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v173 as u32), splat(v42 as u32), splat(v42 as u32));
					'l29: loop {
						'b34: {
							v200 = add_r(splat(v193 as u32), a30);
							v201 = clt_r(v200, splat(v180 as u32));
							v202 = v201;
							v203 = and_r(v10, v202);
							v204 = any(&v203);
							if v204 {
								v208 = i30fad87b2acca8af(cx, fp.wrapping_add(35328), v203, v174, v200);
								v209 = bsl_r(v203, v208, v201);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v201;
								break 'b34;
							}
						}
						'b37: {
							v213 = fla((fp as u64).wrapping_add(34304), 8);
							v214 = v212;
							v215 = and_r(v10, v214);
							v216 = bic_r(v10, v214);
							v218 = bsl_r(v216, splat(0u32 as u32), bsl_r(v215, splat(1u32 as u32), v194));
							v219 = fla((fp as u64).wrapping_add(34560), 4);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(35328), v10, v218, a30, a31, a27);
							v221 = fla((fp as u64).wrapping_add(38400), 8);
							cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(38400), &v10, 8);
							v224 = any(&v215);
							if v224 {
								v226 = bsl_r(v215, splat(v148 as u32), v195);
								v227 = (((v144 as u64)) as *const u32).read_unaligned();
								v228 = bsl_r(v215, splat(v227 as u32), v196);
								v230 = add_r(v226, mul_r(splat(32u32 as u32), v228));
								v231 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v236 = add_r(v230, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v231)), splat(0u32 as u32))));
								{ let i = words1(v236); stj_u32(v215, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v240 = bsl_r(v215, splat(v148 as u32), v198);
								v241 = (((v144 as u64)) as *const u32).read_unaligned();
								v242 = bsl_r(v215, splat(v241 as u32), v199);
								v244 = add_r(v240, mul_r(splat(32u32 as u32), v242));
								v245 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v250 = add_r(v244, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v245)), splat(1u32 as u32))));
								{ let i = words1(v250); stj_u32(v215, v200, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v256, v257, v258, v259) = (v226, v228, v240, v242);
								break 'b37;
							} else {
								(v256, v257, v258, v259) = (v195, v196, v198, v199);
								break 'b37;
							}
						}
						v260 = fla((fp as u64).wrapping_add(34308), 8);
						v261 = ld_u32(((fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
						v262 = add_r(v197, v261);
						v263 = any(&v10);
						if v263 {
							v265 = v193.wrapping_add(a31);
							if v263 {
								if ((v265 < v180)) {
									(v193, v194, v195, v196, v197, v198, v199) = (v265, v218, v256, v257, v262, v258, v259);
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

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i965049c8eaf379b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i1c86176e51c8829d(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96625400bcb5a3c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v16: R<1>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = ifb8ac3a607b61b54(cx, fp.wrapping_add(11264), v16, a0, a1);
	v38 = i328004bd387bf448(cx, fp.wrapping_add(11264), v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = i3908c18521772cab(cx, fp.wrapping_add(11264), v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = iebf145cb4b7e0191(cx, fp.wrapping_add(11264), v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96c8ac3ff7e97d8c(cx: Cx) {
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
	i571040461183ca94(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96fc0204ef51aeea(cx: Cx) {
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
	ica5ed231af585c10(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97231a75040b1feb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words1(v113)[first(&v53) & 15] != 0);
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
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v79, v139);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9785a5e85be0a537(cx: Cx) {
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
	ia9a65dc870995c5c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97a05ae28050972c(cx: Cx) {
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
	i69d8a642800c8a29(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e2ca1c63d33c93(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i7484259364bac758(cx, fp.wrapping_add(9728), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97f9429ff552949e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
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
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: u32;
	let mut v160: R<1>;
	let mut v162: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(24576), v10);
	v60 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = if762121b01fc084b(cx, fp.wrapping_add(24576), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = id2ad57e00e046617(cx, fp.wrapping_add(24576), v10, v63);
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
			v98 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v10, v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v10, v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (fp as u64).wrapping_add(21248);
			i5e8a8960bd849dd8(cx, fp.wrapping_add(24576), v10, v71, v98, v101, 8u32, v103, v105);
			v108 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v122, v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v122, v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v122, v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = i8187ef3f3309d673(cx, fp.wrapping_add(24576), v122, v127, v133, v130, v113, v134, 3u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v140, v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v140, v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v140, v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24576), v140, v57, v152);
					v154 = i6a75d5d65c41c281(cx, fp.wrapping_add(24576), v140, v57, v127, v146, v149, v151, v153, v95, v130, v113, v135, 3u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(805306368u32 as u32), v154));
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

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98390037db8898d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = ifb8ac3a607b61b54(cx, fp.wrapping_add(14848), v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98605a12620858a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v31 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v30);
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
			v53 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v54 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v53);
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
			v76 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v77 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v76);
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
			v99 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v100 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v99);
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
			v122 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v123 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v122);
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
			v145 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v146 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v145);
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
			v168 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v169 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v168);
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
			v191 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v192 = ifb8ac3a607b61b54(cx, fp.wrapping_add(10240), v10, a0, v191);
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

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i986af74e700dd554(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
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
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								iaebbcc477d1c5a94(cx, fp.wrapping_add(1536), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9872d8927f41a405(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 15] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 15] as u64);
					v48 = (words1(v31)[first(&v46) & 15] as u32);
					v49 = (words1(v19)[first(&v46) & 15] as u32);
					v50 = (words1(a2)[first(&v46) & 15] as u32);
					v51 = i7bc32eeab165f8c6(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = ie6a2d2bae01233a8(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98ace4c4858803e2(cx: Cx) {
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
	i93b8102fc76b0ba5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98db157c47d2c7ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i05dadbf160e6a729(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i0cf69463a078fed3(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ib0fcfc06380c6fcb(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98f6f6ec09956dbb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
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
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = ia39fe5d37faf260f(cx, fp.wrapping_add(10240), v34, a0, v40, add_r(v41, a2));
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v56 = add_r(v19, splat(1u32 as u32));
						(v18, v19, v20, v21) = (v28, v56, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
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

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98f7a2669996635e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v16 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v17 = cne_r(v16, splat(4294967295u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = R(core::array::from_fn(|r| vshlq_u32(v16.0[r], vdupq_n_s32(-3))));
		v22 = lda_u32_o(add64(a1, splat64(28u64 as u64)), v19);
		v25 = and_r(v17, ceq_r(v20, v22));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v16, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99016245a987a85f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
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

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i990bd9c1eff99cdd(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words1(v113)[first(&v53) & 15] != 0);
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
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v79, v139);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i990cf314dbf19d80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = ifb8ac3a607b61b54(cx, fp.wrapping_add(13824), v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = ifb8ac3a607b61b54(cx, fp.wrapping_add(13824), v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	iee4e534f2c307830(cx, fp.wrapping_add(13824), v8, a0, v30, v33, v55);
	v58 = (fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9931cb37c4b5a1eb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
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
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = ia00b8e7aed0082a6(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998046a8454ae5dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: i64;
	let mut v42: i64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: i64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v61: i64;
	let mut v70: u32;
	let mut v71: i64;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = if23d5847d1bfec9e(cx, fp.wrapping_add(13312), v0, a0, v20.wrapping_add(a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i8d7e9c46c71c9434(cx, fp.wrapping_add(13312), v0, a0, v24, a2);
				v45 = i23c95ed530201270(cx, fp.wrapping_add(13312), v0, v26, v24);
				v46 = if23d5847d1bfec9e(cx, fp.wrapping_add(13312), v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i8d7e9c46c71c9434(cx, fp.wrapping_add(13312), v0, a0, v24, a2);
					v51 = (v50 as i64);
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v61 = (((v28.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v24.wrapping_mul(v32).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v42 = v61;
						break 'b3;
					} else {
						v70 = (((v28.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(v32.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = (v70 as i64);
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99955ab3c6124c3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ifb8ac3a607b61b54(cx, fp.wrapping_add(17408), v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ifb8ac3a607b61b54(cx, fp.wrapping_add(17408), v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ifb8ac3a607b61b54(cx, fp.wrapping_add(17408), v0, a0, ((v54 as u32)));
	v57 = fla((fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, splat64(v56 as u64), |j| (((fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	ia6e256fd9cea0137(cx, fp.wrapping_add(30208), v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((fp as u64).wrapping_add(24576), 4);
	v74 = fla((fp as u64).wrapping_add(6400), 4);
	v76 = fla((fp as u64).wrapping_add(11776), 168);
	cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(19200), &v0, 168);
	return ;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99bbd56e7bfad39c(cx: Cx) {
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
	i26b2e3aa959db3ab(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99becdc0c03eee39(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a4c4e55725ac993(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v12 = add64(a0, splat64(176u64 as u64));
		v13 = lda_u64(v12, v2);
		v15 = eq64(v13, splat64(0u64 as u64));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v15);
		if ((a1 == 0u32)) {
			v21 = lda_u64(add64(a0, splat64(264u64 as u64)), v16);
			v26 = v21;
			break 'b3;
		} else {
			v24 = lda_u64(add64(a0, splat64(272u64 as u64)), v16);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v27 = any(&v17);
		if v27 {
			v29 = lda_u64(v12, v17);
			v31 = lda_u32(add64(a0, splat64(296u64 as u64)), v17);
			v33 = lda_u64(add64(a0, splat64(288u64 as u64)), v17);
			v35 = (4u32.wrapping_mul(a1) as u64);
			v39 = ibf86343aaae0c354(cx, fp.wrapping_add(1024), v17, v29, v31, and_r((lo::<1, 2>(shr64(v33, (v35 as u32) % 64))), splat(15u32 as u32)));
			v40 = bsl_w(v17, v39, v26);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v26;
			break 'b6;
		}
	}
	return v43;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a619acd58dcd08c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v43: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v86: bool;
	let mut v81: R<1>;
	let mut v115: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = ifb0b936bb75ac1e5(cx, fp.wrapping_add(7680), v4, a1, a2, v24);
				v27 = ia88dd10efad12d2e(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = if271b9791f786c01(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<1, 2>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v51); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							'b25: {
								v86 = (v77 < v19);
								if v86 {
									v89 = bsl_r(v76, v78, splat(if v86 { u32::MAX } else { 0 }));
									v92 = v89;
									break 'b25;
								} else {
									v92 = splat(if v86 { u32::MAX } else { 0 });
									break 'b25;
								}
							}
							v93 = v92;
							v94 = and_r(v76, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i76f3d0051a73f807(cx, fp.wrapping_add(7680), v94, v20, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
								v99 = ifb0b936bb75ac1e5(cx, fp.wrapping_add(7680), v94, a1, a2, v77);
								v101 = bsl_r(v94, eq64(v98, v99), v78);
								v102 = bic_r(v94, v65);
								v103 = any(&v102);
								if v103 {
									v106 = v77.wrapping_add(1u32);
									(v76, v77, v78) = (v102, v106, v101);
									continue 'l14;
								} else {
									v81 = v101;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v109 = i046031b542596b97(cx, fp.wrapping_add(7680), v83, v20, v52);
						v110 = bsl_r(v83, v109, v64);
						v111 = orr_r(v65, v83);
						(v71, v72) = (v111, v110);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v115 = and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32));
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v115, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a89072a27f7c643(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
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
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i9b0e82aa3636d5e6(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}


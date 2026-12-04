//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb448053266864c(cx: Cx, k: R<1>, a0: u64) {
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
								id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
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

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafe9fefb79bb91a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 40960);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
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
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 48);
				v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v53, v114);
				v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = (((v70 as u64)) as *const u32).read_unaligned();
				v119 = fla(cx.fp as u64 + 21504, 48);
				v121 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v122 = bic_r(v100, v121);
				v123 = any(&v122);
				if v123 {
					ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, splat64(v115 as u64), splat64(0u64 as u64), 2u32, v117, v118);
					v127 = fla(cx.fp as u64 + 27136, 48);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 27136), iota(0), 48), &v100, 48);
					break 'b13;
				} else {
					i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118);
					v131 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v131 as u64); 16], &v100, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 21504), iota(0), 48), &v100, 48);
			v135 = i0f24dbdc281e5fe8(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v112, v81);
			v137 = ceq_r(v135, R([vdupq_n_u32(0); 1]));
			v138 = and_r(v100, v137);
			v139 = orr_r(v99, v138);
			v140 = bic_r(v100, v139);
			v141 = any(&v140);
			if v141 {
				v144 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v140, v53, v144);
				v147 = { let b = bits(&v140); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v147));
				{ let i = words1(v149); stj_u32(v140, v81, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib042596540107bef(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v176: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: u64;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v327: R<2>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: u64;
	let mut v340: R<1>;
	let mut v188: R<1>;
	let mut v280: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v313: R<1>;
	let mut v318: R<1>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = id049b8827b302248(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<1, 2>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v147); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<1, 2>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<1, 2>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<1, 2>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 1])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v276); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v288); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v299); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v310); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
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
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 16]; let xs = words1(v222); let ys = [0; 16]; let b = bits(&v225); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<1, 2>(v327);
			v330 = { let a = [(v328 as u64); 16]; let xs = words1(v329); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib056df72fff073bd(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v271: R<1>;
	let mut v267: R<2>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v287: R<1>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v441: R<2>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v444: R<2>;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v479: R<2>;
	let mut v482: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v422: u32;
	let mut v397: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v406: R<2>;
	let mut v410: u32;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v651: R<1>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v413: u32;
	let mut v414: u32;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<1>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: u32;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v683: u32;
	let mut v684: R<1>;
	let mut v685: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v417: u64;
	let mut v418: u32;
	let mut v420: u32;
	let mut v698: bool;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v433: u32;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v591: u32;
	let mut v566: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v575: R<2>;
	let mut v579: u32;
	let mut v704: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v531: R<2>;
	let mut v582: u32;
	let mut v583: u32;
	let mut v716: bool;
	let mut v586: u64;
	let mut v587: u32;
	let mut v589: u32;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v602: u32;
	let mut v725: u64;
	let mut v727: R<1>;
	let mut v728: u32;
	let mut v729: R<2>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v736: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v52 = 0i32;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 64512);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v163 = fla(cx.fp as u64 + 29184, 208);
				v164 = fla(cx.fp as u64 + 35840, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v105, v108, false);
				v166 = fla(cx.fp as u64 + 67072, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 67072), iota(0), 208), &v7, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v7, 208);
				v169 = fla(cx.fp as u64 + 42496, 64);
				v170 = v105.wrapping_add(4u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v171);
				v173 = fla(cx.fp as u64 + 29388, 208);
				v174 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v175 = fla(cx.fp as u64 + 44544, 64);
				v177 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v178 = bic_r(v7, v177);
				v179 = any(&v178);
				if v179 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, splat64(v172 as u64), v174);
					v182 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v172, v174);
					v186 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v7, 64);
			v190 = (((v170 as u64)) as *const u32).read_unaligned();
			v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v7, v91, v190);
			v192 = fla(cx.fp as u64 + 47616, 208);
			cpy(at((cx.fp as u64 + 47616), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v7, 208);
			v194 = fla(cx.fp as u64 + 54272, 64);
			cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v7, 64);
			v196 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v197 = fla(cx.fp as u64 + 54300, 64);
			v198 = ld_u32(((cx.fp as u64 + 54300)) as *const u8, iota(0), 64);
			v199 = 4u32.wrapping_mul(v117);
			v203 = lda_u32(add64(v196, cat_w(add_r(v198, splat(v199 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v204 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v205 = fla(cx.fp as u64 + 54304, 64);
			v206 = ld_u32(((cx.fp as u64 + 54304)) as *const u8, iota(0), 64);
			v210 = lda_u32(add64(v204, cat_w(add_r(v206, splat(v199 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v212, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (0u32, splat(v52 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v203, v210, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32));
			'l29: loop {
				'b38: {
					v233 = add_r(splat(v117.wrapping_mul(64u32).wrapping_add(v212) as u32), v89);
					v235 = clt_r(add_r(splat(v212 as u32), v89), splat(64u32 as u32));
					v236 = v235;
					v237 = fla(cx.fp as u64 + 47820, 208);
					v238 = ld_u32(((cx.fp as u64 + 47820)) as *const u8, iota(0), 208);
					v241 = and_r(v235, clt_r(v233, v238));
					v242 = bic_r(v7, v241);
					v243 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v244 = fla(cx.fp as u64 + 54296, 64);
					v245 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
					v246 = mul_r(splat(4u32 as u32), v233);
					v250 = lda_u32(add64(v243, cat_w(add_r(v245, v246), R([vdupq_n_u32(0); 1]))), v241);
					v252 = bsl_r(v242, splat((0i64 as i32) as u32), bsl_r(v241, v250, v213));
					v253 = fla(cx.fp as u64 + 58880, 8);
					v255 = cne_r(v252, splat((0i64 as i32) as u32));
					v256 = bic_r(v7, v255);
					v258 = bsl_r(v256, splat(0u32 as u32), bsl_r(v255, splat(1u32 as u32), v214));
					v259 = and_r(v89, splat(15));
					v260 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v261 = v90.checked_div(16u32).unwrap_or(0);
					v262 = (v261 <= 1u32);
					if v262 {
						v264 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v269, v270, v271) = (v258, 1u32, v215);
						'l32: loop {
							v272 = { let v = words1(v269); let l = words1(splat(v270 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v273 = iota(cx.lid0 % 32);
							v275 = cge_r(v273, splat(v270 as u32));
							v276 = bic_r(v7, v275);
							v278 = bsl_r(v276, v269, bsl_r(v275, v272, v271));
							v280 = cge_r(v259, splat(v270 as u32));
							v282 = bsl_r(v280, add_r(v269, v278), v269);
							v283 = v270.wrapping_shl(1u32 as u32);
							if ((v283 < 16u32)) {
								(v269, v270, v271) = (v282, v283, v278);
								continue 'l32;
							} else {
								v287 = { let v = words1(v282); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v287; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v289 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v282, v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v292 = fla(cx.fp as u64 + 63748, 8);
								v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v294 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v294 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v296 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v299, v300, v301, v302) = (v278, v216, v217, v218);
								break 'b38;
							}
						}
					} else {
						v267 = fla(cx.fp as u64 + 64000, 4);
						(v314, v315, v316) = (v258, 1u32, v216);
						'l33: loop {
							v317 = { let v = words1(v314); let l = words1(splat(v315 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v318 = iota(cx.lid0 % 32);
							v320 = cge_r(v318, splat(v315 as u32));
							v321 = bic_r(v7, v320);
							v323 = bsl_r(v321, v314, bsl_r(v320, v317, v316));
							v325 = cge_r(v259, splat(v315 as u32));
							v327 = bsl_r(v325, add_r(v314, v323), v314);
							v328 = v315.wrapping_shl(1u32 as u32);
							if ((v328 < 16u32)) {
								(v314, v315, v316) = (v327, v328, v323);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v327; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v334 = ceq_r(v259, splat(15u32 as u32));
									v335 = any(&v334);
									if v335 {
										v339 = add64(splat64(v41 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v340 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v260); stj_u32(v334, v340, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v261 <= 16u32)) {
										v348 = clt_r(v259, splat(v261 as u32));
										v349 = bic_r(v7, v348);
										v353 = ld_u32(base_on(&v348, 0u64.wrapping_add((v41 as u64))), ix_on(v348, v259), 4);
										v355 = bsl_r(v349, splat(0u32 as u32), bsl_r(v348, v353, v217));
										(v365, v366, v367) = (v355, 1u32, v218);
										'l52: loop {
											v368 = { let v = words1(v365); let l = words1(splat(v366 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v370 = cge_r(v318, splat(v366 as u32));
											v371 = bic_r(v7, v370);
											v373 = bsl_r(v371, v365, bsl_r(v370, v368, v367));
											v375 = cge_r(v259, splat(v366 as u32));
											v377 = bsl_r(v375, add_r(v365, v373), v365);
											v378 = v366.wrapping_shl(1u32 as u32);
											if ((v378 < 16u32)) {
												(v365, v366, v367) = (v377, v378, v373);
												continue 'l52;
											} else {
												v382 = fla(cx.fp as u64 + 63744, 8);
												v383 = sub_r(v377, v355);
												v385 = { let v = words1(v383); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v385, v386), v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v390 = fla(cx.fp as u64 + 63748, 8);
												v391 = { let v = words1(v377); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v391, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v358, v359) = (v355, v373);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v120 {
												'b69: {
													if v120 {
														if ((0u32 < v261)) {
															(v413, v414) = (0u32, 0u32);
															'l75: loop {
																v417 = v41.wrapping_add((((v413 as u64)).wrapping_mul(4u64)));
																v418 = (((v417 as u64)) as *const u32).read_unaligned();
																(((v417 as u64)) as *mut u32).write_unaligned(v414);
																v420 = v414.wrapping_add(v418);
																if v120 {
																	v433 = v413.wrapping_add(1u32);
																	if v120 {
																		if ((v433 < v261)) {
																			(v413, v414) = (v433, v420);
																			continue 'l75;
																		} else {
																			v422 = v420;
																			break 'b69;
																		}
																	} else {
																		v422 = v420;
																		break 'b69;
																	}
																} else {
																	v422 = v420;
																	break 'b69;
																}
															}
														} else {
															v422 = 0u32;
															break 'b69;
														}
													} else {
														v422 = 0u32;
														break 'b69;
													}
												}
												(((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v422);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v397 = fla(cx.fp as u64 + 63744, 8);
										v401 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v260, 4);
										v402 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v401, v402), v258), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v406 = fla(cx.fp as u64 + 63748, 8);
										v410 = (((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v410 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v358, v359) = (v217, v218);
										break 'b66;
									}
								}
								v361 = fla(cx.fp as u64 + 63744, 8);
								v362 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v299, v300, v301, v302) = (v215, v323, v358, v359);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v303 = fla(cx.fp as u64 + 65024, 8);
					v304 = fla(cx.fp as u64 + 59136, 8);
					cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v7, 8);
					v307 = fla(cx.fp as u64 + 59392, 8);
					v308 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v252.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v309 = v308;
					v310 = bic_r(v7, v309);
					v312 = bsl_r(v310, splat(0u32 as u32), bsl_r(v309, splat(1u32 as u32), v219));
					if v262 {
						v441 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
						(v446, v447, v448) = (v312, 1u32, v220);
						'l44: loop {
							v449 = { let v = words1(v446); let l = words1(splat(v447 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v450 = iota(cx.lid0 % 32);
							v452 = cge_r(v450, splat(v447 as u32));
							v453 = bic_r(v7, v452);
							v455 = bsl_r(v453, v446, bsl_r(v452, v449, v448));
							v457 = cge_r(v259, splat(v447 as u32));
							v459 = bsl_r(v457, add_r(v446, v455), v446);
							v460 = v447.wrapping_shl(1u32 as u32);
							if ((v460 < 16u32)) {
								(v446, v447, v448) = (v459, v460, v455);
								continue 'l44;
							} else {
								v464 = { let v = words1(v459); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v464; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
								v466 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v459, v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v469 = fla(cx.fp as u64 + 63748, 8);
								v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
								v471 = (((cx.fp as u64 + 64000).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v471 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v475, v476, v477, v478) = (v455, v221, v222, v223);
								break 'b55;
							}
						}
					} else {
						v444 = fla(cx.fp as u64 + 64000, 4);
						(v484, v485, v486) = (v312, 1u32, v221);
						'l45: loop {
							v487 = { let v = words1(v484); let l = words1(splat(v485 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v488 = iota(cx.lid0 % 32);
							v490 = cge_r(v488, splat(v485 as u32));
							v491 = bic_r(v7, v490);
							v493 = bsl_r(v491, v484, bsl_r(v490, v487, v486));
							v495 = cge_r(v259, splat(v485 as u32));
							v497 = bsl_r(v495, add_r(v484, v493), v484);
							v498 = v485.wrapping_shl(1u32 as u32);
							if ((v498 < 16u32)) {
								(v484, v485, v486) = (v497, v498, v493);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v497; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(16 * r), v.0[r]); } }
									v504 = ceq_r(v259, splat(15u32 as u32));
									v505 = any(&v504);
									if v505 {
										v509 = add64(splat64(v41 as u64), mul64(cat_w(v260, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(v260); stj_u32(v504, v510, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v261 <= 16u32)) {
										v518 = clt_r(v259, splat(v261 as u32));
										v519 = bic_r(v7, v518);
										v523 = ld_u32(base_on(&v518, 0u64.wrapping_add((v41 as u64))), ix_on(v518, v259), 4);
										v525 = bsl_r(v519, splat(0u32 as u32), bsl_r(v518, v523, v222));
										(v534, v535, v536) = (v525, 1u32, v223);
										'l79: loop {
											v537 = { let v = words1(v534); let l = words1(splat(v535 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v539 = cge_r(v488, splat(v535 as u32));
											v540 = bic_r(v7, v539);
											v542 = bsl_r(v540, v534, bsl_r(v539, v537, v536));
											v544 = cge_r(v259, splat(v535 as u32));
											v546 = bsl_r(v544, add_r(v534, v542), v534);
											v547 = v535.wrapping_shl(1u32 as u32);
											if ((v547 < 16u32)) {
												(v534, v535, v536) = (v546, v547, v542);
												continue 'l79;
											} else {
												v551 = fla(cx.fp as u64 + 63744, 8);
												v552 = sub_r(v546, v525);
												v554 = { let v = words1(v552); let l = words1(and_r(v260, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v554, v555), v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v559 = fla(cx.fp as u64 + 63748, 8);
												v560 = { let v = words1(v546); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v560, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v528, v529) = (v525, v542);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v120 {
												'b98: {
													if v120 {
														if ((0u32 < v261)) {
															(v582, v583) = (0u32, 0u32);
															'l102: loop {
																v586 = v41.wrapping_add((((v582 as u64)).wrapping_mul(4u64)));
																v587 = (((v586 as u64)) as *const u32).read_unaligned();
																(((v586 as u64)) as *mut u32).write_unaligned(v583);
																v589 = v583.wrapping_add(v587);
																if v120 {
																	v602 = v582.wrapping_add(1u32);
																	if v120 {
																		if ((v602 < v261)) {
																			(v582, v583) = (v602, v589);
																			continue 'l102;
																		} else {
																			v591 = v589;
																			break 'b98;
																		}
																	} else {
																		v591 = v589;
																		break 'b98;
																	}
																} else {
																	v591 = v589;
																	break 'b98;
																}
															}
														} else {
															v591 = 0u32;
															break 'b98;
														}
													} else {
														v591 = 0u32;
														break 'b98;
													}
												}
												(((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v591);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v566 = fla(cx.fp as u64 + 63744, 8);
										v570 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v260, 4);
										v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v570, v571), v312), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v575 = fla(cx.fp as u64 + 63748, 8);
										v579 = (((v41.wrapping_add((((v261 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v579 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v528, v529) = (v222, v223);
										break 'b95;
									}
								}
								v531 = fla(cx.fp as u64 + 63744, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v7, 8);
								(v475, v476, v477, v478) = (v220, v493, v528, v529);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v479 = fla(cx.fp as u64 + 59648, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v7, 8);
					cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v7, 8);
					v482 = any(&v255);
					if v482 {
						'b76: {
							v610 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
							v611 = add_r(v224, v610);
							v612 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
							v613 = add_r(v225, v612);
							v614 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v615 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v616 = fla(cx.fp as u64 + 54288, 64);
							v617 = ld_u32(((cx.fp as u64 + 54288)) as *const u8, iota(0), 64);
							v618 = (((cx.fp as u64 + 54288).wrapping_add(first(&v255) as u64 * 64)) as *const u32).read_unaligned();
							v619 = fla(cx.fp as u64 + 54292, 64);
							v620 = ld_u32(((cx.fp as u64 + 54292)) as *const u8, iota(0), 64);
							v622 = lda_u32(add64(v615, splat64(16u64 as u64)), v255);
							v624 = cne_r(v622, splat(0u32 as u32));
							v625 = and_r(v255, v624);
							v626 = bic_r(v255, v624);
							v628 = bsl_r(v626, splat(v618 as u32), bsl_r(v625, v620, v226));
							v629 = bsl_r(v255, v628, v227);
							v633 = lda_u32(add64(v614, cat_w(add_r(v629, v246), R([vdupq_n_u32(0); 1]))), v255);
							v634 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v635 = fla(cx.fp as u64 + 54308, 64);
							v636 = ld_u32(((cx.fp as u64 + 54308)) as *const u8, iota(0), 64);
							v637 = mul_r(splat(4u32 as u32), v611);
							sta_u32(add64(v634, cat_w(add_r(v636, v637), R([vdupq_n_u32(0); 1]))), v255, v633);
							v642 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v643 = fla(cx.fp as u64 + 54312, 64);
							v644 = ld_u32(((cx.fp as u64 + 54312)) as *const u8, iota(0), 64);
							v647 = add64(v642, cat_w(add_r(v644, v637), R([vdupq_n_u32(0); 1])));
							v648 = and_r(v255, v309);
							v649 = bic_r(v255, v309);
							v651 = bsl_r(v649, splat(4294967295u32 as u32), bsl_r(v648, splat(1u32 as u32), v228));
							sta_u32(v647, v255, v651);
							v653 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v654 = fla(cx.fp as u64 + 54320, 64);
							v655 = ld_u32(((cx.fp as u64 + 54320)) as *const u8, iota(0), 64);
							sta_u32(add64(v653, cat_w(add_r(v655, v637), R([vdupq_n_u32(0); 1]))), v255, v613);
							v660 = fla(cx.fp as u64 + 47800, 208);
							v661 = ld_u64(((cx.fp as u64 + 47800)) as *const u8, iota(0), 208);
							v663 = lda_u32(add64(v661, splat64(12u64 as u64)), v648);
							v666 = and_r(v308, cne_r(v663, splat(0u32 as u32)));
							v667 = and_r(v255, v666);
							v668 = bic_r(v255, v666);
							v669 = any(&v667);
							if v669 {
								v688 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v689 = fla(cx.fp as u64 + 54332, 64);
								v690 = ld_u32(((cx.fp as u64 + 54332)) as *const u8, iota(0), 64);
								sta_u32(add64(v688, cat_w(add_r(v690, mul_r(splat(4u32 as u32), v613)), R([vdupq_n_u32(0); 1]))), v667, v633);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v698 = any(&v668);
						if v698 {
							v700 = and_r(v668, v309);
							v701 = any(&v700);
							if v701 {
								v704 = fla(cx.fp as u64 + 61952, 208);
								cpy(at((cx.fp as u64 + 61952), iota(0), 208), at((cx.fp as u64 + 47616), iota(0), 208), &v700, 208);
								v706 = fla(cx.fp as u64 + 62136, 208);
								v707 = ld_u64(((cx.fp as u64 + 62136)) as *const u8, iota(0), 208);
								v709 = lda_u32(add64(v707, splat64(0u64 as u64)), v700);
								v710 = bsl_r(v700, v709, v229);
								(v713, v714, v715) = (v700, splat(0u32 as u32), v230);
								'l101: loop {
									v716 = any(&v713);
									if v716 {
										v719 = clt_r(v714, v710);
										v720 = and_r(v713, v719);
										v721 = any(&v720);
										if v721 {
											v725 = (((v191.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v727 = bsl_r(v720, splat(((v725 as u32)) as u32), v715);
											v728 = (words1(v714)[first(&v720)] as u32);
											v729 = ie56fd720a1c22184(Cx { fp: cx.fp.wrapping_add(61952), ..cx }, v720, v192, v633, splat(v728 as u32));
											v730 = add_r(v727, splat(40u32 as u32));
											v732 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v720, splat64(v191 as u64), v730, v613, v728, v729);
											if v721 {
												v736 = bsl_r(v720, add_r(v714, splat(1u32 as u32)), v714);
												(v713, v714, v715) = (v720, v736, v727);
												continue 'l101;
											} else {
												(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v727);
												break 'b72;
											}
										} else {
											(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v715);
											break 'b72;
										}
									} else {
										(v672, v673, v674, v675, v676) = (v628, v629, v651, v710, v715);
										break 'b72;
									}
								}
							} else {
								(v672, v673, v674, v675, v676) = (v628, v629, v651, v229, v230);
								break 'b72;
							}
						} else {
							(v672, v673, v674, v675, v676) = (v628, v629, v651, v229, v230);
							break 'b72;
						}
					} else {
						(v672, v673, v674, v675, v676) = (v226, v227, v228, v229, v230);
						break 'b72;
					}
				}
				v677 = fla(cx.fp as u64 + 58884, 8);
				v678 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
				v679 = (((cx.fp as u64 + 58884).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v680 = add_r(v224, splat(v679 as u32));
				v681 = fla(cx.fp as u64 + 59396, 8);
				v682 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
				v683 = (((cx.fp as u64 + 59396).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
				v684 = add_r(v225, splat(v683 as u32));
				v685 = v212.wrapping_add(v90);
				if ((v685 < 64u32)) {
					(v212, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (v685, v252, v258, v299, v300, v301, v302, v312, v475, v476, v477, v478, v680, v684, v672, v673, v674, v675, v676);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib077de04aa2f440a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 80896, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 61440, 64);
		cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25088, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32000, 216);
				if v59 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 38912, 216);
				if v59 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 45824, 472);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					i06c788103af8d83a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v47, 472);
					break 'b18;
				} else {
					i6b617629d8e8f082(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v47, 472);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 208);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v131 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f444418e51258(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09915ea77994baa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, splat(0u32 as u32), v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(v42, v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, mul_r(splat(4u32 as u32), v42));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v120 = bsl_r(v89, add_r(v42, splat(1u32 as u32)), v42);
										(v41, v42, v43, v44, v45) = (v89, v120, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09c392eb358cae3(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0b221fb3e031cef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v63: bool;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: u32;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v340: u32;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v392: R<2>;
	let mut v390: bool;
	let mut v397: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v415: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v438: R<1>;
	v19 = k;
	v49 = R([vdupq_n_u32(0); 1]);
	v50 = 0u32;
	v63 = false;
	v73 = (l64(a3)[first(&v19)] as u64);
	v75 = eq64(a3, splat64(v73 as u64));
	v76 = bic_r(v19, v75);
	v77 = any(&v76);
	if v77 {
		v79 = (cx.fp as u64 + 7936);
		v80 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v82 = (cx.fp as u64 + 40960);
		{ let f = [(v82 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v80 as u64) as *mut u8, 176); }
		{ let f = [(v80 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v79 as u64) as *mut u8, 176); }
		v85 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
		v87 = ceq_r(v85, splat(4294967295u32 as u32));
		v88 = and_r(v19, v87);
		v89 = bic_r(v19, v88);
		v90 = any(&v89);
		if v90 {
			'b7: {
				v94 = (words1(v85)[first(&v89)] as u32);
				v95 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v89, a5, a3, v94);
				v97 = lda_u32(add64(a3, splat64(12u64 as u64)), v89);
				v102 = bsl_w(v89, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v104 = lda_u32(add64(a3, splat64(16u64 as u64)), v89);
				v108 = bsl_w(v89, add64(splat64(a2 as u64), cat_w(mul_r(v85, v104), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v114 = mul64(cat_w(mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v116 = bsl_w(v89, add64(splat64(a4 as u64), v114), splat64(a4 as u64));
				v118 = bsl_w(v89, add64(splat64(a5 as u64), v114), splat64(a5 as u64));
				v121 = add_r(mul_r(sub_r(splat(a27 as u32), v95), splat(16u32 as u32)), a28);
				v122 = lda_u32(a3, v89);
				v127 = lda_u32(add64(v116, mul64(cat_w(add_r(splat(0u32 as u32), v122), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v89);
				v128 = cge_r(v121, v127);
				v129 = v128;
				v130 = bic_r(v89, v129);
				v131 = any(&v130);
				if v131 {
					v135 = lda_u32(add64(v118, splat64(360u64 as u64)), v130);
					v136 = cne_r(v135, splat(0u32 as u32));
					v137 = v136;
					v138 = bic_r(v130, v137);
					v140 = lda_u32(add64(v118, splat64(364u64 as u64)), v138);
					v143 = bsl_r(v130, orr_r(v136, cne_r(v140, splat(0u32 as u32))), v128);
					v146 = v143;
					break 'b7;
				} else {
					v146 = v128;
					break 'b7;
				}
			}
			v147 = v146;
			v148 = and_r(v89, v147);
			v149 = orr_r(v88, v148);
			v150 = bic_r(v89, v149);
			v151 = any(&v150);
			if v151 {
				'b14: {
					v154 = lda_u32(add64(v108, splat64(4u64 as u64)), v150);
					v155 = lda_u32(v108, v150);
					v156 = ceq_r(v155, splat(4u32 as u32));
					v157 = ceq_r(v155, splat(3u32 as u32));
					v159 = orr_r(v156, v157);
					v160 = and_r(v150, v159);
					v161 = any(&v160);
					if v161 {
						v165 = lda_u32(add64(v102, splat64(4u64 as u64)), v160);
						v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v160, v79, v165);
						v168 = lda_u32(add64(v166, splat64(320u64 as u64)), v160);
						v171 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v168)), R([vdupq_n_u32(0); 1]));
						v172 = (l64(v118)[first(&v160)] as u64);
						v173 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v160, v172, 10u32, v171);
						v175 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
						v176 = and_r(v160, v175);
						v177 = bic_r(v160, v176);
						v178 = bic_r(v177, v149);
						v179 = any(&v178);
						if v179 {
							v188 = lda_u32(add64(v102, splat64(40u64 as u64)), v178);
							v189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v178, v79, v188);
							sta_u32(add64(v189, splat64(320u64 as u64)), v178, splat(0u32 as u32));
							v192 = v157;
							v193 = and_r(v178, v192);
							v194 = orr_r(v176, v193);
							v182 = v194;
							break 'b14;
						} else {
							v182 = v176;
							break 'b14;
						}
					} else {
						v182 = v49;
						break 'b14;
					}
				}
				'b19: {
					v183 = bic_r(v150, v182);
					v184 = bic_r(v183, v149);
					v185 = any(&v184);
					if v185 {
						v198 = lda_u32(add64(v102, splat64(0u64 as u64)), v184);
						v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v184, v79, v198);
						v201 = lda_u32(add64(v102, splat64(4u64 as u64)), v184);
						v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v184, v79, v201);
						v203 = add64(v202, splat64(352u64 as u64));
						v204 = lda_u32(v203, v184);
						v205 = ceq_r(v204, splat(0u32 as u32));
						v206 = v205;
						v207 = bic_r(v184, v206);
						v208 = add64(v202, splat64(356u64 as u64));
						v209 = lda_u32(v208, v207);
						v212 = orr_r(v205, cne_r(v209, splat(0u32 as u32)));
						v213 = and_r(v184, v212);
						v214 = orr_r(v182, v213);
						v215 = bic_r(v184, v214);
						v216 = bic_r(v215, v149);
						v217 = any(&v216);
						if v217 {
							'b24: {
								v221 = add64(v202, splat64(324u64 as u64));
								v222 = lda_u32(v221, v216);
								v224 = cne_r(v222, splat(0u32 as u32));
								v225 = and_r(v216, v224);
								v226 = any(&v225);
								if v226 {
									sta_u32(v208, v225, splat(1u32 as u32));
									v230 = orr_r(v214, v225);
									v233 = v230;
									break 'b24;
								} else {
									v233 = v214;
									break 'b24;
								}
							}
							v234 = bic_r(v216, v233);
							v235 = bic_r(v234, v149);
							v236 = any(&v235);
							if v236 {
								'b32: {
									if v236 {
										(v240, v241, v242, v243, v244, v245, v246, v247) = (0u32, splat(if v63 { u32::MAX } else { 0 }), splat(if v63 { u32::MAX } else { 0 }), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l31: loop {
											'b39: {
												v249 = add_r(mul_r(v154, splat(8u32 as u32)), splat(v240 as u32));
												v251 = lda_u32(add64(v199, splat64(324u64 as u64)), v235);
												v257 = lda_u32(add64(v199, cat_w(add_r(add_r(v251, mul_r(splat(128u32 as u32), v249)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v235);
												v259 = bsl_r(v235, cne_r(v257, splat(0u32 as u32)), v241);
												v261 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
												v262 = and_r(v235, v261);
												v263 = bic_r(v235, v262);
												v264 = bic_r(v263, v149);
												v265 = any(&v264);
												if v265 {
													'b42: {
														v276 = lda_u32(add64(v102, splat64((((2u32.wrapping_add(v240) as u64)).wrapping_mul(4u64)) as u64)), v264);
														v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v264, v79, v276);
														v279 = lda_u32(add64(v277, splat64(328u64 as u64)), v264);
														v281 = bsl_r(v264, ceq_r(v279, splat(810440018u32 as u32)), v242);
														v282 = v281;
														v283 = and_r(v264, v282);
														v284 = bic_r(v264, v282);
														v285 = any(&v283);
														if v285 {
															v296 = lda_u32(add64(v277, splat64(336u64 as u64)), v283);
															v298 = lda_u32(add64(v277, splat64(332u64 as u64)), v283);
															v300 = clt_r(v296, v298);
															v301 = and_r(v283, v300);
															v302 = bic_r(v283, v300);
															v304 = bsl_r(v302, v298, bsl_r(v301, v296, v243));
															v305 = bsl_r(v283, v304, v244);
															(v308, v309) = (v305, v304);
															break 'b42;
														} else {
															(v308, v309) = (v244, v243);
															break 'b42;
														}
													}
													v310 = bsl_r(v284, splat(0u32 as u32), v308);
													v312 = lda_u32(add64(v277, splat64(340u64 as u64)), v283);
													v314 = bsl_r(v284, splat(0u32 as u32), bsl_r(v283, v312, v245));
													v316 = 384u32.wrapping_add(8u32.wrapping_mul(v240));
													v319 = add64(v202, splat64(((v316.wrapping_add(4u32) as u64)) as u64));
													v320 = lda_u32(v319, v264);
													v322 = cgt_r(v314, splat(0u32 as u32));
													v323 = and_r(v264, v322);
													v324 = bsl_r(v323, splat(if true { u32::MAX } else { 0 }), v246);
													v326 = cgt_r(v310, v320);
													v327 = and_r(v264, v326);
													v328 = bsl_r(v327, splat(if true { u32::MAX } else { 0 }), v247);
													v330 = ceq_r(v155, splat(2u32 as u32));
													v331 = and_r(v264, v330);
													v332 = any(&v331);
													if v332 {
														sta_u32(add64(v202, splat64(((v316 as u64)) as u64)), v331, v320);
														sta_u32(v319, v331, v310);
														(v288, v289, v290, v291, v292, v293) = (v281, v309, v310, v314, v324, v328);
														break 'b39;
													} else {
														(v288, v289, v290, v291, v292, v293) = (v281, v309, v310, v314, v324, v328);
														break 'b39;
													}
												} else {
													(v288, v289, v290, v291, v292, v293) = (v242, v243, v244, v245, v246, v247);
													break 'b39;
												}
											}
											if v236 {
												v340 = v240.wrapping_add(1u32);
												if v236 {
													if ((v340 < 8u32)) {
														(v240, v241, v242, v243, v244, v245, v246, v247) = (v340, v259, v288, v289, v290, v291, v292, v293);
														continue 'l31;
													} else {
														(v267, v268) = (v292, v293);
														break 'b32;
													}
												} else {
													(v267, v268) = (v292, v293);
													break 'b32;
												}
											} else {
												(v267, v268) = (v292, v293);
												break 'b32;
											}
										}
									} else {
										(v267, v268) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b32;
									}
								}
								if v236 {
									v349 = ceq_r(v155, splat(2u32 as u32));
									v350 = and_r(v235, v349);
									v351 = orr_r(v233, v350);
									v352 = bic_r(v235, v351);
									v353 = bic_r(v352, v149);
									v354 = any(&v353);
									if v354 {
										'b51: {
											v357 = v267;
											v358 = and_r(v353, v357);
											v359 = any(&v358);
											if v359 {
												sta_u32(v208, v358, splat(2u32 as u32));
												v363 = orr_r(v351, v358);
												v366 = v363;
												break 'b51;
											} else {
												v366 = v351;
												break 'b51;
											}
										}
										v367 = bic_r(v353, v366);
										v368 = bic_r(v367, v149);
										v369 = any(&v368);
										if v369 {
											'b60: {
												v371 = add64(v202, splat64(364u64 as u64));
												v372 = lda_u32(v371, v368);
												v374 = ceq_r(v372, splat(1u32 as u32));
												v375 = and_r(v368, v374);
												v376 = bic_r(v368, v374);
												v377 = any(&v375);
												if v377 {
													'b61: {
														v380 = add64(v202, splat64(372u64 as u64));
														v381 = lda_u32(v380, v375);
														sta_u32(v380, v375, splat(0u32 as u32));
														v384 = cne_r(v381, splat(0u32 as u32));
														v385 = and_r(v375, v384);
														v386 = bic_r(v375, v384);
														v387 = any(&v385);
														if v387 {
															v392 = add64(v202, splat64(368u64 as u64));
															sta_u32(v392, v385, sub_r(splat(4294967295u32 as u32), v381));
															break 'b61;
														} else {
															break 'b61;
														}
													}
													v397 = any(&v386);
													if v397 {
														sta_u32(v371, v386, splat(2u32 as u32));
														break 'b60;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											}
											'b68: {
												v390 = any(&v376);
												if v390 {
													sta_u32(v371, v376, splat(0u32 as u32));
													v404 = ceq_r(v268, R([vdupq_n_u32(0); 1]));
													v405 = and_r(v376, v404);
													v406 = any(&v405);
													if v406 {
														sta_u32(v208, v405, splat(1u32 as u32));
														v415 = orr_r(v366, v405);
														v409 = v415;
														break 'b68;
													} else {
														v409 = v366;
														break 'b68;
													}
												} else {
													v409 = v366;
													break 'b68;
												}
											}
											v410 = bic_r(v368, v409);
											v411 = bic_r(v410, v149);
											v412 = any(&v411);
											if v412 {
												'b73: {
													v418 = lda_u32(v203, v411);
													v420 = cge_r(v418, splat(1024u32 as u32));
													v421 = and_r(v411, v420);
													v422 = any(&v421);
													if v422 {
														sta_u32(v208, v421, splat(1u32 as u32));
														{ let a = l64(v221); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v421); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
														v427 = add64(v118, splat64(360u64 as u64));
														sta_u32(v427, v421, splat(((2147483648u32 | 6u32)) as u32));
														v430 = orr_r(v409, v421);
														v433 = v430;
														break 'b73;
													} else {
														v433 = v409;
														break 'b73;
													}
												}
												v434 = bic_r(v411, v433);
												v435 = bic_r(v434, v149);
												v436 = any(&v435);
												if v436 {
													v438 = lda_u32(v203, v435);
													sta_u32(v203, v435, add_r(v438, splat(1u32 as u32)));
													break 'b19;
												} else {
													break 'b19;
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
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
				if v151 {
					v444 = lda_u32(add64(v102, splat64(4u64 as u64)), v150);
					v445 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v150, v79, v444);
					v447 = lda_u32(add64(v108, splat64(8u64 as u64)), v150);
					v449 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v447));
					v450 = add_r(v449, splat(4u32 as u32));
					v452 = lda_u32(add64(v118, splat64(44u64 as u64)), v150);
					v454 = cle_r(v450, v452);
					v455 = and_r(v150, v454);
					v456 = any(&v455);
					if v456 {
						v460 = lda_u32(add64(v102, splat64(44u64 as u64)), v455);
						v461 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v455, v79, v460);
						v463 = add64(v461, cat_w(v449, R([vdupq_n_u32(0); 1])));
						v465 = lda_u32(add64(v445, splat64(352u64 as u64)), v455);
						v466 = cne_r(v465, splat(0u32 as u32));
						v467 = v466;
						v468 = and_r(v455, v467);
						v470 = lda_u32(add64(v445, splat64(356u64 as u64)), v468);
						v473 = and_r(v466, ceq_r(v470, splat(0u32 as u32)));
						v474 = bic_r(v455, v473);
						sta_u32(v463, v455, bsl_r(v474, splat(0u32 as u32), splat(1u32 as u32)));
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
	} else {
		if2fbf2d36cbbf296(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v73, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbe522a3f53bbb9e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v250: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 100864);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 216);
				v110 = fla(cx.fp as u64 + 26880, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v64, v67, true);
				v112 = fla(cx.fp as u64 + 103936, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v97, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v97, 216);
				v115 = fla(cx.fp as u64 + 33792, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20180, 216);
				v120 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v121 = fla(cx.fp as u64 + 35840, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 38144, 104);
				v141 = (((v64.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 83968, 64);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 41472, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v97, 104);
				v168 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v97, 216);
				v170 = fla(cx.fp as u64 + 84152, 216);
				v171 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44800, 288);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i14b86ea956d4d611(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						} else {
							icc6e3a4e719ce27f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v181, v138);
							v200 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						}
					}
					i115907c4d0df0cc0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 54016, 216);
				v193 = any(&v155);
				if v193 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v210 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60928, 216);
				if v193 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v221 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67840, 480);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					} else {
						i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v238, v138);
						v254 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 38168, 104);
				v259 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 38172, 104);
				v261 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				ideb2a56922552f7a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbf3679b0d5939f3(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 768, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v11 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla(cx.fp as u64 + 1024, 4);
				v25 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, splat64(a0 as u64), v12, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbf95f85c646752e(cx: Cx) {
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
	iffeacd76a8ae0403(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc2b6db823c501c4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				iaab65df15c80f8f9(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc459be869f43206(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc4838b9b7ff62b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla(cx.fp as u64 + 1792, 8);
		v14 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64 + 1792) as u64);
				i9f5a0296350da400(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i9ee1b784e47de83d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc66d52ea67899bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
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

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6ced3f5c43f40c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v60: R<1>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v11 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 1])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcbaaae0bbe15f69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i4059fa91cddeaefb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0407a48c411f58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	'b3: {
		v2 = k;
		v14 = fla(cx.fp as u64 + 7424, 216);
		v15 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v17 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v20 = fla(cx.fp as u64 + 21248, 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v22);
		v24 = fla(cx.fp as u64 + 7636, 216);
		v25 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v26 = fla(cx.fp as u64 + 23296, 64);
		v28 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, splat64(v23 as u64), v25);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23, v25);
			v37 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v41 = (((v21 as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v41);
		v43 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(8u64 as u64)), v2);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			'b9: {
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v50, 64);
				v54 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v56 = lda_u32(add64(v54, splat64(0u64 as u64)), v50);
				v57 = fla(cx.fp as u64 + 25600, 216);
				v58 = (l64(v14)[first(&v50)] as u64);
				v60 = eq64(v14, splat64(v58 as u64));
				v61 = bic_r(v50, v60);
				v62 = any(&v61);
				if v62 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v50, v14);
					v68 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v50, 216);
					break 'b9;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v50, v58);
					v72 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v50, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32512, 216);
				if v62 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v50, v14);
					v79 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v50, 216);
					break 'b12;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v50, v58);
					v83 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v50, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v50, 64);
			v90 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v50);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v50, v95);
			v97 = bsl_r(v96, v93, v56);
			v98 = fla(cx.fp as u64 + 7608, 216);
			v99 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v100 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v50, v99);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v50, 64);
			v102 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v104 = lda_u32(add64(v102, splat64(4u64 as u64)), v50);
			v107 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v104, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v109, v110) = (v50, splat(1u32 as u32));
			'l13: loop {
				'b18: {
					v111 = any(&v109);
					if v111 {
						v121 = clt_r(v110, v107);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v127 = bsl_r(v122, mul_r(v110, splat(2u32 as u32)), v110);
							(v109, v110) = (v122, v127);
							continue 'l13;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v113 = mul_r(v100, v110);
				v115 = cgt_r(v97, v113);
				v116 = bic_r(v50, v115);
				v118 = bsl_r(v50, bsl_r(v116, v113, v97), splat(0u32 as u32));
				v65 = v118;
				break 'b8;
			}
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd153ddb2b2127bc(cx: Cx) {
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
	i7d56e38d9d337d00(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd352e6325d9ad2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = i63985b0f78fce335(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			i160661cad33e535b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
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

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3e8aa1c24dc863(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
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
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3f8919454098ab(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v20: u32;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: u64;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v85: u64;
	let mut v87: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: u64;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: u64;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v137: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	v15 = k;
	v20 = 0u32;
	v25 = 0u64;
	v29 = (l64(a0)[first(&v15)] as u64);
	v31 = eq64(a0, splat64(v29 as u64));
	v32 = bic_r(v15, v31);
	v33 = (l64(a1)[first(&v15)] as u64);
	v35 = eq64(a1, splat64(v33 as u64));
	v36 = bic_r(v15, v35);
	v37 = orr_r(v32, v36);
	v38 = any(&v37);
	if v38 {
		'b7: {
			v40 = lda_u64(a1, v15);
			v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v15);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v15, v44);
			v46 = any(&v45);
			if v46 {
				'b8: {
					v50 = fla(cx.fp as u64 + 10240, 248);
					v51 = (l64(a0)[first(&v45)] as u64);
					v53 = eq64(a0, splat64(v51 as u64));
					v54 = bic_r(v45, v53);
					v55 = any(&v54);
					if v55 {
						i6b78d0161aa132ad(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, splat64(a2 as u64));
						v63 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					} else {
						i4a93b96dbfff435d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v51, a2);
						v67 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					}
				}
				'b15: {
					v70 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v50);
					v71 = bsl_r(v45, v70, splat(0u32 as u32));
					v73 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
					v79 = (((a2.wrapping_add(((((((v73 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v80 = bsl_r(v45, splat(v79 as u32), splat(0u32 as u32));
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v71)[last(&v45)] as u32));
					(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned((words1(v80)[last(&v45)] as u32));
					v85 = a2.wrapping_add(368u64);
					v87 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v93 = (((a2.wrapping_add(((((((v87 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v93);
					v95 = a2.wrapping_add(376u64);
					v96 = lda_u64(a1, v45);
					v98 = lda_u64(add64(v96, splat64(40u64 as u64)), v45);
					(((v95 as u64)) as *mut u64).write_unaligned((l64(v98)[last(&v45)] as u64));
					v100 = a2.wrapping_add(384u64);
					v101 = lda_u64(a1, v45);
					v103 = lda_u64(add64(v101, splat64(40u64 as u64)), v45);
					v104 = add64(a0, splat64(208u64 as u64));
					v105 = lda_u32(v104, v45);
					v107 = cne_r(v105, splat(4294967295u32 as u32));
					v108 = and_r(v45, v107);
					v109 = bic_r(v45, v107);
					v110 = any(&v108);
					if v110 {
						v112 = lda_u32(v104, v108);
						v113 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v108, a0, v112);
						v115 = lda_u64(add64(v113, splat64(384u64 as u64)), v108);
						v118 = v115;
						break 'b15;
					} else {
						v118 = splat64(v25 as u64);
						break 'b15;
					}
				}
				(((v100 as u64)) as *mut u64).write_unaligned((l64(add64(v103, bsl_w(v109, splat64(0u64 as u64), v118)))[last(&v45)] as u64));
				(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
				(v58, v59) = (v71, v80);
				break 'b7;
			} else {
				(v58, v59) = (splat(0u32 as u32), splat(0u32 as u32));
				break 'b7;
			}
		}
		if ((a3 == 0u64)) {
			return ;
		} else {
			'b16: {
				(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
				v128 = a3.wrapping_add(328u64);
				(((v128 as u64)) as *mut u64).write_unaligned((l64(cat_w(v42, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v131 = a3.wrapping_add(336u64);
				v132 = lda_u64(a1, v15);
				v134 = lda_u32(add64(v132, splat64(0u64 as u64)), v15);
				(((v131 as u64)) as *mut u64).write_unaligned((l64(cat_w(v134, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v137 = a3.wrapping_add(344u64);
				(((v137 as u64)) as *mut u64).write_unaligned((l64(cat_w(v58, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v140 = a3.wrapping_add(352u64);
				(((v140 as u64)) as *mut u64).write_unaligned((l64(cat_w(v59, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v143 = a3.wrapping_add(360u64);
				v144 = bic_r(v15, v44);
				if v46 {
					v147 = lda_u32(add64(a0, splat64(208u64 as u64)), v45);
					v148 = add_r(v58, v59);
					v149 = (words1(v147)[first(&v45)] as u32);
					v150 = (words1(v148)[first(&v45)] as u32);
					v151 = ia11bc9965156e1fa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, v149, v150);
					v154 = v151;
					break 'b16;
				} else {
					v154 = splat(v20 as u32);
					break 'b16;
				}
			}
			(((v143 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v144, splat(0u32 as u32), v154), R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v158 = a3.wrapping_add(368u64);
			v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
			v162 = lda_u32(add64(v160, splat64(336u64 as u64)), v15);
			v164 = lda_u32(add64(v160, splat64(332u64 as u64)), v15);
			v166 = clt_r(v162, v164);
			v167 = bic_r(v15, v166);
			(((v158 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v167, v164, v162), R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			return ;
		}
	} else {
		ic9d48b58d036042b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, v29, v33, a2, a3);
		return ;
	}
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd835e18f4380bfa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v11 = ie864e49613b1bd28(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ie864e49613b1bd28(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd8adea56ba3f0b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v218: u64;
	let mut v220: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: u32;
	let mut v231: u32;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v244: R<1>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v254: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v297: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v274: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v312: u32;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v287: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v380: R<1>;
	let mut v386: R<1>;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v400: R<1>;
	let mut v402: R<1>;
	v15 = k;
	v62 = (l64(a3)[first(&v15)] as u64);
	v64 = eq64(a3, splat64(v62 as u64));
	v65 = bic_r(v15, v64);
	v66 = any(&v65);
	if v66 {
		v68 = (cx.fp as u64 + 7936);
		v69 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v71 = (cx.fp as u64 + 45056);
		{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v69 as u64) as *mut u8, 176); }
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
		v74 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v15, v76);
		v78 = bic_r(v15, v77);
		v79 = any(&v78);
		if v79 {
			'b7: {
				v83 = (words1(v74)[first(&v78)] as u32);
				v84 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v78, a5, a3, v83);
				v86 = lda_u32(add64(a3, splat64(12u64 as u64)), v78);
				v91 = bsl_w(v78, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v74, v86), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v78);
				v97 = bsl_w(v78, add64(splat64(a2 as u64), cat_w(mul_r(v74, v93), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v103 = mul64(cat_w(mul_r(v74, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v78, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v78, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v84), splat(8u32 as u32)), a28);
				v111 = lda_u32(a3, v78);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v78);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v78, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v78, v136);
			v138 = orr_r(v77, v137);
			v139 = bic_r(v78, v138);
			v140 = any(&v139);
			if v140 {
				v143 = lda_u32(add64(v91, splat64(0u64 as u64)), v139);
				v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v143);
				v146 = lda_u32(add64(v91, splat64(8u64 as u64)), v139);
				v147 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v146);
				v149 = lda_u32(add64(v91, splat64(12u64 as u64)), v139);
				v150 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v149);
				v152 = lda_u32(add64(v91, splat64(52u64 as u64)), v139);
				v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v152);
				v155 = lda_u32(add64(v91, splat64(4u64 as u64)), v139);
				v156 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v155);
				v158 = lda_u32(add64(v91, splat64(16u64 as u64)), v139);
				v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v158);
				v160 = add64(v156, splat64(324u64 as u64));
				v161 = lda_u32(v160, v139);
				v168 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v161, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v139);
				v170 = cne_r(v168, splat(1610612737u32 as u32));
				v171 = and_r(v139, v170);
				v172 = orr_r(v138, v171);
				v173 = bic_r(v139, v172);
				v174 = any(&v173);
				if v174 {
					'b14: {
						v177 = lda_u32(v97, v173);
						v179 = lda_u32(add64(v97, splat64(12u64 as u64)), v173);
						v180 = lda_u32(v160, v173);
						v187 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v110), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v173);
						v188 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v187, v177);
						v189 = (words1(v177)[first(&v173)] as u32);
						v190 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v153, v156, v110, v189);
						v191 = (words1(v179)[first(&v173)] as u32);
						v192 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v153, v156, v110, v189, v191);
						v193 = fla(cx.fp as u64 + 22784, 48);
						v194 = add64(v91, splat64(56u64 as u64));
						v195 = lda_u32(v194, v173);
						v196 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v68, v195);
						v198 = lda_u32(add64(v91, splat64(60u64 as u64)), v173);
						v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v68, v198);
						v200 = fla(cx.fp as u64 + 24320, 48);
						v201 = (l64(v196)[first(&v173)] as u64);
						v203 = eq64(v196, splat64(v201 as u64));
						v204 = bic_r(v173, v203);
						v205 = (l64(v199)[first(&v173)] as u64);
						v207 = eq64(v199, splat64(v205 as u64));
						v208 = bic_r(v173, v207);
						v209 = orr_r(v204, v208);
						v210 = any(&v209);
						if v210 {
							v213 = (l64(v91)[first(&v173)] as u64);
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v213, v196, v199, 5u32, v191, 2u32);
							v215 = fla(cx.fp as u64 + 31232, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 31232), iota(0), 48), &v173, 48);
							break 'b14;
						} else {
							v218 = (l64(v91)[first(&v173)] as u64);
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v218, v201, v205, 5u32, v191, 2u32);
							v220 = (cx.fp as u64 + 31232);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v220 as u64); 8], &v173, 48);
							break 'b14;
						}
					}
					'b19: {
						cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v173, 48);
						v225 = cne_r(v190, splat(4294967295u32 as u32));
						v226 = and_r(v173, v225);
						v227 = bic_r(v173, v225);
						v228 = any(&v226);
						if v228 {
							'b20: {
								v230 = (words1(v177)[first(&v226)] as u32);
								v231 = (words1(v179)[first(&v226)] as u32);
								v232 = id6e11fa23a0671d4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v192, v230, v231);
								v236 = lda_u32(add64(v144, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v226);
								v237 = i4211d3e1f19cb927(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, splat64(v68 as u64), v153, v159, v232, v236, v190);
								v238 = mul_r(splat(4u32 as u32), v232);
								v244 = lda_u32(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v226);
								v247 = add64(v237, sx64(v244));
								v249 = lt64s(v247, splat64((0i64 as i64) as u64));
								v250 = and_r(v226, v249);
								v251 = any(&v250);
								if v251 {
									v256 = lda_u32(v194, v250);
									v257 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v250, v68, v256);
									{ let a = l64(add64(v257, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v250); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
									v260 = add64(v107, splat64(360u64 as u64));
									sta_u32(v260, v250, splat(((2147483648u32 | 3u32)) as u32));
									v263 = orr_r(v172, v250);
									v266 = v263;
									break 'b20;
								} else {
									v266 = v172;
									break 'b20;
								}
							}
							v267 = bic_r(v226, v266);
							v268 = any(&v267);
							if v268 {
								v274 = add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v238, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
								sta_u32(v274, v267, (lo::<1, 2>(v237)));
								v277 = eq64(v237, splat64((0i64 as i64) as u64));
								v278 = eq64(v247, splat64((0i64 as i64) as u64));
								v279 = and_r(v277, splat(1));
								v282 = ceq_r(v279, and_r(v278, splat(1)));
								v283 = and_r(v267, v282);
								v284 = any(&v283);
								if v284 {
									v287 = lda_u32(v160, v283);
									sta_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v287, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v283, splat(1879048190u32 as u32));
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
					}
					v254 = any(&v227);
					if v254 {
						'b29: {
							v297 = lda_u32(v160, v227);
							v304 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v110), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v227);
							v306 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v304.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v307 = v306;
							v308 = and_r(v227, v307);
							v309 = any(&v308);
							if v309 {
								v312 = (words1(v177)[first(&v308)] as u32);
								v313 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v308, v144, v153, v156, v110, v312);
								v315 = bsl_r(v308, cne_r(v313, splat(4294967295u32 as u32)), v306);
								v318 = v315;
								break 'b29;
							} else {
								v318 = v306;
								break 'b29;
							}
						}
						v319 = v318;
						v320 = and_r(v227, v319);
						v321 = any(&v320);
						if v321 {
							'b36: {
								v323 = (words1(v177)[first(&v320)] as u32);
								v324 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, v144, v153, v156, v110, v323);
								v325 = and_r(v192, splat(2147483647u32 as u32));
								v326 = (words1(v179)[first(&v320)] as u32);
								v327 = id6e11fa23a0671d4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v325, v323, v326);
								v328 = cne_r(v327, splat(4294967295u32 as u32));
								v330 = add_r(mul_r(v179, splat(8u32 as u32)), v325);
								v332 = lda_u32(add64(v153, splat64(324u64 as u64)), v320);
								v338 = lda_u32(add64(v153, cat_w(add_r(add_r(v332, mul_r(splat(128u32 as u32), v330)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
								v339 = cne_r(v338, splat(0u32 as u32));
								v340 = v339;
								v341 = and_r(v320, v340);
								v342 = fla(cx.fp as u64 + 22816, 48);
								v343 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
								v346 = and_r(v339, cne_r(v343, splat(0u32 as u32)));
								v347 = and_r(v320, v346);
								v348 = any(&v347);
								if v348 {
									'b37: {
										v351 = (words1(v177)[first(&v347)] as u32);
										v352 = (words1(v179)[first(&v347)] as u32);
										v353 = id6e11fa23a0671d4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v347, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v192, v351, v352);
										v357 = lda_u32(add64(v144, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v347);
										v358 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v347, splat64(v68 as u64), v153, v159, v353, v357, v324);
										v365 = lda_u32(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v353), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v347);
										v367 = cat_w(sub_r(splat(4294967295u32 as u32), v365), R([vdupq_n_u32(0); 1]));
										v368 = ceq_r(v358, splat(4294967295u32 as u32));
										v369 = v368;
										v370 = bic_r(v347, v369);
										v371 = any(&v370);
										if v371 {
											v380 = mul_r(splat(8u32 as u32), v324);
											v386 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v370);
											v392 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v370);
											v394 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v370, v68, v386, v358, sub_r(v392, splat(1u32 as u32)));
											v396 = bsl_r(v370, lt64s(v394, v367), v368);
											v399 = v396;
											break 'b37;
										} else {
											v399 = v368;
											break 'b37;
										}
									}
									v400 = bsl_r(v347, v399, splat(if false { u32::MAX } else { 0 }));
									v374 = v400;
									break 'b36;
								} else {
									v374 = splat(if false { u32::MAX } else { 0 });
									break 'b36;
								}
							}
							v376 = orr_r(v328, v374);
							v377 = and_r(v320, v376);
							v378 = any(&v377);
							if v378 {
								v402 = lda_u32(v160, v377);
								sta_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v402, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v377, splat(1879048191u32 as u32));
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
				return ;
			}
		} else {
			return ;
		}
	} else {
		i746a54f1fd0aad82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, a0, a1, a2, v62, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda1526ffeb8d6a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb5c3553787545e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55808);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v125, v126, true);
					v128 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v157 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v158 = fla(cx.fp as u64 + 33808, 64);
				v159 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
				v160 = fla(cx.fp as u64 + 33812, 64);
				v161 = ld_u32(((cx.fp as u64 + 33812)) as *const u8, iota(0), 64);
				v162 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v163 = (((cx.fp as u64 + 33808).wrapping_add(first(&v120) as u64 * 64)) as *const u32).read_unaligned();
				i100a31d183f601a6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v120, v123, v156, 12u32, v157, v163, v161, v162, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		icc0adcad88cc4b2e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide222302c64a5a83(cx: Cx) {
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
	i1c80233016def458(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide5265b217bf6441(cx: Cx) {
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
	i17e2f34f7dc34b5f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide6e963de5a95280(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v58: R<1>;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, splat(a5 as u32));
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a0, splat(a1 as u32), a2, v30);
							v47 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a3, a4, v30);
							v49 = ne64(v46, v47);
							v50 = and_r(v42, v49);
							v51 = bsl_r(v50, splat(if false { u32::MAX } else { 0 }), v31);
							v52 = orr_r(v32, v50);
							v53 = bic_r(v42, v52);
							v54 = any(&v53);
							if v54 {
								v58 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v35, v36) = (v52, v51);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i5663e33656544512(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide7941ab19bb978f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v51: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<2>;
	let mut v186: u64;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u64;
	let mut v202: bool;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v259: R<1>;
	let mut v262: u32;
	let mut v263: u64;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: u32;
	let mut v278: u64;
	v11 = k;
	v51 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 43520);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v143, v63, v148);
				v150 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v143, splat64(v124 as u64), splat64(v149 as u64), splat64(v127 as u64), v91, v137, 1u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = fla(cx.fp as u64 + 21248, 48);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = fla(cx.fp as u64 + 22784, 48);
						v172 = splat(if ((v162 == v162)) { u32::MAX } else { 0 });
						v173 = bic_r(v155, v172);
						v175 = splat(if ((v165 == v165)) { u32::MAX } else { 0 });
						v176 = bic_r(v155, v175);
						v177 = orr_r(v173, v176);
						v178 = any(&v177);
						if v178 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v77, splat64(v162 as u64), splat64(v165 as u64), 8u32, v167, v169);
							v182 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v155, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v77, v162, v165, 8u32, v167, v169);
							v186 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v186 as u64); 8], &v155, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v155, 48);
						v190 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v124 as u64), splat64(v127 as u64), v91, v137);
						v191 = v190;
						v192 = and_r(v155, v191);
						v193 = bic_r(v155, v191);
						v194 = any(&v192);
						if v194 {
							v197 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v192, v63, v197);
							v201 = v198;
							break 'b20;
						} else {
							v201 = v51;
							break 'b20;
						}
					}
					'b23: {
						v202 = any(&v193);
						if v202 {
							v205 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v193, v63, v205);
							v207 = bsl_w(v193, splat64(v206 as u64), splat64(v201 as u64));
							v210 = v207;
							break 'b23;
						} else {
							v210 = splat64(v201 as u64);
							break 'b23;
						}
					}
					v211 = and_r(v136, splat(268435455u32 as u32));
					v212 = v77.wrapping_add(8u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v213);
					v215 = v77.wrapping_add(12u64);
					v216 = (((v215 as u64)) as *const u32).read_unaligned();
					v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v216);
					v218 = (((v147 as u64)) as *const u32).read_unaligned();
					v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v218);
					v220 = (((v160 as u64)) as *const u32).read_unaligned();
					v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v220);
					v222 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v214 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v221 as u64), v159, splat64(v127 as u64), v91, v150, 1u32);
					v223 = (((v212 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v223);
					v225 = (((v215 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v225);
					v227 = (((v147 as u64)) as *const u32).read_unaligned();
					v228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v227);
					v229 = (((v160 as u64)) as *const u32).read_unaligned();
					v230 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, v63, v229);
					v231 = i46866eddeeec4edb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v224 as u64), splat64(v226 as u64), splat64(v228 as u64), splat64(v230 as u64), v159, splat64(v127 as u64), v91, v150, 1u32, v210, v211);
					v232 = add_r(v211, v231);
					(v234, v235) = (v155, v232);
					'l24: loop {
						'b29: {
							v236 = any(&v234);
							if v236 {
								v248 = clt_r(v235, add_r(v211, v222));
								v249 = and_r(v234, v248);
								v250 = any(&v249);
								if v250 {
									i1f0b86cc40d4eab9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v249, v210, v235);
									v254 = bic_r(v249, v154);
									v255 = any(&v254);
									if v255 {
										v259 = bsl_r(v254, add_r(v235, splat(1u32 as u32)), v235);
										(v234, v235) = (v254, v259);
										continue 'l24;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						'b34: {
							v239 = and_r(splat(if true { u32::MAX } else { 0 }), ceq_r(v190, R([vdupq_n_u32(0); 1])));
							v241 = and_r(v239, cne_r(v231, splat(0u32 as u32)));
							v242 = v241;
							v243 = and_r(v155, v242);
							v244 = any(&v243);
							if v244 {
								v262 = (((v160 as u64)) as *const u32).read_unaligned();
								v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v243, v63, v262);
								iaa413c4b41817da7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v243, splat64(v263 as u64), 328u32, v231);
								break 'b34;
							} else {
								break 'b34;
							}
						}
						'b37: {
							if v244 {
								v268 = i2dab693a29693b4f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v243, splat64(v124 as u64), v150);
								v269 = bsl_r(v243, v268, v241);
								v272 = v269;
								break 'b37;
							} else {
								v272 = v241;
								break 'b37;
							}
						}
						v273 = v272;
						v274 = and_r(v155, v273);
						v275 = any(&v274);
						if v275 {
							v277 = (((v160 as u64)) as *const u32).read_unaligned();
							v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v274, v63, v277);
							iaa413c4b41817da7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v274, splat64(v278 as u64), 376u32, v231);
							return ;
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

/// `consolidate_segments_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide7e5f8356516e0f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 216);
				v21 = fla(cx.fp as u64 + 14336, 216);
				v22 = any(&v12);
				if v22 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v1, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v1, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v1, 216);
				v37 = fla(cx.fp as u64 + 21248, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7636, 216);
				v42 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v43 = fla(cx.fp as u64 + 23296, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, splat(v59 as u32));
			v61 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
			v26 = v61;
			break 'b5;
		} else {
			v24 = i929d6d1e315670f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}


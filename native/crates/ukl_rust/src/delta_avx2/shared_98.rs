//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5bdd3a5f0dd8bc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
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
		v16 = (l64(a0)[first(&v3)] as u64);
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
			v68 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d40b1f59d4dba5(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6321c005b39f43e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v54: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u64;
	let mut v206: bool;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v264: R<1>;
	let mut v267: u32;
	let mut v268: u64;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v282: u32;
	let mut v283: u64;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: u32;
	let mut v306: u64;
	v12 = k;
	v42 = 0u32;
	v54 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64 + 7936);
	v68 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64 + 43520);
	{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v68 as u64) as *mut u8, 176); }
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v67 as u64) as *mut u8, 176); }
	v73 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v12, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v12, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v12, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v12, v112);
		v114 = bic_r(v12, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v114, v67, v130);
			v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v95), splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v114, v137), 1);
			v141 = (((v84 as u64)) as *const u32).read_unaligned();
			v144 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v145 = and_r(v114, v144);
			v146 = orr_r(v113, v145);
			v147 = bic_r(v114, v146);
			v148 = any(&v147);
			if v148 {
				v151 = v81.wrapping_add(20u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v147, v67, v152);
				v154 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v147, splat64(v128 as u64), splat64(v153 as u64), splat64(v131 as u64), v95, v141, 2u32);
				v156 = ceq_r(v154, splat(4294967295u32 as u32));
				v157 = and_r(v147, v156);
				v158 = orr_r(v146, v157);
				v159 = bic_r(v147, v158);
				v160 = any(&v159);
				if v160 {
					'b17: {
						v163 = fla(cx.fp as u64 + 21248, 48);
						v164 = v81.wrapping_add(24u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v165);
						v168 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v168);
						v171 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v173 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v174 = fla(cx.fp as u64 + 22784, 48);
						v176 = splat(if ((v166 == v166)) { u32::MAX } else { 0 });
						v177 = bic_r(v159, v176);
						v179 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
						v180 = bic_r(v159, v179);
						v181 = orr_r(v177, v180);
						v182 = any(&v181);
						if v182 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v81, splat64(v166 as u64), splat64(v169 as u64), 8u32, v171, v173);
							v186 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v159, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v81, v166, v169, 8u32, v171, v173);
							v190 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v190 as u64); 8], &v159, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v159, 48);
						v194 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v128 as u64), splat64(v131 as u64), v95, v141);
						v195 = v194;
						v196 = and_r(v159, v195);
						v197 = bic_r(v159, v195);
						v198 = any(&v196);
						if v198 {
							v201 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v196, v67, v201);
							v205 = v202;
							break 'b20;
						} else {
							v205 = v54;
							break 'b20;
						}
					}
					'b23: {
						v206 = any(&v197);
						if v206 {
							v209 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v197, v67, v209);
							v211 = bsl_w(v197, splat64(v210 as u64), splat64(v205 as u64));
							v214 = v211;
							break 'b23;
						} else {
							v214 = splat64(v205 as u64);
							break 'b23;
						}
					}
					v215 = and_r(v140, splat(268435455u32 as u32));
					v216 = v81.wrapping_add(8u64);
					v217 = (((v216 as u64)) as *const u32).read_unaligned();
					v218 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v217);
					v219 = v81.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v220);
					v222 = (((v151 as u64)) as *const u32).read_unaligned();
					v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v222);
					v224 = (((v164 as u64)) as *const u32).read_unaligned();
					v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v224);
					v226 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v218 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v225 as u64), v163, splat64(v131 as u64), v95, v154, 2u32);
					v227 = (((v216 as u64)) as *const u32).read_unaligned();
					v228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v227);
					v229 = (((v219 as u64)) as *const u32).read_unaligned();
					v230 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v229);
					v231 = (((v151 as u64)) as *const u32).read_unaligned();
					v232 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v231);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v233);
					v235 = i46866eddeeec4edb(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v228 as u64), splat64(v230 as u64), splat64(v232 as u64), splat64(v234 as u64), v163, splat64(v131 as u64), v95, v154, 2u32, v214, v215);
					v236 = add_r(v215, v235);
					(v238, v239) = (v159, v236);
					'l24: loop {
						'b29: {
							v240 = any(&v238);
							if v240 {
								v253 = clt_r(v239, add_r(v215, v226));
								v254 = and_r(v238, v253);
								v255 = any(&v254);
								if v255 {
									i1f0b86cc40d4eab9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v254, v214, v239);
									v259 = bic_r(v254, v158);
									v260 = any(&v259);
									if v260 {
										v264 = bsl_r(v259, add_r(v239, splat(1u32 as u32)), v239);
										(v238, v239) = (v259, v264);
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
							v242 = bsl_r(v159, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
							v243 = ceq_r(v194, R([vdupq_n_u32(0); 1]));
							v244 = and_r(v242, v243);
							v246 = and_r(v244, cne_r(v235, splat(0u32 as u32)));
							v247 = v246;
							v248 = and_r(v159, v247);
							v249 = any(&v248);
							if v249 {
								v267 = (((v164 as u64)) as *const u32).read_unaligned();
								v268 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v248, v67, v267);
								iaa413c4b41817da7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v248, splat64(v268 as u64), 328u32, v235);
								break 'b34;
							} else {
								break 'b34;
							}
						}
						'b37: {
							if v249 {
								v273 = i2dab693a29693b4f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v248, splat64(v128 as u64), v154);
								v274 = bsl_r(v248, v273, v246);
								v277 = v274;
								break 'b37;
							} else {
								v277 = v246;
								break 'b37;
							}
						}
						'b40: {
							v278 = v277;
							v279 = and_r(v159, v278);
							v280 = any(&v279);
							if v280 {
								v282 = (((v164 as u64)) as *const u32).read_unaligned();
								v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v279, v67, v282);
								iaa413c4b41817da7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v279, splat64(v283 as u64), 376u32, v235);
								break 'b40;
							} else {
								break 'b40;
							}
						}
						'b43: {
							v288 = bsl_r(v159, v243, splat(if true { u32::MAX } else { 0 }));
							v289 = and_r(v159, v288);
							v290 = bic_r(v159, v288);
							v291 = any(&v289);
							if v291 {
								v293 = (((v151 as u64)) as *const u32).read_unaligned();
								v294 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v289, v67, v293);
								v295 = i0fddafa84c1aa18d(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v289, splat64(v67 as u64), splat64(v128 as u64), splat64(v294 as u64), v163, splat64(v131 as u64), v95, v154);
								v298 = v295;
								break 'b43;
							} else {
								v298 = splat(v42 as u32);
								break 'b43;
							}
						}
						v299 = bsl_r(v290, splat(0u32 as u32), v298);
						v301 = cne_r(v299, splat(0u32 as u32));
						v302 = and_r(v159, v301);
						v303 = any(&v302);
						if v303 {
							v305 = (((v164 as u64)) as *const u32).read_unaligned();
							v306 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v302, v67, v305);
							iaa413c4b41817da7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v302, splat64(v306 as u64), 336u32, v299);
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

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id654da8e66979252(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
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


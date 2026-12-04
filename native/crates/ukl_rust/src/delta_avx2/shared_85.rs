//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80e825b52be1b8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: i64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v230: R<2>;
	let mut v234: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v251: u64;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v3 = k;
	v7 = 0u32;
	v12 = 0i64;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = add64(a0, splat64(332u64 as u64));
			v30 = lda_u32(v29, v3);
			v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v30); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v32 = lda_u32(v29, v3);
			v34 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
			v35 = lda_u32(v29, v3);
			v37 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
			v38 = fla(cx.fp as u64 + 12288, 32);
			v39 = add64(a0, splat64(240u64 as u64));
			v40 = fla(cx.fp as u64 + 13312, 32);
			v41 = (l64(v39)[first(&v3)] as u64);
			v43 = eq64(v39, splat64(v41 as u64));
			v44 = bic_r(v3, v43);
			v45 = any(&v44);
			if v45 {
				icb69d7572a82ac9f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v39, v37, v34);
				v50 = fla(cx.fp as u64 + 26624, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 26624), &v3, 32);
				break 'b5;
			} else {
				i4ffd8a49b7c823f5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v41, v37, v34);
				v54 = fla(cx.fp as u64 + 26624, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 26624), &v3, 32);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v3, 32);
		v58 = mul_r(v31, splat(128u32 as u32));
		v59 = fla(cx.fp as u64 + 12308, 32);
		v60 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
		v61 = add_r(v58, splat(128u32 as u32));
		v63 = clt_r(v60, v61);
		v64 = bic_r(v3, v63);
		v65 = bsl_r(v64, v61, v60);
		v67 = cge_r(v58, v65);
		v68 = and_r(v3, v67);
		v69 = bic_r(v3, v68);
		v70 = any(&v69);
		if v70 {
			'b10: {
				v72 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, splat(0u32 as u32));
				v73 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v75 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, sub_r(v73, splat(1u32 as u32)));
				v76 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v77 = ieb5cfe92662c9765(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, v72, v75, v76);
				v78 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v80 = cgt_r(v58, splat(0u32 as u32));
				v81 = and_r(v69, v80);
				v82 = bic_r(v69, v80);
				v83 = any(&v81);
				if v83 {
					v87 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, a0, v38, sub_r(v58, splat(1u32 as u32)));
					v90 = v87;
					break 'b10;
				} else {
					v90 = splat64(v12 as u64);
					break 'b10;
				}
			}
			v91 = bsl_w(v82, splat64((0i64 as i64) as u64), v90);
			v92 = fla(cx.fp as u64 + 16128, 16);
			v93 = fla(cx.fp as u64 + 21504, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 21512, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v98 = fla(cx.fp as u64 + 22016, 16);
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 21504), &v69, 16);
			v100 = fla(cx.fp as u64 + 16640, 16);
			cpyb((cx.fp as u64 + 16640), (cx.fp as u64 + 22016), &v69, 16);
			cpyb((cx.fp as u64 + 16128), (cx.fp as u64 + 16640), &v69, 16);
			v103 = fla(cx.fp as u64 + 17152, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(0u64 as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v69, splat64(v78 as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 21504), &v69, 16);
			v107 = fla(cx.fp as u64 + 17664, 16);
			cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 22016), &v69, 16);
			cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 17664), &v69, 16);
			(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v69, v58, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v78 as u64), splat64(v12 as u64), v91, splat(v7 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v120 = any(&v111);
					if v120 {
						v179 = clt_r(v112, v65);
						v180 = and_r(v111, v179);
						v181 = any(&v180);
						if v181 {
							'b19: {
								v184 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, a0, v38, v112);
								v186 = lt64s(v184, v113);
								v187 = and_r(v180, v186);
								v188 = bic_r(v180, v186);
								v190 = bsl_w(v188, v113, bsl_w(v187, v184, v114));
								v191 = bsl_w(v180, v190, v113);
								v193 = lt64s(v115, v184);
								v194 = and_r(v180, v193);
								v195 = bic_r(v180, v193);
								v197 = bsl_w(v195, v115, bsl_w(v194, v184, v116));
								v198 = bsl_w(v180, v197, v115);
								v199 = ceq_r(v112, splat(0u32 as u32));
								v202 = orr_r(v199, ne64(v184, v117));
								v203 = and_r(v180, v202);
								v204 = bic_r(v180, v202);
								v206 = bsl_r(v204, splat(0u32 as u32), bsl_r(v203, splat(1u32 as u32), v118));
								v208 = bsl_r(v180, add_r(v119, v206), v119);
								v209 = bsl_w(v180, v184, v117);
								v210 = fla(cx.fp as u64 + 18944, 16);
								v211 = fla(cx.fp as u64 + 19456, 16);
								ib324704c23c208c3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v184, v72, v112, v77);
								v213 = fla(cx.fp as u64 + 26112, 16);
								cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 26112), &v180, 16);
								cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 19456), &v180, 16);
								v216 = fla(cx.fp as u64 + 19968, 16);
								v217 = (l64(v92)[first(&v180)] as u64);
								v219 = eq64(v92, splat64(v217 as u64));
								v220 = bic_r(v180, v219);
								v221 = (l64(v210)[first(&v180)] as u64);
								v223 = eq64(v210, splat64(v221 as u64));
								v224 = bic_r(v180, v223);
								v225 = orr_r(v220, v224);
								v226 = any(&v225);
								if v226 {
									i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v92, v210);
									v230 = fla(cx.fp as u64 + 23040, 16);
									cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 23040), &v180, 16);
									break 'b19;
								} else {
									i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v217, v221);
									v234 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v234 as u64); 8], &v180, 16);
									break 'b19;
								}
							}
							'b22: {
								cpyb((cx.fp as u64 + 16128), (cx.fp as u64 + 19968), &v180, 16);
								v238 = fla(cx.fp as u64 + 20480, 16);
								v239 = (l64(v103)[first(&v180)] as u64);
								v241 = eq64(v103, splat64(v239 as u64));
								v242 = bic_r(v180, v241);
								v243 = orr_r(v242, v224);
								v244 = any(&v243);
								if v244 {
									ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v103, v210);
									v247 = fla(cx.fp as u64 + 23040, 16);
									cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 23040), &v180, 16);
									break 'b22;
								} else {
									i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v239, v221);
									v251 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), [(v251 as u64); 8], &v180, 16);
									break 'b22;
								}
							}
							cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 20480), &v180, 16);
							v255 = bic_r(v180, v68);
							v256 = any(&v255);
							if v256 {
								v259 = bsl_r(v255, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v255, v259, v191, v190, v198, v197, v209, v206, v208);
								continue 'l11;
							} else {
								(v122, v123, v124) = (v191, v198, v208);
								break 'b16;
							}
						} else {
							(v122, v123, v124) = (v113, v115, v119);
							break 'b16;
						}
					} else {
						(v122, v123, v124) = (v113, v115, v119);
						break 'b16;
					}
				}
				v125 = fla(cx.fp as u64 + 21504, 104);
				cpy(at((cx.fp as u64 + 21504), iota(0), 104), l64(v39), &v69, 104);
				v127 = fla(cx.fp as u64 + 21548, 104);
				v128 = ld_u32(((cx.fp as u64 + 21548)) as *const u8, iota(0), 104);
				v130 = add_r(mul_r(splat(2u32 as u32), v37), v34);
				v131 = fla(cx.fp as u64 + 21596, 104);
				v132 = ld_u32(((cx.fp as u64 + 21596)) as *const u8, iota(0), 104);
				v136 = add_r(v128, mul_r(add_r(mul_r(v130, v132), v31), splat(64u32 as u32)));
				v137 = lda_u64(v39, v69);
				sta_u64(add64(v137, cat_w(v136, R([vdupq_n_u32(0); 1]))), v69, v122);
				v141 = lda_u64(v39, v69);
				sta_u64(add64(v141, cat_w(add_r(v136, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v123);
				v146 = lda_u64(v39, v69);
				v149 = add64(v146, cat_w(add_r(v136, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
				v150 = ld_u64(((cx.fp as u64 + 16128)) as *const u8, iota(0), 16);
				sta_u64(v149, v69, v150);
				v152 = lda_u64(v39, v69);
				v155 = add64(v152, cat_w(add_r(v136, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v156 = fla(cx.fp as u64 + 16136, 16);
				v157 = ld_u64(((cx.fp as u64 + 16136)) as *const u8, iota(0), 16);
				sta_u64(v155, v69, v157);
				v159 = lda_u64(v39, v69);
				v162 = add64(v159, cat_w(add_r(v136, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
				v163 = ld_u64(((cx.fp as u64 + 17152)) as *const u8, iota(0), 16);
				sta_u64(v162, v69, v163);
				v165 = lda_u64(v39, v69);
				v168 = add64(v165, cat_w(add_r(v136, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
				v169 = fla(cx.fp as u64 + 17160, 16);
				v170 = ld_u64(((cx.fp as u64 + 17160)) as *const u8, iota(0), 16);
				sta_u64(v168, v69, v170);
				v172 = lda_u64(v39, v69);
				sta_u32(add64(v172, cat_w(add_r(v136, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v124);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2b33c37426046b1e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1);
		return ;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic81e8a3c5c8199a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 1]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8342f26131edb51(cx: Cx) {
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
	i2fe241d1a808fe86(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic83a5d3c3daa8ab0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = add64(a2, splat64(324u64 as u64));
				v30 = lda_u32(v29, v1);
				v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v38 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v37, splat(a4 as u32));
				v39 = (a5 == 6u32);
				if v39 {
					v49 = splat(if v39 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v46 = ibfae45c222d288eb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v38);
					v47 = cne_r(v46, splat(a5 as u32));
					v49 = v47;
					break 'b6;
				}
			}
			'b9: {
				v50 = v49;
				v51 = bic_r(v1, v50);
				v52 = any(&v51);
				if v52 {
					v54 = lda_u32(v29, v51);
					v61 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v54, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
					v62 = ic0cfca115ae16fff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v51, a0, a1, v61);
					v64 = bsl_r(v51, ceq_r(v62, R([vdupq_n_u32(0); 1])), v49);
					v67 = v64;
					break 'b9;
				} else {
					v67 = v49;
					break 'b9;
				}
			}
			v68 = v67;
			v69 = and_r(v1, v68);
			v70 = bic_r(v1, v69);
			v71 = bsl_r(v70, v38, splat(4294967295u32 as u32));
			v43 = v71;
			break 'b5;
		} else {
			v41 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic89b08e8532eff9b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i3b23b8233d50ec74(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i3b91dc058789d163(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a08abc31cbe018(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v63 as u32));
			v65 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v66 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v67 = add64(v65, splat64(12u64 as u64));
			v68 = lda_u32(v67, v3);
			v70 = cge_r(v68, v66);
			v71 = and_r(v3, v70);
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				v75 = mul_r(splat(16u32 as u32), v68);
				sta_u32(v67, v72, v75);
				v77 = add64(v65, splat64(16u64 as u64));
				v78 = lda_u32(v77, v72);
				sta_u32(v77, v72, eor_r(v78, splat(1u32 as u32)));
				v82 = bsl_r(v72, clt_r(v75, v66), splat(if false { u32::MAX } else { 0 }));
				v30 = v82;
				break 'b5;
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = ic69613501bbf492b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d0ba37f5260261(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d5decd25c695fd(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = and_r(v4, v17);
	v19 = add64(v13, splat64(96u64 as u64));
	v20 = fla(cx.fp as u64 + 12800, 64);
	cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 0).wrapping_add(96u64), iota(0), 248), &v18, 64);
	v22 = bic_r(v4, v18);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 7936, 64);
			v26 = fla(cx.fp as u64 + 84, 248);
			v27 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
			v28 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 248);
			v29 = fla(cx.fp as u64 + 15360, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words1(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words1(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 17408, 64);
			cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 15360), &v22, 64);
			v51 = fla(cx.fp as u64 + 9984, 64);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 17408), &v22, 64);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 9984), &v22, 64);
			v54 = fla(cx.fp as u64 + 200, 248);
			v55 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
			v56 = fla(cx.fp as u64 + 208, 248);
			v57 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
			v58 = add64(v55, v57);
			v59 = fla(cx.fp as u64 + 216, 248);
			v60 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
			v61 = fla(cx.fp as u64 + 224, 248);
			v62 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
			v63 = add64(v60, v62);
			v64 = fla(cx.fp as u64 + 192, 248);
			v65 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
			v67 = lt64(v58, v65);
			v68 = bic_r(v22, v67);
			v69 = bsl_w(v68, v65, v58);
			v70 = fla(cx.fp as u64 + 232, 248);
			v71 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v73 = lt64(v71, v69);
			v74 = and_r(v22, v73);
			v75 = bic_r(v22, v73);
			v76 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v77 = bsl_w(v75, v69, v76);
			v78 = fla(cx.fp as u64 + 240, 248);
			v79 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v80 = eq64(v79, v63);
			v81 = v80;
			v82 = and_r(v22, v81);
			v83 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v86 = and_r(v80, lt64(v83, v77));
			v87 = and_r(v22, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v87, 64);
				v113 = orr_r(v18, v87);
				v116 = v113;
				break 'b5;
			} else {
				v116 = v18;
				break 'b5;
			}
		}
		v117 = bic_r(v22, v116);
		v118 = any(&v117);
		if v118 {
			'b10: {
				v120 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
				v122 = eq64(v120, v58);
				v123 = and_r(v117, v122);
				v124 = any(&v123);
				if v124 {
					{ let i = words1(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v123, 64);
					v147 = orr_r(v116, v123);
					v150 = v147;
					break 'b10;
				} else {
					v150 = v116;
					break 'b10;
				}
			}
			v151 = bic_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				'b15: {
					v154 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
					v155 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v156 = eq64(v154, v155);
					v157 = v156;
					v158 = and_r(v151, v157);
					v159 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v160 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					v163 = and_r(v156, lt64(v159, v160));
					v164 = and_r(v151, v163);
					v165 = any(&v164);
					if v165 {
						{ let i = words1(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v164, 64);
						v189 = orr_r(v150, v164);
						v192 = v189;
						break 'b15;
					} else {
						v192 = v150;
						break 'b15;
					}
				}
				v193 = bic_r(v151, v192);
				v194 = any(&v193);
				if v194 {
					{ let i = words1(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v193, 64);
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

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93683dba4472000(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28416, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = fla(cx.fp as u64 + 25164, 104);
			v103 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v104 = mul_r(splat(2u32 as u32), v103);
			v105 = fla(cx.fp as u64 + 25180, 104);
			v106 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v108 = bsl_r(v101, mul_r(v104, v106), splat(0u32 as u32));
			v30 = v108;
			break 'b5;
		} else {
			v28 = i90f9b2678d9c799e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic953aaad5563e915(cx: Cx) {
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
	ie7951df812d19641(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic957bdc685004f76(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95f4a92d04dfbd1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98f07ca2db0ebae(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v119: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v135: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v149: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v217: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(splat(a1 as u32), and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = i839bbb3deefff09d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				if ((((((v83 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v95 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
						v96 = bsl_r(v68, v95, splat(0u32 as u32));
						v98 = bsl_w(v68, cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v102 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v68, splat(v102 as u32), splat(0u32 as u32));
						v107 = cne_r(and_r(ceq_r(v103, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v108 = and_r(v68, v107);
						v109 = bic_r(v68, v107);
						v110 = bsl_w(v108, v98, splat64(0u64 as u64));
						v111 = any(&v109);
						if v111 {
							'b17: {
								v125 = cne_r(and_r(ceq_r(v103, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v126 = and_r(v109, v125);
								v127 = bic_r(v109, v125);
								v130 = bsl_w(v126, sx64(v96), splat64(0u64 as u64));
								v131 = any(&v127);
								if v131 {
									'b19: {
										v141 = bsl_r(v127, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v144 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v141), 1);
										v145 = bsl_r(v127, v144, splat(0u32 as u32));
										if v131 {
											(v151, v152, v153, v154, v155, v156, v157, v158) = (v127, splat(0u32 as u32), v145, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v152, v153), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v151, v162);
													v164 = bic_r(v151, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(sub_r(v153, v152).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v175 = bsl_r(v163, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v154);
														v177 = add_r(add_r(v141, v175), splat(8u32 as u32));
														v180 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v177), 1);
														v182 = and_r(cle_r(v180, a3), splat(1));
														v183 = add_r(v173, splat(1u32 as u32));
														v185 = cne_r(v182, splat((0i64 as i32) as u32));
														v186 = and_r(v163, v185);
														v187 = bic_r(v163, v185);
														v189 = bsl_r(v187, v152, bsl_r(v186, v183, v155));
														v191 = bsl_r(v187, v173, bsl_r(v186, v153, v156));
														v192 = bsl_r(v163, v189, v152);
														v193 = bsl_r(v163, v191, v153);
														(v196, v197, v198, v199, v200) = (v192, v193, v175, v189, v191);
														break 'b24;
													} else {
														(v196, v197, v198, v199, v200) = (v152, v153, v154, v155, v156);
														break 'b24;
													}
												}
												v201 = bsl_r(v164, v196, v157);
												v202 = orr_r(v158, v164);
												v203 = bic_r(v151, v202);
												v204 = any(&v203);
												if v204 {
													(v151, v152, v153, v154, v155, v156, v157, v158) = (v203, v196, v197, v198, v199, v200, v201, v202);
													continue 'l18;
												} else {
													v167 = v201;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v131 {
										v210 = add_r(add_r(v141, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v210), 1);
										v217 = bsl_w(v127, orr_r(shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v98), v130);
										v148 = v217;
										break 'b17;
									} else {
										v148 = v130;
										break 'b17;
									}
								} else {
									v148 = v130;
									break 'b17;
								}
							}
							v149 = bsl_w(v109, v148, v110);
							v134 = v149;
							break 'b14;
						} else {
							v134 = v110;
							break 'b14;
						}
					}
					v135 = bsl_w(v68, v134, splat64(0u64 as u64));
					v118 = v135;
					break 'b11;
				} else {
					v115 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
					v116 = bsl_w(v68, v115, splat64(0u64 as u64));
					v118 = v116;
					break 'b11;
				}
			}
			v119 = bsl_w(v68, v118, v78);
			v91 = v119;
			break 'b8;
		} else {
			v91 = v78;
			break 'b8;
		}
	}
	return v91;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b414e5aa5ca8b3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	v2 = k;
	v17 = (l64(a0)[first(&v2)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a1)[first(&v2)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v2)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(228u64 as u64));
		v34 = lda_u32(v33, v2);
		v35 = add_r(v34, splat(1u32 as u32));
		v36 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v37 = lda_u32(v33, v2);
		v38 = add_r(v37, splat(1u32 as u32));
		v39 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v40 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v2, a0, a2, v36);
		v41 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v2, a0, a2, v36);
		v45 = lda_u32(add64(a0, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v54 = add64(a2, splat64(220u64 as u64));
			v55 = lda_u32(v54, v49);
			(v58, v59, v60) = (v49, splat(0u32 as u32), v55);
			'l5: loop {
				'b10: {
					v61 = any(&v58);
					if v61 {
						v81 = clt_r(v59, v60);
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							v87 = R(core::array::from_fn(|r| vshlq_u32(add_r(v59, v60).0[r], vdupq_n_s32(-1))));
							v88 = lda_u64(a1, v82);
							v89 = lda_u32(v54, v82);
							v96 = lda_u32(add64(v88, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v36, v89), v87))), R([vdupq_n_u32(0); 1]))), v82);
							v97 = lda_u64(a1, v82);
							v99 = lda_u32(add64(a1, splat64(20u64 as u64)), v82);
							v104 = lda_u64(add64(v97, cat_w(add_r(v99, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v82);
							v105 = lo::<1, 2>(v104);
							v106 = lda_u32(v33, v82);
							v110 = clt_r(and_r(v105, sub_r(v106, splat(1u32 as u32))), v39);
							v111 = and_r(v82, v110);
							v112 = bic_r(v82, v110);
							v114 = bsl_r(v111, add_r(v87, splat(1u32 as u32)), v59);
							v115 = bsl_r(v112, v87, v60);
							v116 = bic_r(v82, v48);
							(v58, v59, v60) = (v116, v114, v115);
							continue 'l5;
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				v63 = add_r(v40, splat(32u32 as u32));
				v66 = cat_w(and_r(v63, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v69 = lda_u32(add64(a0, cat_w(v63, R([vdupq_n_u32(0); 1]))), v49);
				v73 = lo::<1, 2>(add64(v66, mul64(sx64(v69), splat64((4i64 as i64) as u64))));
				sta_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v49, v59);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib5eec9fc9143a33b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3, a4);
		return ;
	}
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9bad34c5a8aefbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 7424, 208);
		v8 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
		v10 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
		v13 = fla(cx.fp as u64 + 20736, 64);
		v14 = a1.wrapping_add(4u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
		v17 = fla(cx.fp as u64 + 7628, 208);
		v18 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v19 = fla(cx.fp as u64 + 22784, 64);
		v21 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v16 as u64), v18);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
	v34 = (((v14 as u64)) as *const u32).read_unaligned();
	v35 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v34);
	v36 = i04899f29c4251e59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v36;
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37ae8683b7f92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i6765f4b30983cc3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica08367724982753(cx: Cx) {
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
	i70dcc3e97a7d8dd8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica1cf136afd560c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `part_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica28bc8428adf3f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = i72781c187f932e8d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = ib446e9ecd5411034(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica3338491711d6c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7b64082a9ba37ccc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica4a2157465c30f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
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
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica69ee66a7f473ce(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6d3a85eb4d3122(cx: Cx) {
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
	i32ae7ff6303ad457(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica87b559975af0f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v25: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v67: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v79: bool;
	let mut v77: bool;
	let mut v115: u32;
	let mut v80: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v84: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v97: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v109: bool;
	let mut v107: bool;
	let mut v110: bool;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		if ((0u32 <= a3)) {
			(v20, v21, v22, v23, v24, v25) = (v4, 0u32, v12, v12, v17, v13);
			'l3: loop {
				'b9: {
					v27 = (((base_on(&v20, (a0.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
					v32 = (((base_on(&v20, (a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = if any(&v20) { v32 } else { v22 };
					v35 = (((base_on(&v20, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v40 = (((base_on(&v20, (a0.wrapping_add(((v35.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v41 = if any(&v20) { v40 } else { v23 };
					v45 = (((base_on(&v20, (a0.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v46 = any(&v20);
					if v46 {
						'b12: {
							v67 = (1u32 < v45);
							if v67 {
								'b15: {
									v70 = (v21 < a3);
									if v70 {
										v79 = v70;
										break 'b15;
									} else {
										v77 = if any(&v20) { ((1u32 < a4)) } else { v70 };
										v79 = v77;
										break 'b15;
									}
								}
								v80 = if any(&v20) { v79 } else { v67 };
								v73 = v80;
								break 'b12;
							} else {
								v73 = v67;
								break 'b12;
							}
						}
						if v73 {
							(v55, v56, v57, v58) = (v20, 1u32, v24, v25);
							'l20: loop {
								'b25: {
									v59 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, a0, a1, a2, v21, v56);
									if ((v59 == a5)) {
										v84 = if any(&v55) { false } else { v57 };
										v85 = orr_r(v58, v55);
										(v88, v89) = (v85, v84);
										break 'b25;
									} else {
										(v88, v89) = (v58, v57);
										break 'b25;
									}
								}
								v90 = bic_r(v55, v88);
								v91 = any(&v90);
								if v91 {
									v94 = if any(&v90) { v56.wrapping_add(1u32) } else { v56 };
									if v91 {
										'b34: {
											v97 = (v94 < v45);
											if v97 {
												'b35: {
													v100 = (v21 < a3);
													if v100 {
														v109 = v100;
														break 'b35;
													} else {
														v107 = if any(&v90) { ((v94 < a4)) } else { v100 };
														v109 = v107;
														break 'b35;
													}
												}
												v110 = if any(&v90) { v109 } else { v97 };
												v103 = v110;
												break 'b34;
											} else {
												v103 = v97;
												break 'b34;
											}
										}
										if v103 {
											(v55, v56, v57, v58) = (v90, v94, v89, v88);
											continue 'l20;
										} else {
											(v62, v63) = (v88, v89);
											break 'b9;
										}
									} else {
										(v62, v63) = (v88, v89);
										break 'b9;
									}
								} else {
									(v62, v63) = (v88, v89);
									break 'b9;
								}
							}
						} else {
							(v62, v63) = (v25, v24);
							break 'b9;
						}
					} else {
						(v62, v63) = (v25, v24);
						break 'b9;
					}
				}
				v64 = bic_r(v20, v62);
				v65 = any(&v64);
				if v65 {
					v115 = if any(&v64) { v21.wrapping_add(1u32) } else { v21 };
					if v65 {
						if ((v115 <= a3)) {
							(v20, v21, v22, v23, v24, v25) = (v64, v115, v33, v41, v63, v62);
							continue 'l3;
						} else {
							(v48, v49) = (v62, v63);
							break 'b4;
						}
					} else {
						(v48, v49) = (v62, v63);
						break 'b4;
					}
				} else {
					(v48, v49) = (v62, v63);
					break 'b4;
				}
			}
		} else {
			(v48, v49) = (v13, v17);
			break 'b4;
		}
	}
	v50 = bic_r(v4, v48);
	return (if any(&v50) { true } else { v49 });
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica996e10fa5389d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v53: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: u32;
	let mut v80: u32;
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
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v189: u32;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v238: R<2>;
	let mut v247: u64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v262: R<1>;
	let mut v260: R<1>;
	let mut v271: u32;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	v24 = k;
	v53 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (cx.fp as u64 + 7936);
	v71 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v73 = (cx.fp as u64 + 40960);
	{ let f = [(v73 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v71 as u64) as *mut u8, 176); }
	{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v70 as u64) as *mut u8, 176); }
	v76 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v80 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v24, v102);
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
		v113 = and_r(v24, v112);
		v114 = bic_r(v24, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				'b16: {
					v135 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v135);
					v138 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v138);
					v140 = fla(cx.fp as u64 + 20480, 16);
					v142 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v70, v142);
					v144 = fla(cx.fp as u64 + 24320, 16);
					zrob((cx.fp as u64 + 24320), &v130, 16);
					{ let i = words1(iota(0)); stj_u64(v130, splat64(v143 as u64), |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v147 = fla(cx.fp as u64 + 24328, 16);
					v149 = (((v143.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					{ let i = words1(iota(0)); stj_u32(v130, splat(v149 as u32), |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v151 = fla(cx.fp as u64 + 25088, 16);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 24320), &v130, 16);
					v153 = fla(cx.fp as u64 + 20992, 16);
					cpyb((cx.fp as u64 + 20992), (cx.fp as u64 + 25088), &v130, 16);
					cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 20992), &v130, 16);
					if v131 {
						(v158, v159, v160) = (splat(v53 as u32), 0u32, splat(v53 as u32));
						'l15: loop {
							v161 = fla(cx.fp as u64 + 21760, 24);
							v163 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v164 = bsl_r(v130, splat(v163 as u32), v158);
							v166 = add_r(sub_r(v164, splat(24u32 as u32)), splat(v159 as u32));
							v167 = fla(cx.fp as u64 + 22528, 24);
							i375e8dc25b19e6ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v139, v166);
							v169 = fla(cx.fp as u64 + 26624, 24);
							cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 26624), &v130, 24);
							cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 22528), &v130, 24);
							v172 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v161);
							v173 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v140, v161, v172);
							v177 = v136.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v159)) as u64)));
							v179 = ceq_r(v173, splat(4294967295u32 as u32));
							v180 = and_r(v130, v179);
							v181 = bic_r(v130, v179);
							v183 = bsl_r(v181, v173, bsl_r(v180, splat(0u32 as u32), v160));
							(((v177 as u64)) as *mut u32).write_unaligned((words1(v183)[last(&v130)] as u32));
							if v131 {
								v189 = v159.wrapping_add(1u32);
								if v131 {
									if ((v189 < 24u32)) {
										(v158, v159, v160) = (v164, v189, v183);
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
				'b24: {
					if v131 {
						(v197, v198, v199) = (0u32, splat(v53 as u32), splat(v53 as u32));
						'l23: loop {
							'b31: {
								if ((v197 != 0u32)) {
									if ((v197 != 111u32)) {
										'b36: {
											v238 = fla(cx.fp as u64 + 22016, 24);
											if ((v197 < 111u32)) {
												v257 = bsl_r(v130, splat(v197.wrapping_sub(1u32) as u32), v198);
												v262 = v257;
												break 'b36;
											} else {
												v260 = bsl_r(v130, splat(v197.wrapping_sub(2u32) as u32), v198);
												v262 = v260;
												break 'b36;
											}
										}
										v263 = fla(cx.fp as u64 + 22784, 24);
										i375e8dc25b19e6ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v139, v262);
										v265 = fla(cx.fp as u64 + 26624, 24);
										cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 26624), &v130, 24);
										cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 22784), &v130, 24);
										v268 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v238);
										v269 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v130, v140, v238, v268);
										(v242, v243) = (v269, v262);
										break 'b31;
									} else {
										(v242, v243) = (splat(4294967295u32 as u32), v198);
										break 'b31;
									}
								} else {
									(v242, v243) = (splat(4294967295u32 as u32), v198);
									break 'b31;
								}
							}
							v247 = v136.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v197)) as u64)));
							v249 = ceq_r(v242, splat(4294967295u32 as u32));
							v250 = and_r(v130, v249);
							v251 = bic_r(v130, v249);
							v253 = bsl_r(v251, v242, bsl_r(v250, splat(0u32 as u32), v199));
							(((v247 as u64)) as *mut u32).write_unaligned((words1(v253)[last(&v130)] as u32));
							if v131 {
								v271 = v197.wrapping_add(1u32);
								if v131 {
									if ((v271 < 156u32)) {
										(v197, v198, v199) = (v271, v243, v253);
										continue 'l23;
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
					} else {
						break 'b24;
					}
				}
				(((v136.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v136.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab83b2e52485138(cx: Cx) {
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
	idf589c33723cb16f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


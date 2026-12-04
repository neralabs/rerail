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
pub(super) unsafe fn i26b8f1778b98ed1d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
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
				ie07b93770e8faf7d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v39, v37, v34);
				v50 = fla(cx.fp as u64 + 26624, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 26624), iota(0), 32), &v3, 32);
				break 'b5;
			} else {
				i841a03f1c5fbd123(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v41, v37, v34);
				v54 = fla(cx.fp as u64 + 26624, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 26624), iota(0), 32), &v3, 32);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v3, 32);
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
				v72 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, splat(0u32 as u32));
				v73 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v75 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, sub_r(v73, splat(1u32 as u32)));
				v76 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v77 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, v72, v75, v76);
				v78 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v80 = cgt_r(v58, splat(0u32 as u32));
				v81 = and_r(v69, v80);
				v82 = bic_r(v69, v80);
				v83 = any(&v81);
				if v83 {
					v87 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, a0, v38, sub_r(v58, splat(1u32 as u32)));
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
			cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v69, 16);
			v100 = fla(cx.fp as u64 + 16640, 16);
			cpy(at((cx.fp as u64 + 16640), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 16640), iota(0), 16), &v69, 16);
			v103 = fla(cx.fp as u64 + 17152, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(0u64 as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v69, splat64(v78 as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v69, 16);
			v107 = fla(cx.fp as u64 + 17664, 16);
			cpy(at((cx.fp as u64 + 17664), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 17664), iota(0), 16), &v69, 16);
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
								v184 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, a0, v38, v112);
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
								if9ddc1b400822626(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v184, v72, v112, v77);
								v213 = fla(cx.fp as u64 + 26112, 16);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 26112), iota(0), 16), &v180, 16);
								cpy(at((cx.fp as u64 + 18944), iota(0), 16), at((cx.fp as u64 + 19456), iota(0), 16), &v180, 16);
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
									ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v92, v210);
									v230 = fla(cx.fp as u64 + 23040, 16);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v180, 16);
									break 'b19;
								} else {
									i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v217, v221);
									v234 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v234 as u64); 8], &v180, 16);
									break 'b19;
								}
							}
							'b22: {
								cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 19968), iota(0), 16), &v180, 16);
								v238 = fla(cx.fp as u64 + 20480, 16);
								v239 = (l64(v103)[first(&v180)] as u64);
								v241 = eq64(v103, splat64(v239 as u64));
								v242 = bic_r(v180, v241);
								v243 = orr_r(v242, v224);
								v244 = any(&v243);
								if v244 {
									i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v103, v210);
									v247 = fla(cx.fp as u64 + 23040, 16);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v180, 16);
									break 'b22;
								} else {
									i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v239, v221);
									v251 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), [(v251 as u64); 8], &v180, 16);
									break 'b22;
								}
							}
							cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 20480), iota(0), 16), &v180, 16);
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
		i815027ca256e0698(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1);
		return ;
	}
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26d04345fd0e7543(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1b93cfdb05974f4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i270e20a5dfaa04b9(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v94: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v18 = (l64(a0)[first(&v0)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = (l64(a2)[first(&v0)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v0, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(184u64 as u64));
		v30 = lda_u64(v29, v0);
		v31 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v30);
		(v35, v36, v37, v38) = (v0, splat(0u32 as u32), splat(v7 as u32), v5);
		'l3: loop {
			v39 = any(&v35);
			if v39 {
				v42 = clt_r(v36, v31);
				v43 = and_r(v35, v42);
				v44 = any(&v43);
				if v44 {
					v48 = lda_u32(add64(a2, splat64(220u64 as u64)), v43);
					v51 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v48, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v54, v55) = (v43, splat(1u32 as u32));
					'l8: loop {
						'b13: {
							v56 = any(&v54);
							if v56 {
								v72 = clt_r(v55, v51);
								v73 = and_r(v54, v72);
								v74 = any(&v73);
								if v74 {
									v78 = bsl_r(v73, mul_r(v55, splat(2u32 as u32)), v55);
									(v54, v55) = (v73, v78);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b16: {
							v58 = bsl_r(v43, v55, v37);
							v59 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, splat(64u32 as u32), splat(64u32 as u32));
							v61 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, mul_r(splat(8u32 as u32), v58), splat(64u32 as u32));
							v62 = ceq_r(v59, splat(4294967295u32 as u32));
							v65 = orr_r(v62, ceq_r(v61, splat(4294967295u32 as u32)));
							v66 = and_r(v43, v65);
							v67 = orr_r(v38, v66);
							v68 = bic_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, a1, v59, v61, v58, 8u32);
								v82 = lda_u64(v29, v68);
								v83 = i30e33aa9a44e4bff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, v82, v36);
								v85 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v83));
								v87 = add64(splat64(a1 as u64), cat_w(v85, R([vdupq_n_u32(0); 1])));
								{ let i = words1(v85); stj_u64(v68, cat_w(v59, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b16;
							} else {
								break 'b16;
							}
						}
						if v69 {
							v94 = bsl_r(v68, add_r(v36, splat(1u32 as u32)), v36);
							(v35, v36, v37, v38) = (v68, v94, v58, v67);
							continue 'l3;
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
	} else {
		ia38147d1f8cba307(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, v22, a3);
		return ;
	}
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2753dc19847efe6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i276d68b534486f17(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278bcf95cf29278c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v28 = lo::<1, 2>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<1, 2>(v26);
			v30 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<1, 2>(v30);
			(v37, v38, v39) = (v1, splat(1u32 as u32), v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(v38, v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i9b7286ca680a3402(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, v28, v38, 1u32, 2u32, add_r(sub_r(a3, v29), v38));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v56 = bsl_r(v44, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v44, v56, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = icc68dd6690a88ec0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e0bf1315d40efb(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = id5d40b1f59d4dba5(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27fa98d4119cb81e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = (l64(a1)[first(&v0)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a6)[first(&v0)] as u64);
		v24 = eq64(a6, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla(cx.fp as u64 + 1792, 8);
			v30 = i935d5928ca27d831(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v29, a6);
			v32 = cne_r(v30, splat(4294967295u32 as u32));
			v33 = and_r(v0, v32);
			v34 = bic_r(v0, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v42 = lda_u64(add64(a0, splat64(168u64 as u64)), v34);
					v43 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v44 = sx64(a3);
					v45 = ((-1i64 as i32) as i64);
					v46 = ld64n((cx.fp as u64 + 1792) as u64);
					ia03237dc9aaa6c7f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a1, 1u32, v42, v43, v44, v45, a4, v46);
					v48 = i161048021a2b6c0c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a0, a5, 30u32);
					v50 = ceq_r(v48, splat(4294967295u32 as u32));
					v51 = bic_r(v34, v50);
					v52 = any(&v51);
					if v52 {
						v55 = ib027ffd459ddeebb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, a0, a1, a2, a3, v48, a6);
						v56 = bsl_r(v51, v55, splat(4294967295u32 as u32));
						v59 = v56;
						break 'b8;
					} else {
						v59 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v60 = bsl_r(v34, v59, v30);
				v39 = v60;
				break 'b5;
			} else {
				v39 = v30;
				break 'b5;
			}
		} else {
			v37 = i9530aa7f4ad47cb1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, v17, a2, a3, a4, a5, v22);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i280243b8be99ea96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	v5 = k;
	v45 = (l64(a3)[first(&v5)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37888);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v82 = bsl_w(v61, add64(splat64(a4 as u64), v80), splat64(a4 as u64));
				v84 = bsl_w(v61, add64(splat64(a5 as u64), v80), splat64(a5 as u64));
				v87 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v88 = lda_u32(a3, v61);
				v93 = lda_u32(add64(v82, mul64(cat_w(add_r(splat(0u32 as u32), v88), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v94 = cge_r(v87, v93);
				v95 = v94;
				v96 = bic_r(v61, v95);
				v97 = any(&v96);
				if v97 {
					v101 = lda_u32(add64(v84, splat64(360u64 as u64)), v96);
					v102 = cne_r(v101, splat(0u32 as u32));
					v103 = v102;
					v104 = bic_r(v96, v103);
					v106 = lda_u32(add64(v84, splat64(364u64 as u64)), v104);
					v109 = bsl_r(v96, orr_r(v102, cne_r(v106, splat(0u32 as u32))), v94);
					v112 = v109;
					break 'b7;
				} else {
					v112 = v94;
					break 'b7;
				}
			}
			v113 = v112;
			v114 = and_r(v61, v113);
			v115 = orr_r(v60, v114);
			v116 = bic_r(v61, v115);
			v117 = any(&v116);
			if v117 {
				v120 = lda_u32(add64(v74, splat64(4u64 as u64)), v116);
				v121 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v51, v120);
				v122 = mul_r(splat(8u32 as u32), v87);
				v128 = lda_u32(add64(v121, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v122, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
				v130 = ceq_r(v128, splat(1u32 as u32));
				v131 = and_r(v116, v130);
				v132 = any(&v131);
				if v132 {
					v135 = add64(v121, splat64(372u64 as u64));
					v141 = lda_u32(add64(v121, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v122, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v131);
					{ let a = l64(v135); let xs = words1(sub_r(splat(4294967295u32 as u32), v141)); let ys = [0; 8]; let b = bits(&v131); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
		i13b778b219dc90ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28087d2dc7c4bf75(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 80896, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 80896, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 64512, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 64512, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 61440, 64);
			cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25088, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v93 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32000, 216);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v104 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 38912, 216);
					if v85 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b20;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v126 = fla(cx.fp as u64 + 76800, 216);
						cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 45824, 472);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 98304, 472);
						cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v73, 472);
						break 'b23;
					} else {
						i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81, v131);
						v143 = fla(cx.fp as u64 + 98304, 472);
						cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v73, 472);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 208);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v156 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v155);
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = idbc6ba6832fb9ab9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2831558e59a53263(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i5aaf7d4d2e2e9a25(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i289d97e2517bb292(cx: Cx) {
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
	i9cb08fe4053f30fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ed29879c0ddc62(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v37 as u32));
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v2);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v49 = (l64(v42)[first(&v2)] as u64);
		v51 = eq64(v42, splat64(v49 as u64));
		v52 = bic_r(v2, v51);
		v53 = (l64(v9)[first(&v2)] as u64);
		v55 = eq64(v9, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v9, v47);
			v61 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v49, v53, v47);
			v65 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v2);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = bic_r(v2, v74);
		v76 = any(&v75);
		if v76 {
			v78 = fla(cx.fp as u64 + 25188, 104);
			v79 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v81 = cne_r(v79, splat(0u32 as u32));
			v82 = and_r(v75, v81);
			v83 = bic_r(v75, v81);
			v84 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
			v85 = fla(cx.fp as u64 + 25148, 104);
			v86 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
			v90 = lda_u32(add64(v84, cat_w(add_r(v86, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
			v92 = bsl_r(v75, bsl_r(v83, splat(0u32 as u32), v90), splat(0u32 as u32));
			v95 = v92;
			break 'b9;
		} else {
			v95 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v95;
}

/// `phase_gone`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28fd9e87b48d60c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v15.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v19;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	v32 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), a3));
	v35 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v32), 1);
	v36 = fla(cx.fp as u64 + 9472, 24);
	v37 = mul_r(splat(4u32 as u32), v35);
	v38 = add_r(splat(v21 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla(cx.fp as u64 + 10240, 24);
	ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v41);
	v44 = fla(cx.fp as u64 + 14848, 24);
	cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
	cpy(at((cx.fp as u64 + 9472), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v2, 24);
	v47 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
	v48 = sub_r(a3, v47);
	v49 = fla(cx.fp as u64 + 9488, 24);
	v50 = ld_u32(((cx.fp as u64 + 9488)) as *const u8, iota(0), 24);
	v52 = cge_r(v48, v50);
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		v57 = a2.wrapping_add(352u64);
		v58 = (((v57 as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v60 = fla(cx.fp as u64 + 9492, 24);
		v61 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v62 = add_r(v61, v48);
		v63 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
		v64 = i6d148941a3fec92c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v54, a0, a1, v63);
		v65 = v59.wrapping_add(40u32);
		v67 = i0ef08973f976084a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, splat(v65 as u32), v62, 0u32, v64);
		v68 = (((v57 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v71 = add_r(v70, v48);
		v72 = add_r(splat(v23 as u32), v37);
		v75 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v54, v72), 1);
		v76 = v69.wrapping_add(40u32);
		v78 = i0ef08973f976084a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, splat(v76 as u32), v71, 1u32, cat_w(v75, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28fdf7ada20d956c(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v90: R<2>;
	let mut v92: u64;
	let mut v95: i64;
	let mut v97: bool;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v119: u64;
	let mut v120: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v155: u64;
	let mut v165: R<2>;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v169: u64;
	let mut v179: R<2>;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v177: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v187: u64;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v203: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = fla(cx.fp as u64 + 3072, 248);
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), [(a0 as u64); 8], &v9, 88);
		v42 = fla(cx.fp as u64 + 3160, 248);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u8(v9, and_r(splat(if v48 { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v50 = add64(v40, splat64(96u64 as u64));
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64 + 24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64 + 24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64 + 24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64 + 24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64 + 24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64 + 24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64 + 24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64 + 24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64 + 24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64 + 24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64 + 26112);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v75 as u64) as *mut u8, 64); }
	v77 = (cx.fp as u64 + 11008);
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v77 as u64) as *mut u8, 64); }
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), [(v77 as u64); 8], &v9, 64);
	v80 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v81 = v80;
	v82 = and_r(v9, v81);
	v83 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v82, 248);
	v85 = bic_r(v9, v82);
	v86 = any(&v85);
	if v86 {
		'b11: {
			v88 = fla(cx.fp as u64 + 13312, 16);
			v89 = a0.wrapping_add(56u64);
			v90 = fla(cx.fp as u64 + 13824, 16);
			i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v85, v89, v30);
			v92 = (cx.fp as u64 + 25088);
			cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v92 as u64); 8], &v85, 16);
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v85, 16);
			v95 = (v31 as i64);
			v97 = (v95.wrapping_shr((63i64 as i64) as u32) == v33);
			v98 = fla(cx.fp as u64 + 3304, 248);
			v99 = (!0u64);
			{ let i = words1(iota(0)); stj_u64(v85, splat64(v99 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v101 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words1(iota(0)); stj_u32(v85, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v103 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words1(iota(0)); stj_u64(v85, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v105 = fla(cx.fp as u64 + 13320, 16);
			v106 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v109 = and_r(eq64(v106, splat64((0i64 as i64) as u64)), splat(if v97 { u32::MAX } else { 0 }));
			v110 = and_r(v85, v109);
			v111 = any(&v110);
			if v111 {
				v114 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v115 = { let w0 = l64(v114); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words1(iota(0)); stj_u32(v110, sub_r(splat(64u32 as u32), (lo::<1, 2>(v115))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v119 = (v26 as u64);
				v120 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v110, add64(shr64(add64(mul64(splat64(v119 as u64), cat_w(v120, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v110, splat64(v95 as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b14: {
			v130 = fla(cx.fp as u64 + 3232, 248);
			v131 = (v29 as u64);
			v132 = (v27 as u64);
			v134 = (v131.wrapping_sub(v132).leading_zeros() as u64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v134 as u32))) as u32), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v138 = fla(cx.fp as u64 + 3264, 248);
			v139 = (v26 as u64);
			v140 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words1(iota(0)); stj_u64(v85, add64(shr64(add64(mul64(splat64(v139 as u64), cat_w(v140, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v147 = fla(cx.fp as u64 + 3236, 248);
			v148 = (v139.leading_zeros() as u64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v148 as u32))) as u32), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v152 = fla(cx.fp as u64 + 3272, 248);
			v153 = (v35 > a1);
			if v153 {
				v155 = v99.checked_div(4u64).unwrap_or(0);
				v165 = splat64(v155 as u64);
				break 'b14;
			} else {
				v157 = (v35 as u64);
				v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v163 = add64(shr64(add64(mul64(splat64(v157 as u64), cat_w(v158, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
				v165 = v163;
				break 'b14;
			}
		}
		'b17: {
			{ let i = words1(iota(0)); stj_u64(v85, v165, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v167 = fla(cx.fp as u64 + 3280, 248);
			if v153 {
				v169 = v99.checked_div(4u64).unwrap_or(0);
				v179 = splat64(v169 as u64);
				break 'b17;
			} else {
				v171 = (v35 as u64);
				v172 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v177 = add64(shr64(add64(mul64(splat64(v171 as u64), cat_w(v172, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
				v179 = v177;
				break 'b17;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v85, v179, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v183 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
		v184 = fla(cx.fp as u64 + 3240, 248);
		v187 = ((((v37 as u64)).wrapping_sub(v132)).leading_zeros() as u64);
		{ let i = words1(iota(0)); stj_u32(v85, splat(64u32.wrapping_sub(((v187 as u32))) as u32), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v191 = fla(cx.fp as u64 + 3244, 248);
		v192 = (v39.leading_zeros() as u64);
		{ let i = words1(iota(0)); stj_u32(v85, splat(7u32.wrapping_add(64u32.wrapping_sub(((v192 as u32)))) as u32), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v197 = fla(cx.fp as u64 + 3288, 248);
		{ let i = words1(iota(0)); stj_u64(v85, splat64(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64) as u64), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v201 = fla(cx.fp as u64 + 3296, 248);
		v202 = (v183 as u64);
		v203 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v208 = add64(shr64(add64(mul64(splat64(v202 as u64), cat_w(v203, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v209 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words1(iota(0)); stj_u64(v85, add64(v208, add64(shr64(add64(mul64(splat64(v202 as u64), cat_w(v209, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v217 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v218 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v219 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v222 = lt64(add64(v218, v219), v217);
		v223 = and_r(v85, v222);
		v224 = bic_r(v85, v222);
		v225 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v226 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v228 = bsl_w(v224, v217, add64(v225, v226));
		v229 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v231 = lt64(v229, v228);
		v232 = and_r(v85, v231);
		v233 = bic_r(v85, v231);
		v234 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v235 = bsl_w(v233, v228, v234);
		v236 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v237 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v240 = lt64(add64(v236, v237), v235);
		v241 = and_r(v85, v240);
		v242 = bic_r(v85, v240);
		v243 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v244 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v246 = bsl_w(v242, v235, add64(v243, v244));
		v247 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words1(iota(0)); stj_u64(v85, v246, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v85, 248);
		return ;
	} else {
		return ;
	}
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295079c0bedd6496(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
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
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v136 = (((v114 as u64)) as *const u32).read_unaligned();
				v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v136 as u32));
				v138 = fla(cx.fp as u64 + 37632, 104);
				v140 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v144 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v95);
				v147 = fla(cx.fp as u64 + 40960, 104);
				v148 = (l64(v141)[first(&v95)] as u64);
				v150 = eq64(v141, splat64(v148 as u64));
				v151 = bic_r(v95, v150);
				v152 = (l64(v107)[first(&v95)] as u64);
				v154 = eq64(v107, splat64(v152 as u64));
				v155 = bic_r(v95, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v141, v107, v146);
					v160 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v148, v152, v146);
					v164 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v168 = fla(cx.fp as u64 + 44288, 352);
				v169 = (l64(v113)[first(&v95)] as u64);
				v171 = eq64(v113, splat64(v169 as u64));
				v172 = bic_r(v95, v171);
				v173 = orr_r(v155, v172);
				v174 = (l64(v137)[first(&v95)] as u64);
				v176 = eq64(v137, splat64(v174 as u64));
				v177 = bic_r(v95, v176);
				v178 = orr_r(v173, v177);
				v179 = (l64(v138)[first(&v95)] as u64);
				v181 = eq64(v138, splat64(v179 as u64));
				v182 = bic_r(v95, v181);
				v183 = orr_r(v178, v182);
				v184 = any(&v183);
				if v184 {
					i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v137, v138);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v152, v169, v174, v179);
					v191 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				}
			}
			i26b8f1778b98ed1d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v168, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29ee9fb764f48e61(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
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
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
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
			v28 = i0c2d8993164bf205(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ch_projects`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a0c3f557608b1c6(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: u32;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v58: u32;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v192: u32;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v183: u32;
	let mut v122: bool;
	let mut v118: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v119: R<1>;
	let mut v178: bool;
	let mut v179: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v135: u32;
	let mut v139: u32;
	let mut v141: bool;
	let mut v144: bool;
	let mut v149: u32;
	let mut v153: u32;
	let mut v155: bool;
	let mut v158: bool;
	let mut v159: bool;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v167: bool;
	let mut v171: bool;
	let mut v174: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53, v54) = (v3, v19, v10, v14, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v50, (a0.wrapping_add(((v51.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v59 = any(&v50);
					if v59 {
						if ((0u32 < v58)) {
							(v68, v69, v70, v71) = (v50, 0u32, v52, v53);
							'l20: loop {
								'b27: {
									v75 = v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69))));
									v78 = (((base_on(&v68, (a0.wrapping_add(((v75 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v78 != 1u32)) {
										(v96, v97) = (v70, v71);
										break 'b27;
									} else {
										v102 = any(&v68);
										if v102 {
											'b40: {
												if v102 {
													'b43: {
														v122 = (0u32 < v38);
														if v122 {
															v125 = if any(&v68) { true } else { v122 };
															v128 = v125;
															break 'b43;
														} else {
															v128 = v122;
															break 'b43;
														}
													}
													if v128 {
														(v106, v107, v108) = (v68, 0u32, false);
														'l48: loop {
															'b51: {
																v112 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v107))));
																v115 = (((base_on(&v106, (a0.wrapping_add(((v112 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v116 = (v115 == 2u32);
																if v116 {
																	v135 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v139 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v141 = if any(&v106) { ((v135 == v139)) } else { v116 };
																	v144 = v141;
																	break 'b51;
																} else {
																	v144 = v116;
																	break 'b51;
																}
															}
															'b54: {
																if v144 {
																	v149 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v153 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v155 = if any(&v106) { ((v149 == v153)) } else { v144 };
																	v158 = v155;
																	break 'b54;
																} else {
																	v158 = v144;
																	break 'b54;
																}
															}
															v159 = if any(&v106) { v158 } else { v108 };
															v160 = bic_r(v106, v70);
															v161 = any(&v160);
															if v161 {
																v164 = if any(&v160) { v107.wrapping_add(1u32) } else { v107 };
																if v161 {
																	'b61: {
																		v167 = (v164 < v38);
																		if v167 {
																			v171 = if any(&v160) { ((!v159)) } else { v167 };
																			v174 = v171;
																			break 'b61;
																		} else {
																			v174 = v167;
																			break 'b61;
																		}
																	}
																	if v174 {
																		(v106, v107, v108) = (v160, v164, v159);
																		continue 'l48;
																	} else {
																		v118 = v159;
																		break 'b40;
																	}
																} else {
																	v118 = v159;
																	break 'b40;
																}
															} else {
																v118 = v159;
																break 'b40;
															}
														}
													} else {
														v118 = false;
														break 'b40;
													}
												} else {
													v118 = false;
													break 'b40;
												}
											}
											v119 = bic_r(v68, v70);
											if ((!v118)) {
												v178 = if any(&v119) { true } else { v71 };
												v179 = orr_r(v70, v119);
												(v96, v97) = (v179, v178);
												break 'b27;
											} else {
												(v96, v97) = (v70, v71);
												break 'b27;
											}
										} else {
											(v96, v97) = (v70, v71);
											break 'b27;
										}
									}
								}
								v98 = bic_r(v68, v96);
								v99 = any(&v98);
								if v99 {
									v183 = if any(&v98) { v69.wrapping_add(1u32) } else { v69 };
									if v99 {
										if ((v183 < v58)) {
											(v68, v69, v70, v71) = (v98, v183, v96, v97);
											continue 'l20;
										} else {
											(v81, v82) = (v96, v97);
											break 'b19;
										}
									} else {
										(v81, v82) = (v96, v97);
										break 'b19;
									}
								} else {
									(v81, v82) = (v96, v97);
									break 'b19;
								}
							}
						} else {
							(v81, v82) = (v52, v53);
							break 'b19;
						}
					} else {
						(v81, v82) = (v52, v53);
						break 'b19;
					}
				}
				v83 = bic_r(v50, v81);
				v88 = if any(&v83) { v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) } else { v51 };
				v89 = any(&v83);
				if v89 {
					v192 = if any(&v83) { v54.wrapping_add(1u32) } else { v54 };
					if v89 {
						if ((v192 < v18)) {
							(v50, v51, v52, v53, v54) = (v83, v88, v81, v82, v192);
							continue 'l11;
						} else {
							(v61, v62) = (v81, v82);
							break 'b12;
						}
					} else {
						(v61, v62) = (v81, v82);
						break 'b12;
					}
				} else {
					(v61, v62) = (v81, v82);
					break 'b12;
				}
			}
		} else {
			(v61, v62) = (v10, v14);
			break 'b12;
		}
	}
	v63 = bic_r(v3, v61);
	return (if any(&v63) { false } else { v62 });
}

/// `consolidate_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a27d2b58ee0973d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
	let mut v105: R<1>;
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
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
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
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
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
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = fla(cx.fp as u64 + 25188, 104);
			v103 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v105 = cne_r(v103, splat(0u32 as u32));
			v106 = bic_r(v101, v105);
			v108 = bsl_r(v101, bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v108;
			break 'b5;
		} else {
			v28 = i1cc176754895a144(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a72fc2b1353a24a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v8 = fla(cx.fp as u64 + 6912, 472);
		v9 = fla(cx.fp as u64 + 22016, 216);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla(cx.fp as u64 + 67584, 216);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), at((cx.fp as u64 + 67584), iota(0), 216), &v1, 216);
			break 'b3;
		} else {
			i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = fla(cx.fp as u64 + 67584, 216);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), at((cx.fp as u64 + 67584), iota(0), 216), &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 6912), iota(0), 472), at((cx.fp as u64 + 22016), iota(0), 216), &v1, 216);
		v25 = fla(cx.fp as u64 + 7128, 472);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64 + 7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla(cx.fp as u64 + 28928, 240);
		v32 = (l64(a1)[first(&v1)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			ifb6373f6ffae4f85(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
			v40 = fla(cx.fp as u64 + 69120, 240);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), at((cx.fp as u64 + 69120), iota(0), 240), &v1, 240);
			break 'b6;
		} else {
			i36253e6cdd03ee68(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, v32);
			v44 = fla(cx.fp as u64 + 69120, 240);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), at((cx.fp as u64 + 69120), iota(0), 240), &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64 + 28928), iota(0), 240), &v1, 240);
	v48 = fla(cx.fp as u64 + 7132, 472);
	v49 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64 + 7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 7136, 472);
	v52 = ld_u32(((cx.fp as u64 + 7128)) as *const u8, iota(0), 472);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64 + 7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7140, 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
				v68 = ld_u32(((cx.fp as u64 + 7132)) as *const u8, iota(0), 472);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla(cx.fp as u64 + 36864, 472);
		cpy(at((cx.fp as u64 + 36864), iota(0), 472), at((cx.fp as u64 + 6912), iota(0), 472), &v1, 472);
		return ;
	}
}


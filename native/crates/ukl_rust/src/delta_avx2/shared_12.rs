//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fa44fcab25f97d2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v30: i64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v96: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v213: R<2>;
	let mut v217: u64;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v234: R<2>;
	let mut v238: u64;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v263: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v266: R<1>;
	v4 = k;
	v15 = 0u32;
	v30 = 0i64;
	v34 = (l64(a0)[first(&v4)] as u64);
	v36 = eq64(a0, splat64(v34 as u64));
	v37 = bic_r(v4, v36);
	v38 = (l64(a1)[first(&v4)] as u64);
	v40 = eq64(a1, splat64(v38 as u64));
	v41 = bic_r(v4, v40);
	v42 = orr_r(v37, v41);
	v43 = any(&v42);
	if v43 {
		v46 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
		v47 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = fla(cx.fp as u64 + 12808, 88);
		v50 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v50 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 12816, 88);
		v53 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v53, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v55 = add64(v47, splat64(40u64 as u64));
		v56 = (cx.fp as u64 + 20992);
		(((v56 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v59 = (cx.fp as u64 + 21000);
		(((v59 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v61 = (cx.fp as u64 + 21504);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 15616);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v63 as u64); 8], &v4, 16);
		v66 = add64(v47, splat64(56u64 as u64));
		(((v56 as u64)) as *mut u64).write_unaligned(0u64);
		(((v59 as u64)) as *mut i64).write_unaligned(v50);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v70 = (cx.fp as u64 + 16128);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v70 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v70 as u64); 8], &v4, 16);
		v73 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 12884, 88);
		v78 = add64(a1, splat64(20u64 as u64));
		v79 = lda_u32(v78, v4);
		{ let i = words1(iota(0)); stj_u32(v4, v79, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v4, splat(0u32 as u32), splat(v15 as u32), splat(v15 as u32), splat64(v30 as u64), splat64(v30 as u64), splat64(v30 as u64), splat(v15 as u32), splat(v15 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v94 = any(&v84);
				if v94 {
					v104 = mul_r(v85, splat(128u32 as u32));
					v105 = lda_u32(v78, v84);
					v107 = clt_r(v104, v105);
					v108 = and_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b13: {
							v113 = lda_u32(add64(a1, splat64(24u64 as u64)), v108);
							v115 = lda_u32(add64(a1, splat64(28u64 as u64)), v108);
							v117 = add_r(v113, mul_r(v85, v115));
							v118 = lda_u32(v78, v108);
							v119 = sub_r(v118, v104);
							v121 = clt_r(splat(128u32 as u32), v119);
							v122 = and_r(v108, v121);
							v123 = bic_r(v108, v121);
							v125 = bsl_r(v123, v119, bsl_r(v122, splat(128u32 as u32), v86));
							v126 = bsl_r(v108, v125, v87);
							v129 = lda_u64(add64(v46, cat_w(v117, R([vdupq_n_u32(0); 1]))), v108);
							v133 = lda_u64(add64(v46, cat_w(add_r(v117, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v134 = fla(cx.fp as u64 + 18176, 16);
							v138 = lda_u64(add64(v46, cat_w(add_r(v117, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v138, |j| (((cx.fp as u64 + 18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18184, 16);
							v144 = lda_u64(add64(v46, cat_w(add_r(v117, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v144, |j| (((cx.fp as u64 + 18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v146 = fla(cx.fp as u64 + 18688, 16);
							v150 = lda_u64(add64(v46, cat_w(add_r(v117, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v150, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 18696, 16);
							v156 = lda_u64(add64(v46, cat_w(add_r(v117, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v156, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v161 = lda_u32(add64(v46, cat_w(add_r(v117, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v164 = add64(v46, cat_w(add_r(v117, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
							v165 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
							sta_u64(v164, v108, v165);
							v169 = add64(v46, cat_w(add_r(v117, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
							sta_u32(v169, v108, v170);
							v172 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v174 = lt64s(v129, v172);
							v175 = and_r(v108, v174);
							v176 = bic_r(v108, v174);
							v177 = bsl_w(v175, v129, v88);
							v178 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v179 = bsl_w(v176, v178, v177);
							{ let i = words1(iota(0)); stj_u64(v108, v179, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v183 = lt64s(v181, v133);
							v184 = and_r(v108, v183);
							v185 = bic_r(v108, v183);
							v186 = bsl_w(v184, v133, v89);
							v187 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v188 = bsl_w(v185, v187, v186);
							{ let i = words1(iota(0)); stj_u64(v108, v188, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v190 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v192 = lt64s(v190, v129);
							v193 = and_r(v108, v192);
							v194 = bic_r(v108, v192);
							v195 = bsl_w(v193, v129, v90);
							v196 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v197 = bsl_w(v194, v196, v195);
							{ let i = words1(iota(0)); stj_u64(v108, v197, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v199 = fla(cx.fp as u64 + 19456, 16);
							v200 = (l64(v55)[first(&v108)] as u64);
							v202 = eq64(v55, splat64(v200 as u64));
							v203 = bic_r(v108, v202);
							v204 = (l64(v134)[first(&v108)] as u64);
							v206 = eq64(v134, splat64(v204 as u64));
							v207 = bic_r(v108, v206);
							v208 = orr_r(v203, v207);
							v209 = any(&v208);
							if v209 {
								i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v55, v134);
								v213 = fla(cx.fp as u64 + 22528, 16);
								cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 22528), &v108, 16);
								break 'b13;
							} else {
								i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v200, v204);
								v217 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v217 as u64); 8], &v108, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v108, 16);
							v221 = fla(cx.fp as u64 + 19968, 16);
							v222 = (l64(v66)[first(&v108)] as u64);
							v224 = eq64(v66, splat64(v222 as u64));
							v225 = bic_r(v108, v224);
							v226 = (l64(v146)[first(&v108)] as u64);
							v228 = eq64(v146, splat64(v226 as u64));
							v229 = bic_r(v108, v228);
							v230 = orr_r(v225, v229);
							v231 = any(&v230);
							if v231 {
								ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v66, v146);
								v234 = fla(cx.fp as u64 + 22528, 16);
								cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 22528), &v108, 16);
								break 'b19;
							} else {
								i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v222, v226);
								v238 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v238 as u64); 8], &v108, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v108, 16);
						v242 = and_r(v161, splat(65535u32 as u32));
						v243 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u32(v108, add_r(v243, v242), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v246 = cat_w(v126, R([vdupq_n_u32(0); 1]));
						v247 = v133;
						v249 = sub64(v247, v129);
						v250 = { let w0 = l64(v249); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v252 = bsl_r(v108, (lo::<1, 2>(v250)), v91);
						v254 = bsl_r(v108, sub_r(splat(64u32 as u32), v252), v92);
						v256 = mul64(v246, cat_w(v254, R([vdupq_n_u32(0); 1])));
						v257 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u64(v108, add64(v257, v256), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v263 = bsl_r(v108, orr_r(v93, cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v93);
						if v109 {
							v266 = bsl_r(v108, add_r(v85, splat(1u32 as u32)), v85);
							(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v108, v266, v125, v126, v179, v188, v197, v252, v254, v263);
							continue 'l3;
						} else {
							v96 = v263;
							break 'b8;
						}
					} else {
						v96 = v93;
						break 'b8;
					}
				} else {
					v96 = v93;
					break 'b8;
				}
			}
			'b14: {
				v97 = fla(cx.fp as u64 + 12824, 88);
				v98 = lda_u32(v78, v4);
				v100 = ceq_r(v98, splat(0u32 as u32));
				v101 = bic_r(v4, v100);
				v102 = any(&v101);
				if v102 {
					v269 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v101, a0, a1, splat(0u32 as u32));
					v270 = bsl_w(v101, v269, splat64((0i64 as i64) as u64));
					v273 = v270;
					break 'b14;
				} else {
					v273 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words1(iota(0)); stj_u64(v4, v273, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v275 = fla(cx.fp as u64 + 12832, 88);
				v276 = lda_u32(v78, v4);
				v278 = ceq_r(v276, splat(0u32 as u32));
				v279 = bic_r(v4, v278);
				v280 = any(&v279);
				if v280 {
					v282 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
					v283 = lda_u32(v78, v279);
					v285 = i3823741693e146f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, a0, a1, sub_r(v283, splat(1u32 as u32)));
					v286 = lda_u32(v78, v279);
					v287 = ieb5cfe92662c9765(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, v282, v285, v286);
					v288 = bsl_w(v279, v287, splat64((0i64 as i64) as u64));
					v291 = v288;
					break 'b20;
				} else {
					v291 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words1(iota(0)); stj_u64(v4, v291, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v294 = add64(v46, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v295 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
			sta_u64(v294, v4, v295);
			v299 = add64(v46, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v300 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
			sta_u64(v299, v4, v300);
			v304 = add64(v46, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v305 = fla(cx.fp as u64 + 12840, 88);
			v306 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
			sta_u64(v304, v4, v306);
			v310 = add64(v46, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v311 = fla(cx.fp as u64 + 12848, 88);
			v312 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
			sta_u64(v310, v4, v312);
			v316 = add64(v46, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v317 = fla(cx.fp as u64 + 12856, 88);
			v318 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
			sta_u64(v316, v4, v318);
			v322 = add64(v46, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v323 = fla(cx.fp as u64 + 12864, 88);
			v324 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
			sta_u64(v322, v4, v324);
			v328 = add64(v46, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
			v329 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v46, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			v334 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
			sta_u32(v333, v4, v334);
			v338 = add64(v46, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
			v339 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
			sta_u32(v338, v4, v339);
			v343 = add64(v46, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
			v344 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
			sta_u64(v343, v4, v344);
			v348 = add64(v46, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
			v349 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			sta_u64(v348, v4, v349);
			v353 = add64(v46, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
			v354 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
			sta_u64(v353, v4, v354);
			v358 = add64(v46, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
			v359 = v96;
			v360 = bic_r(v4, v359);
			sta_u32(v358, v4, bsl_r(v360, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		i553eca7f97fde4e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v34, v38, a2);
		return ;
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb07a940fd7bab1(cx: Cx, k: R<1>, a0: u64, a1: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = splat(0u32 as u32);
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = ibb1daf915411af83(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb76b2d71d38aff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55296);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v95, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v95, 64);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33296, 64);
			v139 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
			v141 = ida9c565d128b4cce(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ff8b4f64a173c7f(cx: Cx) {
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
	i028d70c51d121159(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2013df87a53d6b6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v224: R<1>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v263: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v301: R<1>;
	let mut v311: bool;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v381: bool;
	let mut v886: bool;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v370: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v383: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v888: R<1>;
	let mut v1050: bool;
	let mut v397: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v902: u32;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: bool;
	let mut v1052: R<1>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v917: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v943: u32;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v953: R<1>;
	let mut v954: R<2>;
	let mut v1060: u64;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1063: u32;
	let mut v1064: u32;
	let mut v1065: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v458: bool;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v960: bool;
	let mut v1075: R<1>;
	let mut v1071: R<1>;
	let mut v1073: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v922: u64;
	let mut v923: u32;
	let mut v924: u32;
	let mut v926: R<1>;
	let mut v929: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1035: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: bool;
	let mut v1112: u32;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1095: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v451: R<1>;
	let mut v488: bool;
	let mut v934: R<1>;
	let mut v977: u32;
	let mut v978: R<1>;
	let mut v980: R<1>;
	let mut v983: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v1125: bool;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1105: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: bool;
	let mut v1127: R<1>;
	let mut v501: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v492: bool;
	let mut v988: u64;
	let mut v989: u32;
	let mut v990: u32;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v1141: u64;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v1144: u32;
	let mut v1145: u32;
	let mut v1146: u32;
	let mut v1147: u32;
	let mut v1148: bool;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v528: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1151: R<1>;
	let mut v1153: R<1>;
	let mut v1156: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<2>;
	let mut v1174: u32;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v625: R<1>;
	let mut v626: R<2>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1015: R<1>;
	let mut v1016: R<2>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1195: bool;
	let mut v543: u64;
	let mut v544: u64;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u32;
	let mut v548: u32;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v1020: u64;
	let mut v1021: u32;
	let mut v1022: u32;
	let mut v1024: R<1>;
	let mut v1025: u32;
	let mut v1028: R<2>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v1165: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: bool;
	let mut v1256: u32;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v553: bool;
	let mut v615: R<1>;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v1032: R<1>;
	let mut v1203: u64;
	let mut v1204: u64;
	let mut v1205: u64;
	let mut v1206: u32;
	let mut v1207: u32;
	let mut v1208: u32;
	let mut v1209: u32;
	let mut v1210: bool;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v1217: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v611: R<1>;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v653: bool;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: bool;
	let mut v588: bool;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1240: R<1>;
	let mut v1242: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<2>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v596: R<1>;
	let mut v677: R<1>;
	let mut v689: bool;
	let mut v1253: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v699: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: u32;
	let mut v746: u32;
	let mut v747: u32;
	let mut v748: u32;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v753: bool;
	let mut v867: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v863: R<1>;
	let mut v766: u32;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v795: R<1>;
	let mut v802: R<2>;
	let mut v815: R<2>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v859: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				'b12: {
					v163 = lda_u32(add64(v111, splat64(0u64 as u64)), v159);
					v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
					v192 = fla(cx.fp as u64 + 24064, 48);
					v193 = (l64(v188)[first(&v159)] as u64);
					v195 = eq64(v188, splat64(v193 as u64));
					v196 = bic_r(v159, v195);
					v197 = (l64(v191)[first(&v159)] as u64);
					v199 = eq64(v191, splat64(v197 as u64));
					v200 = bic_r(v159, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						v205 = (l64(v111)[first(&v159)] as u64);
						v206 = (words1(v182)[first(&v159)] as u32);
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words1(v182)[first(&v159)] as u32);
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
						v214 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v214 as u64); 8], &v159, 48);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v159, 48);
				(v219, v220, v221) = (v159, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v222 = any(&v219);
						if v222 {
							v235 = clt_r(v220, v184);
							v236 = and_r(v219, v235);
							v237 = any(&v236);
							if v237 {
								'b23: {
									v240 = (l64(v164)[first(&v236)] as u64);
									v241 = (l64(v173)[first(&v236)] as u64);
									v242 = (l64(v176)[first(&v236)] as u64);
									v243 = (words1(v220)[first(&v236)] as u32);
									v244 = (words1(v180)[first(&v236)] as u32);
									v245 = (words1(v182)[first(&v236)] as u32);
									v246 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = (v246 != 4294967295u32);
									if v247 {
										v250 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244);
										v251 = bsl_r(v236, v250, splat(if v247 { u32::MAX } else { 0 }));
										v254 = v251;
										break 'b23;
									} else {
										v254 = splat(if v247 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v255 = v254;
								v256 = and_r(v236, v255);
								v258 = bsl_r(v256, add_r(v221, splat(1u32 as u32)), v221);
								v259 = bic_r(v236, v158);
								v260 = any(&v259);
								if v260 {
									v263 = bsl_r(v259, add_r(v220, splat(1u32 as u32)), v220);
									(v219, v220, v221) = (v259, v263, v258);
									continue 'l13;
								} else {
									v224 = v258;
									break 'b18;
								}
							} else {
								v224 = v221;
								break 'b18;
							}
						} else {
							v224 = v221;
							break 'b18;
						}
					}
					'b24: {
						v225 = lda_u32(v186, v159);
						v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v269 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
							v270 = (l64(v127)[first(&v231)] as u64);
							v271 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v270, 14u32, v269);
							v273 = bsl_r(v231, ceq_r(v271, R([vdupq_n_u32(0); 1])), v229);
							v276 = v273;
							break 'b24;
						} else {
							v276 = v229;
							break 'b24;
						}
					}
					v277 = v276;
					v278 = and_r(v159, v277);
					v279 = orr_r(v158, v278);
					v280 = bic_r(v159, v279);
					v281 = any(&v280);
					if v281 {
						'b32: {
							v283 = lda_u32(v186, v280);
							v284 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, v88, v283);
							v286 = lda_u32(add64(v284, splat64(352u64 as u64)), v280);
							v287 = cne_r(v286, splat(0u32 as u32));
							v288 = v287;
							v289 = and_r(v280, v288);
							v290 = add64(v284, splat64(360u64 as u64));
							v291 = lda_u32(v290, v289);
							v294 = and_r(v287, ceq_r(v291, splat(0u32 as u32)));
							v295 = and_r(v280, v294);
							v296 = any(&v295);
							if v296 {
								(v305, v306, v307, v308, v309, v310) = (v295, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l31: loop {
									'b39: {
										v311 = any(&v305);
										if v311 {
											v319 = clt_r(v306, splat(8u32 as u32));
											v320 = and_r(v305, v319);
											v321 = any(&v320);
											if v321 {
												'b48: {
													v325 = add_r(mul_r(v182, splat(8u32 as u32)), v306);
													v327 = lda_u32(add64(v173, splat64(324u64 as u64)), v320);
													v333 = lda_u32(add64(v173, cat_w(add_r(add_r(v327, mul_r(splat(128u32 as u32), v325)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
													v335 = bsl_r(v320, cne_r(v333, splat(0u32 as u32)), v307);
													v337 = ceq_r(v335, R([vdupq_n_u32(0); 1]));
													v338 = and_r(v320, v337);
													v339 = bic_r(v320, v338);
													v340 = bic_r(v339, v279);
													v341 = any(&v340);
													if v341 {
														v344 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v308);
														v349 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v306), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v340);
														v350 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v340, v88, v349);
														v352 = lda_u32(add64(v350, splat64(328u64 as u64)), v340);
														v354 = bsl_r(v340, ceq_r(v352, splat(810440018u32 as u32)), v309);
														v355 = v354;
														v356 = and_r(v340, v355);
														v358 = lda_u32(add64(v350, splat64(332u64 as u64)), v356);
														v360 = bsl_r(v356, add_r(v310, v358), v310);
														(v363, v364, v365) = (v344, v354, v360);
														break 'b48;
													} else {
														(v363, v364, v365) = (v308, v309, v310);
														break 'b48;
													}
												}
												v366 = bic_r(v320, v279);
												v367 = any(&v366);
												if v367 {
													v370 = bsl_r(v366, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306, v307, v308, v309, v310) = (v366, v370, v335, v363, v364, v365);
													continue 'l31;
												} else {
													(v313, v314) = (v365, v363);
													break 'b39;
												}
											} else {
												(v313, v314) = (v310, v308);
												break 'b39;
											}
										} else {
											(v313, v314) = (v310, v308);
											break 'b39;
										}
									}
									v315 = bic_r(v295, v279);
									v316 = any(&v315);
									if v316 {
										(v375, v376, v377, v378, v379, v380) = (v315, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v313);
										'l49: loop {
											'b62: {
												v381 = any(&v375);
												if v381 {
													v389 = lda_u32(add64(v173, splat64(320u64 as u64)), v375);
													v390 = bsl_r(v375, v389, v377);
													v392 = clt_r(v376, v390);
													v393 = and_r(v375, v392);
													v394 = any(&v393);
													if v394 {
														'b79: {
															v397 = mul_r(splat(8u32 as u32), v376);
															v403 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v393);
															v404 = bsl_r(v393, v403, v378);
															v405 = cne_r(v404, splat(4294967295u32 as u32));
															v406 = v405;
															v407 = and_r(v393, v406);
															v410 = and_r(v405, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v404.0[r], vdupq_n_s32(-3)))), v182));
															v411 = v410;
															v412 = and_r(v393, v411);
															v413 = any(&v412);
															if v413 {
																v417 = lda_u32(add64(v173, splat64(324u64 as u64)), v412);
																v423 = lda_u32(add64(v173, cat_w(add_r(add_r(v417, mul_r(splat(128u32 as u32), v404)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v412);
																v425 = bsl_r(v412, cne_r(v423, splat(0u32 as u32)), v410);
																v428 = v425;
																break 'b79;
															} else {
																v428 = v410;
																break 'b79;
															}
														}
														'b101: {
															v429 = v428;
															v430 = and_r(v393, v429);
															v431 = any(&v430);
															if v431 {
																v438 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v430);
																v439 = bsl_r(v430, v438, v379);
																v440 = i222c47861c161e09(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v430, v88, v439);
																v442 = bsl_r(v430, add_r(v380, v440), v380);
																(v445, v446) = (v439, v442);
																break 'b101;
															} else {
																(v445, v446) = (v379, v380);
																break 'b101;
															}
														}
														v447 = bic_r(v393, v279);
														v448 = any(&v447);
														if v448 {
															v451 = bsl_r(v447, add_r(v376, splat(1u32 as u32)), v376);
															(v375, v376, v377, v378, v379, v380) = (v447, v451, v390, v404, v445, v446);
															continue 'l49;
														} else {
															v383 = v446;
															break 'b62;
														}
													} else {
														v383 = v380;
														break 'b62;
													}
												} else {
													v383 = v380;
													break 'b62;
												}
											}
											v384 = v314;
											v385 = and_r(v315, v384);
											v386 = any(&v385);
											if v386 {
												(v456, v457) = (v385, splat(16u32 as u32));
												'l80: loop {
													'b104: {
														v458 = any(&v456);
														if v458 {
															v470 = clt_r(v457, mul_r(splat(2u32 as u32), v383));
															v471 = and_r(v456, v470);
															v472 = any(&v471);
															if v472 {
																v476 = bsl_r(v471, mul_r(v457, splat(2u32 as u32)), v457);
																v477 = bic_r(v471, v279);
																(v456, v457) = (v477, v476);
																continue 'l80;
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
													v460 = bic_r(v385, v279);
													v462 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v457));
													v464 = add_r(add_r(v462, splat(4u32 as u32)), splat(160u32 as u32));
													v466 = lda_u32(add64(v164, splat64(520u64 as u64)), v460);
													(v480, v481, v482, v483, v484, v485, v486, v487) = (v460, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v464);
													'l116: loop {
														'b136: {
															v488 = any(&v480);
															if v488 {
																v495 = clt_r(v481, v466);
																v496 = and_r(v480, v495);
																v497 = any(&v496);
																if v497 {
																	v501 = lda_u32(add64(v164, splat64(524u64 as u64)), v496);
																	v506 = lda_u32(add64(v164, cat_w(add_r(v501, mul_r(splat(4u32 as u32), v481)), R([vdupq_n_u32(0); 1]))), v496);
																	v507 = bsl_r(v496, v506, v482);
																	v509 = lda_u32(add64(v164, splat64(488u64 as u64)), v496);
																	v514 = lda_u32(add64(v164, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v507)), R([vdupq_n_u32(0); 1]))), v496);
																	v515 = bsl_r(v496, v514, v483);
																	v519 = lda_u32(add64(v164, cat_w(add_r(v515, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v496);
																	(v522, v523, v524, v525, v526, v527) = (v496, splat(1u32 as u32), v484, v485, v486, v487);
																	'l142: loop {
																		'b161: {
																			v528 = any(&v522);
																			if v528 {
																				v538 = clt_r(v523, v519);
																				v539 = and_r(v522, v538);
																				v540 = any(&v539);
																				if v540 {
																					'b184: {
																						v543 = (l64(v164)[first(&v539)] as u64);
																						v544 = (l64(v173)[first(&v539)] as u64);
																						v545 = (words1(v182)[first(&v539)] as u32);
																						v546 = (words1(v481)[first(&v539)] as u32);
																						v547 = (words1(v523)[first(&v539)] as u32);
																						v548 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547);
																						if ((v548 == 0u32)) {
																							(v558, v559, v560, v561) = (v524, v525, v526, v527);
																							break 'b184;
																						} else {
																							v553 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547, v548);
																							if ((!v553)) {
																								(v558, v559, v560, v561) = (v524, v525, v526, v527);
																								break 'b184;
																							} else {
																								if v540 {
																									v571 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v548.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v539);
																									v572 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v88, v571);
																									v574 = lda_u32(add64(v572, splat64(328u64 as u64)), v539);
																									v576 = bsl_r(v539, ceq_r(v574, splat(810440018u32 as u32)), v524);
																									v577 = v576;
																									v578 = and_r(v539, v577);
																									v579 = bic_r(v539, v577);
																									v581 = lda_u32(add64(v572, splat64(332u64 as u64)), v578);
																									v583 = bsl_r(v579, splat(0u32 as u32), bsl_r(v578, v581, v525));
																									(v586, v587) = (v539, splat(16u32 as u32));
																									'l199: loop {
																										'b212: {
																											v588 = any(&v586);
																											if v588 {
																												v600 = clt_r(v587, mul_r(splat(2u32 as u32), v583));
																												v601 = and_r(v586, v600);
																												v602 = any(&v601);
																												if v602 {
																													v606 = bsl_r(v601, mul_r(v587, splat(2u32 as u32)), v587);
																													v607 = bic_r(v601, v279);
																													(v586, v587) = (v607, v606);
																													continue 'l199;
																												} else {
																													break 'b212;
																												}
																											} else {
																												break 'b212;
																											}
																										}
																										v590 = bic_r(v539, v279);
																										v592 = bsl_r(v590, add_r(v526, splat(1u32 as u32)), v526);
																										v596 = bsl_r(v590, add_r(v527, mul_r(splat(4u32 as u32), add_r(v587, v583))), v527);
																										(v558, v559, v560, v561) = (v576, v583, v592, v596);
																										break 'b184;
																									}
																								} else {
																									(v558, v559, v560, v561) = (v524, v525, v526, v527);
																									break 'b184;
																								}
																							}
																						}
																					}
																					v562 = bic_r(v539, v279);
																					v563 = any(&v562);
																					if v563 {
																						v611 = bsl_r(v562, add_r(v523, splat(1u32 as u32)), v523);
																						(v522, v523, v524, v525, v526, v527) = (v562, v611, v558, v559, v560, v561);
																						continue 'l142;
																					} else {
																						(v530, v531, v532, v533) = (v558, v559, v560, v561);
																						break 'b161;
																					}
																				} else {
																					(v530, v531, v532, v533) = (v524, v525, v526, v527);
																					break 'b161;
																				}
																			} else {
																				(v530, v531, v532, v533) = (v524, v525, v526, v527);
																				break 'b161;
																			}
																		}
																		v534 = bic_r(v496, v279);
																		v535 = any(&v534);
																		if v535 {
																			v615 = bsl_r(v534, add_r(v481, splat(1u32 as u32)), v481);
																			(v480, v481, v482, v483, v484, v485, v486, v487) = (v534, v615, v507, v515, v530, v531, v532, v533);
																			continue 'l116;
																		} else {
																			(v490, v491) = (v532, v533);
																			break 'b136;
																		}
																	}
																} else {
																	(v490, v491) = (v486, v487);
																	break 'b136;
																}
															} else {
																(v490, v491) = (v486, v487);
																break 'b136;
															}
														}
														v492 = any(&v460);
														if v492 {
															'b162: {
																v619 = cgt_r(v490, splat(8u32 as u32));
																v620 = and_r(v460, v619);
																v621 = any(&v620);
																if v621 {
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v620); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v626 = add64(v127, splat64(360u64 as u64));
																	sta_u32(v626, v620, splat(((2147483648u32 | 5u32)) as u32));
																	v629 = orr_r(v279, v620);
																	v632 = v629;
																	break 'b162;
																} else {
																	v632 = v279;
																	break 'b162;
																}
															}
															v633 = bic_r(v460, v632);
															v634 = any(&v633);
															if v634 {
																v636 = cat_w(v491, R([vdupq_n_u32(0); 1]));
																v637 = (l64(v127)[first(&v633)] as u64);
																v638 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v633, v637, 15u32, v636);
																v640 = ceq_r(v638, R([vdupq_n_u32(0); 1]));
																v641 = and_r(v633, v640);
																v642 = orr_r(v632, v641);
																v643 = bic_r(v633, v642);
																v644 = any(&v643);
																if v644 {
																	v647 = lda_u32(v189, v643);
																	v648 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v643, v88, v647);
																	(v651, v652) = (v643, splat(0u32 as u32));
																	'l197: loop {
																		'b208: {
																			v653 = any(&v651);
																			if v653 {
																				v662 = clt_r(v652, v457);
																				v663 = and_r(v651, v662);
																				v664 = any(&v663);
																				if v664 {
																					sta_u32(add64(v648, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v652)), R([vdupq_n_u32(0); 1]))), v663, splat(0u32 as u32));
																					v672 = bic_r(v663, v642);
																					v673 = any(&v672);
																					if v673 {
																						v677 = bsl_r(v672, add_r(v652, splat(1u32 as u32)), v652);
																						(v651, v652) = (v672, v677);
																						continue 'l197;
																					} else {
																						break 'b208;
																					}
																				} else {
																					break 'b208;
																				}
																			} else {
																				break 'b208;
																			}
																		}
																		sta_u32(add64(v648, splat64(320u64 as u64)), v643, v457);
																		sta_u32(add64(v648, cat_w(v462, R([vdupq_n_u32(0); 1]))), v643, v490);
																		(v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v643, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v464);
																		'l215: loop {
																			'b222: {
																				v689 = any(&v680);
																				if v689 {
																					v693 = clt_r(v681, v466);
																					v694 = and_r(v680, v693);
																					v695 = any(&v694);
																					if v695 {
																						v699 = lda_u32(add64(v164, splat64(524u64 as u64)), v694);
																						v704 = lda_u32(add64(v164, cat_w(add_r(v699, mul_r(splat(4u32 as u32), v681)), R([vdupq_n_u32(0); 1]))), v694);
																						v705 = bsl_r(v694, v704, v682);
																						v707 = lda_u32(add64(v164, splat64(488u64 as u64)), v694);
																						v712 = lda_u32(add64(v164, cat_w(add_r(v707, mul_r(splat(4u32 as u32), v705)), R([vdupq_n_u32(0); 1]))), v694);
																						v713 = bsl_r(v694, v712, v683);
																						v717 = lda_u32(add64(v164, cat_w(add_r(v713, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v694);
																						(v720, v721, v722, v723, v724, v725, v726) = (v694, splat(1u32 as u32), v684, v685, v686, v687, v688);
																						'l223: loop {
																							'b230: {
																								v727 = any(&v720);
																								if v727 {
																									v738 = clt_r(v721, v717);
																									v739 = and_r(v720, v738);
																									v740 = any(&v739);
																									if v740 {
																										'b235: {
																											v743 = (l64(v164)[first(&v739)] as u64);
																											v744 = (l64(v173)[first(&v739)] as u64);
																											v745 = (words1(v182)[first(&v739)] as u32);
																											v746 = (words1(v681)[first(&v739)] as u32);
																											v747 = (words1(v721)[first(&v739)] as u32);
																											v748 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747);
																											if ((v748 == 0u32)) {
																												(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																												break 'b235;
																											} else {
																												v753 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747, v748);
																												if ((!v753)) {
																													(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																													break 'b235;
																												} else {
																													if v740 {
																														v766 = v748.wrapping_sub(1u32);
																														v767 = (v766 & 255u32);
																														v768 = bsl_r(v739, v462, v722);
																														v769 = add_r(v768, splat(4u32 as u32));
																														v771 = add_r(v769, mul_r(splat(20u32 as u32), v723));
																														v776 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v767) as u64)).wrapping_mul(4u64)) as u64)), v739);
																														v777 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v88, v776);
																														v779 = lda_u32(add64(v777, splat64(328u64 as u64)), v739);
																														v781 = bsl_r(v739, ceq_r(v779, splat(810440018u32 as u32)), v724);
																														v782 = v781;
																														v783 = and_r(v739, v782);
																														v784 = bic_r(v739, v782);
																														v786 = lda_u32(add64(v777, splat64(332u64 as u64)), v783);
																														v788 = bsl_r(v784, splat(0u32 as u32), bsl_r(v783, v786, v725));
																														(v791, v792) = (v739, splat(16u32 as u32));
																														'l242: loop {
																															'b247: {
																																v793 = any(&v791);
																																if v793 {
																																	v822 = clt_r(v792, mul_r(splat(2u32 as u32), v788));
																																	v823 = and_r(v791, v822);
																																	v824 = any(&v823);
																																	if v824 {
																																		v828 = bsl_r(v823, mul_r(v792, splat(2u32 as u32)), v792);
																																		v829 = bic_r(v823, v642);
																																		(v791, v792) = (v829, v828);
																																		continue 'l242;
																																	} else {
																																		break 'b247;
																																	}
																																} else {
																																	break 'b247;
																																}
																															}
																															v795 = bic_r(v739, v642);
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, splat(v767 as u32));
																															v802 = add64(v648, cat_w(add_r(v771, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v802, v795, splat(v766.wrapping_shr(8u32 as u32) as u32));
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, v792);
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, v726);
																															v815 = add64(v648, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v815, v795, add_r(v726, mul_r(splat(4u32 as u32), v792)));
																															(v832, v833) = (v795, splat(0u32 as u32));
																															'l248: loop {
																																'b253: {
																																	v834 = any(&v832);
																																	if v834 {
																																		v844 = clt_r(v833, v792);
																																		v845 = and_r(v832, v844);
																																		v846 = any(&v845);
																																		if v846 {
																																			sta_u32(add64(v648, cat_w(add_r(v726, mul_r(splat(4u32 as u32), v833)), R([vdupq_n_u32(0); 1]))), v845, splat(0u32 as u32));
																																			v854 = bic_r(v845, v642);
																																			v855 = any(&v854);
																																			if v855 {
																																				v859 = bsl_r(v854, add_r(v833, splat(1u32 as u32)), v833);
																																				(v832, v833) = (v854, v859);
																																				continue 'l248;
																																			} else {
																																				break 'b253;
																																			}
																																		} else {
																																			break 'b253;
																																		}
																																	} else {
																																		break 'b253;
																																	}
																																}
																																v839 = bsl_r(v795, add_r(v726, mul_r(splat(4u32 as u32), add_r(v792, v788))), v726);
																																v841 = bsl_r(v795, add_r(v723, splat(1u32 as u32)), v723);
																																(v758, v759, v760, v761, v762) = (v768, v841, v781, v788, v839);
																																break 'b235;
																															}
																														}
																													} else {
																														(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																														break 'b235;
																													}
																												}
																											}
																										}
																										v763 = bic_r(v739, v642);
																										v764 = any(&v763);
																										if v764 {
																											v863 = bsl_r(v763, add_r(v721, splat(1u32 as u32)), v721);
																											(v720, v721, v722, v723, v724, v725, v726) = (v763, v863, v758, v759, v760, v761, v762);
																											continue 'l223;
																										} else {
																											(v729, v730, v731, v732, v733) = (v758, v759, v760, v761, v762);
																											break 'b230;
																										}
																									} else {
																										(v729, v730, v731, v732, v733) = (v722, v723, v724, v725, v726);
																										break 'b230;
																									}
																								} else {
																									(v729, v730, v731, v732, v733) = (v722, v723, v724, v725, v726);
																									break 'b230;
																								}
																							}
																							v734 = bic_r(v694, v642);
																							v735 = any(&v734);
																							if v735 {
																								v867 = bsl_r(v734, add_r(v681, splat(1u32 as u32)), v681);
																								(v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v734, v867, v705, v713, v729, v730, v731, v732, v733);
																								continue 'l215;
																							} else {
																								break 'b222;
																							}
																						}
																					} else {
																						break 'b222;
																					}
																				} else {
																					break 'b222;
																				}
																			}
																			if v644 {
																				sta_u32(v290, v643, v457);
																				v301 = v642;
																				break 'b32;
																			} else {
																				v301 = v642;
																				break 'b32;
																			}
																		}
																	}
																} else {
																	v301 = v642;
																	break 'b32;
																}
															} else {
																v301 = v632;
																break 'b32;
															}
														} else {
															v301 = v279;
															break 'b32;
														}
													}
												}
											} else {
												v301 = v279;
												break 'b32;
											}
										}
									} else {
										v301 = v279;
										break 'b32;
									}
								}
							} else {
								v301 = v279;
								break 'b32;
							}
						}
						v302 = bic_r(v280, v301);
						v303 = any(&v302);
						if v303 {
							'b47: {
								if v303 {
									(v875, v876, v877) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l46: loop {
										(v883, v884, v885) = (v302, splat(0u32 as u32), splat(0u32 as u32));
										'l50: loop {
											'b65: {
												v886 = any(&v883);
												if v886 {
													v897 = clt_r(v884, v184);
													v898 = and_r(v883, v897);
													v899 = any(&v898);
													if v899 {
														'b81: {
															v902 = (words1(v180)[first(&v898)] as u32);
															v903 = (words1(v182)[first(&v898)] as u32);
															v904 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v884, v902, v903);
															v905 = cne_r(v904, splat(4294967295u32 as u32));
															v906 = v905;
															v907 = and_r(v898, v906);
															v908 = any(&v907);
															if v908 {
																v911 = (words1(v180)[first(&v907)] as u32);
																v912 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v164, v173, v176, v884, v911);
																v914 = bsl_r(v907, ceq_r(v912, splat(v875 as u32)), v905);
																v917 = v914;
																break 'b81;
															} else {
																v917 = v905;
																break 'b81;
															}
														}
														'b105: {
															v918 = v917;
															v919 = and_r(v898, v918);
															v920 = any(&v919);
															if v920 {
																v922 = (l64(v179)[first(&v919)] as u64);
																v923 = (words1(v904)[first(&v919)] as u32);
																v924 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v919, v922, v923);
																v926 = bsl_r(v919, add_r(v885, splat(v924 as u32)), v885);
																v929 = v926;
																break 'b105;
															} else {
																v929 = v885;
																break 'b105;
															}
														}
														v930 = bic_r(v898, v301);
														v931 = any(&v930);
														if v931 {
															v934 = bsl_r(v930, add_r(v884, splat(1u32 as u32)), v884);
															(v883, v884, v885) = (v930, v934, v929);
															continue 'l50;
														} else {
															v888 = v929;
															break 'b65;
														}
													} else {
														v888 = v885;
														break 'b65;
													}
												} else {
													v888 = v885;
													break 'b65;
												}
											}
											'b83: {
												v890 = ceq_r(v888, splat(0u32 as u32));
												v891 = and_r(v302, v890);
												v892 = bic_r(v302, v891);
												v893 = bic_r(v892, v301);
												v894 = any(&v893);
												if v894 {
													v941 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v875) as u64)).wrapping_mul(4u64)) as u64)), v893);
													v942 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v88, v941);
													v943 = (words1(v888)[first(&v893)] as u32);
													v944 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v942, v943);
													v946 = ceq_r(v944, splat(4294967295u32 as u32));
													v947 = and_r(v893, v946);
													v948 = bic_r(v893, v946);
													v950 = bsl_r(v948, v944, bsl_r(v947, splat(268435455u32 as u32), v876));
													(v956, v957, v958, v959) = (v893, splat(0u32 as u32), v950, v877);
													'l82: loop {
														v960 = any(&v956);
														if v960 {
															v963 = clt_r(v957, v184);
															v964 = and_r(v956, v963);
															v965 = any(&v964);
															if v965 {
																'b129: {
																	v968 = (words1(v180)[first(&v964)] as u32);
																	v969 = (words1(v182)[first(&v964)] as u32);
																	v970 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v957, v968, v969);
																	v971 = ceq_r(v970, splat(4294967295u32 as u32));
																	v972 = v971;
																	v973 = bic_r(v964, v972);
																	v974 = any(&v973);
																	if v974 {
																		v977 = (words1(v180)[first(&v973)] as u32);
																		v978 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v973, v164, v173, v176, v957, v977);
																		v980 = bsl_r(v973, cne_r(v978, splat(v875 as u32)), v971);
																		v983 = v980;
																		break 'b129;
																	} else {
																		v983 = v971;
																		break 'b129;
																	}
																}
																'b145: {
																	v984 = v983;
																	v985 = bic_r(v964, v984);
																	v986 = any(&v985);
																	if v986 {
																		v988 = (l64(v179)[first(&v985)] as u64);
																		v989 = (words1(v970)[first(&v985)] as u32);
																		v990 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v985, v988, v989);
																		v992 = bsl_r(v985, splat(if ((v990 == 0u32)) { u32::MAX } else { 0 }), v983);
																		v995 = v992;
																		break 'b145;
																	} else {
																		v995 = v983;
																		break 'b145;
																	}
																}
																'b165: {
																	v996 = v995;
																	v997 = and_r(v964, v996);
																	v998 = bic_r(v964, v997);
																	v999 = bic_r(v998, v301);
																	v1000 = any(&v999);
																	if v1000 {
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v970), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v999, v958);
																		v1010 = cne_r(v958, splat(268435455u32 as u32));
																		v1011 = and_r(v999, v1010);
																		v1012 = any(&v1011);
																		if v1012 {
																			v1020 = (l64(v179)[first(&v1011)] as u64);
																			v1021 = (words1(v970)[first(&v1011)] as u32);
																			v1022 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
																			v1024 = bsl_r(v1011, add_r(v958, splat(v1022 as u32)), v958);
																			v1025 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
																			v1028 = bsl_w(v1011, add64(v959, splat64(((v1025 as u64)) as u64)), v959);
																			(v1015, v1016) = (v1024, v1028);
																			break 'b165;
																		} else {
																			(v1015, v1016) = (v958, v959);
																			break 'b165;
																		}
																	} else {
																		(v1015, v1016) = (v958, v959);
																		break 'b165;
																	}
																}
																v1017 = bic_r(v964, v301);
																v1018 = any(&v1017);
																if v1018 {
																	v1032 = bsl_r(v1017, add_r(v957, splat(1u32 as u32)), v957);
																	(v956, v957, v958, v959) = (v1017, v1032, v1015, v1016);
																	continue 'l82;
																} else {
																	(v953, v954) = (v950, v1016);
																	break 'b83;
																}
															} else {
																(v953, v954) = (v950, v959);
																break 'b83;
															}
														} else {
															(v953, v954) = (v950, v959);
															break 'b83;
														}
													}
												} else {
													(v953, v954) = (v876, v877);
													break 'b83;
												}
											}
											if v303 {
												v1035 = v875.wrapping_add(1u32);
												if v303 {
													if ((v1035 < 8u32)) {
														(v875, v876, v877) = (v1035, v953, v954);
														continue 'l46;
													} else {
														v879 = v954;
														break 'b47;
													}
												} else {
													v879 = v954;
													break 'b47;
												}
											} else {
												v879 = v954;
												break 'b47;
											}
										}
									}
								} else {
									v879 = splat64(0u64 as u64);
									break 'b47;
								}
							}
							if v303 {
								(v1045, v1046, v1047, v1048, v1049) = (v302, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v228);
								'l59: loop {
									'b78: {
										v1050 = any(&v1045);
										if v1050 {
											v1055 = clt_r(v1046, v184);
											v1056 = and_r(v1045, v1055);
											v1057 = any(&v1056);
											if v1057 {
												'b98: {
													v1060 = (l64(v164)[first(&v1056)] as u64);
													v1061 = (l64(v173)[first(&v1056)] as u64);
													v1062 = (l64(v176)[first(&v1056)] as u64);
													v1063 = (words1(v1046)[first(&v1056)] as u32);
													v1064 = (words1(v180)[first(&v1056)] as u32);
													v1065 = (words1(v182)[first(&v1056)] as u32);
													v1066 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064, v1065);
													v1067 = (v1066 == 4294967295u32);
													if v1067 {
														v1075 = splat(if v1067 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1071 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064);
														v1073 = bsl_r(v1056, ceq_r(v1071, R([vdupq_n_u32(0); 1])), splat(if v1067 { u32::MAX } else { 0 }));
														v1075 = v1073;
														break 'b98;
													}
												}
												'b123: {
													v1076 = v1075;
													v1077 = and_r(v1056, v1076);
													v1078 = bic_r(v1056, v1077);
													v1079 = bic_r(v1078, v301);
													v1080 = any(&v1079);
													if v1080 {
														v1083 = lda_u32(add64(v176, splat64(324u64 as u64)), v1079);
														v1084 = bsl_r(v1079, v1083, v1047);
														v1089 = bsl_r(v1079, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1084, v1046), splat(3u32 as u32)))), v1048);
														v1091 = add64(v176, cat_w(v1089, R([vdupq_n_u32(0); 1])));
														sta_u32(v1091, v1079, orr_r(splat(1610612736u32 as u32), v1049));
														v1095 = bsl_r(v1079, add_r(v1049, splat(1u32 as u32)), v1049);
														(v1098, v1099, v1100) = (v1084, v1089, v1095);
														break 'b123;
													} else {
														(v1098, v1099, v1100) = (v1047, v1048, v1049);
														break 'b123;
													}
												}
												v1101 = bic_r(v1056, v301);
												v1102 = any(&v1101);
												if v1102 {
													v1105 = bsl_r(v1101, add_r(v1046, splat(1u32 as u32)), v1046);
													(v1045, v1046, v1047, v1048, v1049) = (v1101, v1105, v1098, v1099, v1100);
													continue 'l59;
												} else {
													v1052 = v1100;
													break 'b78;
												}
											} else {
												v1052 = v1049;
												break 'b78;
											}
										} else {
											v1052 = v1049;
											break 'b78;
										}
									}
									if v303 {
										'b113: {
											sta_u32(add64(v284, splat64(320u64 as u64)), v302, v1052);
											if v303 {
												(v1112, v1113, v1114, v1115, v1116) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v879);
												'l112: loop {
													(v1122, v1123, v1124) = (v302, splat(0u32 as u32), splat(0u32 as u32));
													'l124: loop {
														'b141: {
															v1125 = any(&v1122);
															if v1125 {
																v1136 = clt_r(v1123, v184);
																v1137 = and_r(v1122, v1136);
																v1138 = any(&v1137);
																if v1138 {
																	'b156: {
																		v1141 = (l64(v164)[first(&v1137)] as u64);
																		v1142 = (l64(v173)[first(&v1137)] as u64);
																		v1143 = (l64(v176)[first(&v1137)] as u64);
																		v1144 = (words1(v1123)[first(&v1137)] as u32);
																		v1145 = (words1(v180)[first(&v1137)] as u32);
																		v1146 = (words1(v182)[first(&v1137)] as u32);
																		v1147 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145, v1146);
																		v1148 = (v1147 == v1112);
																		if v1148 {
																			v1151 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145);
																			v1153 = bsl_r(v1137, ceq_r(v1151, R([vdupq_n_u32(0); 1])), splat(if v1148 { u32::MAX } else { 0 }));
																			v1156 = v1153;
																			break 'b156;
																		} else {
																			v1156 = splat(if v1148 { u32::MAX } else { 0 });
																			break 'b156;
																		}
																	}
																	v1157 = v1156;
																	v1158 = and_r(v1137, v1157);
																	v1160 = bsl_r(v1158, add_r(v1124, splat(1u32 as u32)), v1124);
																	v1161 = bic_r(v1137, v301);
																	v1162 = any(&v1161);
																	if v1162 {
																		v1165 = bsl_r(v1161, add_r(v1123, splat(1u32 as u32)), v1123);
																		(v1122, v1123, v1124) = (v1161, v1165, v1160);
																		continue 'l124;
																	} else {
																		v1127 = v1160;
																		break 'b141;
																	}
																} else {
																	v1127 = v1124;
																	break 'b141;
																}
															} else {
																v1127 = v1124;
																break 'b141;
															}
														}
														'b158: {
															v1129 = ceq_r(v1127, splat(0u32 as u32));
															v1130 = and_r(v302, v1129);
															v1131 = bic_r(v302, v1130);
															v1132 = bic_r(v1131, v301);
															v1133 = any(&v1132);
															if v1133 {
																v1172 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1112) as u64)).wrapping_mul(4u64)) as u64)), v1132);
																v1173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v88, v1172);
																v1174 = (words1(v1127)[first(&v1132)] as u32);
																v1175 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v1173, v1174);
																v1177 = ceq_r(v1175, splat(4294967295u32 as u32));
																v1178 = and_r(v1132, v1177);
																v1179 = bic_r(v1132, v1177);
																v1181 = bsl_r(v1179, v1175, bsl_r(v1178, splat(268435455u32 as u32), v1113));
																(v1189, v1190, v1191, v1192, v1193, v1194) = (v1132, splat(0u32 as u32), v1114, v1115, v1181, v1116);
																'l157: loop {
																	v1195 = any(&v1189);
																	if v1195 {
																		v1198 = clt_r(v1190, v184);
																		v1199 = and_r(v1189, v1198);
																		v1200 = any(&v1199);
																		if v1200 {
																			'b198: {
																				v1203 = (l64(v164)[first(&v1199)] as u64);
																				v1204 = (l64(v173)[first(&v1199)] as u64);
																				v1205 = (l64(v176)[first(&v1199)] as u64);
																				v1206 = (words1(v1190)[first(&v1199)] as u32);
																				v1207 = (words1(v180)[first(&v1199)] as u32);
																				v1208 = (words1(v182)[first(&v1199)] as u32);
																				v1209 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207, v1208);
																				v1210 = (v1209 != v1112);
																				if v1210 {
																					v1217 = splat(if v1210 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1214 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207);
																					v1215 = bsl_r(v1199, v1214, splat(if v1210 { u32::MAX } else { 0 }));
																					v1217 = v1215;
																					break 'b198;
																				}
																			}
																			'b209: {
																				v1218 = v1217;
																				v1219 = and_r(v1199, v1218);
																				v1220 = bic_r(v1199, v1219);
																				v1221 = bic_r(v1220, v301);
																				v1222 = any(&v1221);
																				if v1222 {
																					v1225 = lda_u32(add64(v176, splat64(324u64 as u64)), v1221);
																					v1226 = bsl_r(v1221, v1225, v1191);
																					v1231 = bsl_r(v1221, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1226, v1190), splat(3u32 as u32)))), v1192);
																					v1233 = add64(v176, cat_w(v1231, R([vdupq_n_u32(0); 1])));
																					sta_u32(v1233, v1221, orr_r(splat(1610612736u32 as u32), v1193));
																					v1237 = cne_r(v1193, splat(268435455u32 as u32));
																					v1238 = and_r(v1221, v1237);
																					v1240 = bsl_r(v1238, add_r(v1193, splat(1u32 as u32)), v1193);
																					v1242 = bsl_w(v1238, add64(v1194, splat64(1u64 as u64)), v1194);
																					(v1245, v1246, v1247, v1248) = (v1226, v1231, v1240, v1242);
																					break 'b209;
																				} else {
																					(v1245, v1246, v1247, v1248) = (v1191, v1192, v1193, v1194);
																					break 'b209;
																				}
																			}
																			v1249 = bic_r(v1199, v301);
																			v1250 = any(&v1249);
																			if v1250 {
																				v1253 = bsl_r(v1249, add_r(v1190, splat(1u32 as u32)), v1190);
																				(v1189, v1190, v1191, v1192, v1193, v1194) = (v1249, v1253, v1245, v1246, v1247, v1248);
																				continue 'l157;
																			} else {
																				(v1184, v1185, v1186, v1187) = (v1181, v1245, v1246, v1248);
																				break 'b158;
																			}
																		} else {
																			(v1184, v1185, v1186, v1187) = (v1181, v1191, v1192, v1194);
																			break 'b158;
																		}
																	} else {
																		(v1184, v1185, v1186, v1187) = (v1181, v1191, v1192, v1194);
																		break 'b158;
																	}
																}
															} else {
																(v1184, v1185, v1186, v1187) = (v1113, v1114, v1115, v1116);
																break 'b158;
															}
														}
														if v303 {
															v1256 = v1112.wrapping_add(1u32);
															if v303 {
																if ((v1256 < 8u32)) {
																	(v1112, v1113, v1114, v1115, v1116) = (v1256, v1184, v1185, v1186, v1187);
																	continue 'l112;
																} else {
																	v1118 = v1187;
																	break 'b113;
																}
															} else {
																v1118 = v1187;
																break 'b113;
															}
														} else {
															v1118 = v1187;
															break 'b113;
														}
													}
												}
											} else {
												v1118 = v879;
												break 'b113;
											}
										}
										if v303 {
											v1264 = add64(v284, splat64(344u64 as u64));
											v1265 = lda_u64(v1264, v302);
											sta_u64(v1264, v302, add64(v1265, v1118));
											return ;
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
		} else {
			return ;
		}
	} else {
		ib19c6050f442ffd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20212532251c4c27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i0d91deb64c5526a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i209ee53e525c4092(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v112: u64;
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
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<1>;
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
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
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
			'b16: {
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
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3d6151815ab054(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v30: i64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: i64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v216: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v220: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	v4 = k;
	v15 = 0u32;
	v30 = 0i64;
	v35 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
	v36 = fla((cx.fp as u64).wrapping_add(12800), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(12808), 88);
	v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words1(iota(0)); stj_u64(v4, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(12816), 88);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
	{ let i = words1(iota(0)); stj_u64(v4, v42, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v44 = add64(v36, splat64(40u64 as u64));
	v45 = (cx.fp as u64).wrapping_add(20992);
	(((v45 as u64)) as *mut u64).write_unaligned(((!0u64)));
	v48 = (cx.fp as u64).wrapping_add(21000);
	(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v50 = (cx.fp as u64).wrapping_add(21504);
	core::ptr::copy((v45 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	v52 = (cx.fp as u64).wrapping_add(15616);
	core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), [(v52 as u64); 16], &v4, 16);
	v55 = add64(v36, splat64(56u64 as u64));
	(((v45 as u64)) as *mut u64).write_unaligned(0u64);
	(((v48 as u64)) as *mut i64).write_unaligned(v39);
	core::ptr::copy((v45 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	v59 = (cx.fp as u64).wrapping_add(16128);
	core::ptr::copy((v50 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), [(v59 as u64); 16], &v4, 16);
	v62 = fla((cx.fp as u64).wrapping_add(12872), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(12880), 88);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(12884), 88);
	v67 = add64(a1, splat64(20u64 as u64));
	v68 = lda_u32(v67, v4);
	{ let i = words1(iota(0)); stj_u32(v4, v68, |j| (((cx.fp as u64).wrapping_add(12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v4, splat(0u32 as u32), splat(v15 as u32), splat(v15 as u32), splat64(v30 as u64), splat64(v30 as u64), splat64(v30 as u64), splat(v15 as u32), splat(v15 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v81 = any(&v71);
			if v81 {
				v91 = mul_r(v72, splat(128u32 as u32));
				v92 = lda_u32(v67, v71);
				v94 = clt_r(v91, v92);
				v95 = and_r(v71, v94);
				v96 = any(&v95);
				if v96 {
					v100 = lda_u32(add64(a1, splat64(24u64 as u64)), v95);
					v102 = lda_u32(add64(a1, splat64(28u64 as u64)), v95);
					v104 = add_r(v100, mul_r(v72, v102));
					v105 = lda_u32(v67, v95);
					v106 = sub_r(v105, v91);
					v108 = clt_r(splat(128u32 as u32), v106);
					v109 = and_r(v95, v108);
					v110 = bic_r(v95, v108);
					v112 = bsl_r(v110, v106, bsl_r(v109, splat(128u32 as u32), v73));
					v113 = bsl_r(v95, v112, v74);
					v116 = lda_u64(add64(v35, cat_w(v104, R([vdupq_n_u32(0); 1]))), v95);
					v120 = lda_u64(add64(v35, cat_w(add_r(v104, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					v121 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v125 = lda_u64(add64(v35, cat_w(add_r(v104, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					{ let i = words1(iota(0)); stj_u64(v95, v125, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v131 = lda_u64(add64(v35, cat_w(add_r(v104, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					{ let i = words1(iota(0)); stj_u64(v95, v131, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v133 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v137 = lda_u64(add64(v35, cat_w(add_r(v104, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					{ let i = words1(iota(0)); stj_u64(v95, v137, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v139 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v143 = lda_u64(add64(v35, cat_w(add_r(v104, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					{ let i = words1(iota(0)); stj_u64(v95, v143, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v148 = lda_u32(add64(v35, cat_w(add_r(v104, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v95);
					v151 = add64(v35, cat_w(add_r(v104, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
					v152 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					sta_u64(v151, v95, v152);
					v156 = add64(v35, cat_w(add_r(v104, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
					v157 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					sta_u32(v156, v95, v157);
					v159 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v161 = lt64s(v116, v159);
					v162 = and_r(v95, v161);
					v163 = bic_r(v95, v161);
					v164 = bsl_w(v162, v116, v75);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v166 = bsl_w(v163, v165, v164);
					{ let i = words1(iota(0)); stj_u64(v95, v166, |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v170 = lt64s(v168, v120);
					v171 = and_r(v95, v170);
					v172 = bic_r(v95, v170);
					v173 = bsl_w(v171, v120, v76);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v175 = bsl_w(v172, v174, v173);
					{ let i = words1(iota(0)); stj_u64(v95, v175, |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v177 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v179 = lt64s(v177, v116);
					v180 = and_r(v95, v179);
					v181 = bic_r(v95, v179);
					v182 = bsl_w(v180, v116, v77);
					v183 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v184 = bsl_w(v181, v183, v182);
					{ let i = words1(iota(0)); stj_u64(v95, v184, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(19456), 16);
					if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v95, v44, v121);
					v188 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v95, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v95, 16);
					v191 = fla((cx.fp as u64).wrapping_add(19968), 16);
					i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v95, v55, v133);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v95, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v95, 16);
					v195 = and_r(v148, splat(65535u32 as u32));
					v196 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v95, add_r(v196, v195), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v199 = cat_w(v113, R([vdupq_n_u32(0); 1]));
					v200 = v120;
					v202 = sub64(v200, v116);
					v203 = { let w0 = l64(v202); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v205 = bsl_r(v95, (lo::<1, 2>(v203)), v78);
					v207 = bsl_r(v95, sub_r(splat(64u32 as u32), v205), v79);
					v209 = mul64(v199, cat_w(v207, R([vdupq_n_u32(0); 1])));
					v210 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v95, add64(v210, v209), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v216 = bsl_r(v95, orr_r(v80, cne_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v80);
					if v96 {
						v220 = bsl_r(v95, add_r(v72, splat(1u32 as u32)), v72);
						(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v95, v220, v112, v113, v166, v175, v184, v205, v207, v216);
						continue 'l1;
					} else {
						v83 = v216;
						break 'b6;
					}
				} else {
					v83 = v80;
					break 'b6;
				}
			} else {
				v83 = v80;
				break 'b6;
			}
		}
		'b11: {
			v84 = fla((cx.fp as u64).wrapping_add(12824), 88);
			v85 = lda_u32(v67, v4);
			v87 = ceq_r(v85, splat(0u32 as u32));
			v88 = bic_r(v4, v87);
			v89 = any(&v88);
			if v89 {
				v223 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v88, a0, a1, splat(0u32 as u32));
				v224 = bsl_w(v88, v223, splat64((0i64 as i64) as u64));
				v227 = v224;
				break 'b11;
			} else {
				v227 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words1(iota(0)); stj_u64(v4, v227, |j| (((cx.fp as u64).wrapping_add(12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v229 = fla((cx.fp as u64).wrapping_add(12832), 88);
			v230 = lda_u32(v67, v4);
			v232 = ceq_r(v230, splat(0u32 as u32));
			v233 = bic_r(v4, v232);
			v234 = any(&v233);
			if v234 {
				v236 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
				v237 = lda_u32(v67, v233);
				v239 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v233, a0, a1, sub_r(v237, splat(1u32 as u32)));
				v240 = lda_u32(v67, v233);
				v241 = ie33903d831e780bb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v233, v236, v239, v240);
				v242 = bsl_w(v233, v241, splat64((0i64 as i64) as u64));
				v245 = v242;
				break 'b14;
			} else {
				v245 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v4, v245, |j| (((cx.fp as u64).wrapping_add(12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v248 = add64(v35, cat_w(a2, R([vdupq_n_u32(0); 1])));
		v249 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
		sta_u64(v248, v4, v249);
		v253 = add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v254 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
		sta_u64(v253, v4, v254);
		v258 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v259 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v260 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64(v258, v4, v260);
		v264 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v265 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v266 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64(v264, v4, v266);
		v270 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v271 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v272 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64(v270, v4, v272);
		v276 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v277 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v278 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64(v276, v4, v278);
		v282 = add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
		v283 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
		sta_u64(v282, v4, v283);
		v287 = add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
		v288 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
		sta_u32(v287, v4, v288);
		v292 = add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
		v293 = ld_u32(((cx.fp as u64).wrapping_add(12884)) as *const u8, iota(0), 88);
		sta_u32(v292, v4, v293);
		v297 = add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
		v298 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
		sta_u64(v297, v4, v298);
		v302 = add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
		v303 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
		sta_u64(v302, v4, v303);
		v307 = add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
		v308 = ld_u64(((cx.fp as u64).wrapping_add(12832)) as *const u8, iota(0), 88);
		sta_u64(v307, v4, v308);
		v312 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v313 = v83;
		v314 = bic_r(v4, v313);
		sta_u32(v312, v4, bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b4cc9055cfe8a92(cx: Cx) {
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
	i8ce112decc331430(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b695bead5d2a914(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(16u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b82566d9f0aae84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = if2ce2962022f8ecf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, splat(v142 as u32), v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8badc6a6cf92ea70(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: u64;
	let mut v80: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v89: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v107: u64;
	let mut v99: u64;
	let mut v108: u64;
	let mut v111: u64;
	let mut v121: u64;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i37699740771b8245(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v61 as u32)) & v37))), v55);
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = iaadeb0b4a9a29a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u32).read_unaligned();
						v85 = (v84 as u64);
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = (((v84 as i32)) as u64);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v178 = ((((v175 as u64)).wrapping_shl(32u64 as u32)) | v85);
											v121 = v178;
											break 'b15;
										} else {
											v121 = 0u64;
											break 'b15;
										}
									}
								}
							}
							v122 = if any(&v4) { v121 } else { 0u64 };
							v107 = v122;
							break 'b12;
						}
					}
					v108 = if any(&v4) { v107 } else { 0u64 };
					v98 = v108;
					break 'b11;
				} else {
					v96 = (((a0.wrapping_add(((v75 as u64))) as u64)) as *const u64).read_unaligned();
					v98 = v96;
					break 'b11;
				}
			}
			v99 = if any(&v4) { v98 } else { 0u64 };
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bb4d51fbcb07a25(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i8198d795e8f05efe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i8198d795e8f05efe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c446570876f54dd(cx: Cx) {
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
	i5e49993096d32bc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c584e3fc751665a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26624);
				i5450d3a007d04686(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20172);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35328);
				i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(37632);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(40960);
				i2be8a1d2432af8c3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44288);
				idcb702c5305f2e58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 352);
				i7181ff1a4f2e69cc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cad0203a40fc250(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v7 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v1, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v1, 208);
	v12 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v17 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v18 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v1, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v1, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return v26;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ce112decc331430(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v126: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: u32;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v201: R<1>;
	let mut v204: u32;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v220: R<1>;
	let mut v222: u32;
	let mut v229: u32;
	let mut v237: u32;
	v7 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v7, v102);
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
		v113 = and_r(v7, v112);
		v114 = bic_r(v7, v113);
		v115 = any(&v114);
		if v115 {
			'b13: {
				v126 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v67 as u64) as *const u8, (v126 as u64) as *mut u8, 176);
				v129 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v114, v126, v129);
				v131 = (((v84 as u64)) as *const u64).read_unaligned();
				v133 = v130.wrapping_add(((v131 as u64)));
				v135 = (((v133.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v133.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v135 < v137)) {
					v143 = v135;
					break 'b13;
				} else {
					v143 = v137;
					break 'b13;
				}
			}
			v145 = cge_r(v95, splat(v143 as u32));
			v146 = and_r(v114, v145);
			v147 = orr_r(v113, v146);
			v148 = bic_r(v114, v147);
			v149 = any(&v148);
			if v149 {
				v151 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 0u32);
				v153 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v67, (lo::<1, 2>(v151)));
				v154 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 1u32);
				v155 = lo::<1, 2>(v154);
				v156 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 2u32);
				v157 = lo::<1, 2>(v156);
				v158 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v148, 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v161 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v163 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v165 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v167 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v169 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v171 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v173 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v177 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v157, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v180, v181) = (v148, splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v182 = any(&v180);
						if v182 {
							v189 = clt_r(v181, v177);
							v190 = and_r(v180, v189);
							v191 = any(&v190);
							if v191 {
								v194 = (words1(v181)[first(&v190) & 15] as u32);
								ie8349a28708e4583(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v190, v158, v153, v155, v157, v194);
								v196 = bic_r(v190, v147);
								v197 = any(&v196);
								if v197 {
									v201 = bsl_r(v196, add_r(v181, splat(1u32 as u32)), v181);
									(v180, v181) = (v196, v201);
									continue 'l16;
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
					v185 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v67, v185);
					if v149 {
						v204 = 0u32;
						'l26: loop {
							'b30: {
								if v149 {
									v209 = 0u32;
									'l29: loop {
										v211 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v95));
										v212 = 4u32.wrapping_mul(v204);
										v214 = add_r(add_r(v211, splat(v212 as u32)), splat(v209 as u32));
										v216 = add64(splat64(v186 as u64), cat_w(v214, R([vdupq_n_u32(0); 1])));
										v218 = ((v204 as u64)).wrapping_mul(4u64);
										v220 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v218 as u64))) as *const u8, iota(0), 32);
										v222 = 24u32.wrapping_sub(8u32.wrapping_mul(v209));
										{ let i = words1(v214); stj_u8(v148, and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((v222 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v149 {
											v229 = v209.wrapping_add(1u32);
											if v149 {
												if ((v229 < 4u32)) {
													v209 = v229;
													continue 'l29;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							}
							if v149 {
								v237 = v204.wrapping_add(1u32);
								if v149 {
									if ((v237 < 8u32)) {
										v204 = v237;
										continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d06c08f4ea0c26c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v29: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v72: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v23);
					if v29 {
						v38 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v40 = clt_r(v24, v38);
						v41 = and_r(v23, v40);
						v42 = any(&v41);
						if v42 {
							v46 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v49 = lda_u32(add64(a0, cat_w(v46, R([vdupq_n_u32(0); 1]))), v41);
							v50 = bsl_r(v41, v49, v25);
							v51 = ceq_r(v50, splat(32u32 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v55 = bsl_r(v53, sub_r(v26, splat(1u32 as u32)), v26);
							v58 = bsl_r(v53, ceq_r(v26, splat(0u32 as u32)), v51);
							v59 = and_r(v41, v58);
							v63 = lda_u8(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v59);
							v65 = bsl_r(v59, v63, v27);
							v66 = orr_r(v28, v59);
							v67 = bic_r(v41, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27, v28) = (v67, v72, v50, v55, v65, v66);
								continue 'l3;
							} else {
								(v31, v32, v33) = (v66, v55, v65);
								break 'b9;
							}
						} else {
							(v31, v32, v33) = (v28, v26, v27);
							break 'b9;
						}
					} else {
						(v31, v32, v33) = (v28, v26, v27);
						break 'b9;
					}
				}
				v34 = bic_r(v1, v31);
				v35 = bsl_r(v34, v32, v33);
				v21 = v35;
				break 'b4;
			}
		} else {
			v19 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d266da0678cea6c(cx: Cx) {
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
	i640a3cce9a133069(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d36d517b7a4de09(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = iead3abf6e79a2320(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dfd9122e273167a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v31: i32;
	let mut v32: i64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v74: bool;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v176: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v168: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v223: u32;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v233: R<1>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v279: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v439: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v441: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: u32;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: u32;
	let mut v464: bool;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v486: u32;
	let mut v488: u32;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v348: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: u64;
	let mut v558: R<1>;
	let mut v380: u64;
	let mut v381: u32;
	let mut v366: R<2>;
	let mut v349: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: u64;
	let mut v372: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v415: R<2>;
	let mut v573: u32;
	let mut v575: u32;
	let mut v576: R<2>;
	let mut v580: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v594: R<2>;
	let mut v598: R<2>;
	let mut v596: R<2>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v387: u32;
	let mut v426: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: u64;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v390: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v31 = 0i32;
		v32 = 0i64;
		v35 = 0u64;
		v36 = (cx.fp as u64).wrapping_add(7936);
		v37 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v39 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v39 as u32)));
		v42 = (cx.fp as u64).wrapping_add(19204);
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v44 as u32)));
		v47 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v49 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 8);
		core::ptr::copy((v49 as u64) as *const u8, (v36 as u64) as *mut u8, 8);
		v52 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v55 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v55 as u32)));
		v59 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v59 as u32)));
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v63 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 8);
		core::ptr::copy((v63 as u64) as *const u8, (v52 as u64) as *mut u8, 8);
		v66 = (cx.fp as u64).wrapping_add(7940);
		v67 = (((v66 as u64)) as *const u32).read_unaligned();
		v68 = (v67 != 4294967295u32);
		if v68 {
			v70 = (!a2);
			if v70 {
				v73 = v70;
				break 'b5;
			} else {
				v77 = (cx.fp as u64).wrapping_add(8452);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 4294967295u32);
				v73 = v79;
				break 'b5;
			}
		} else {
			v73 = v68;
			break 'b5;
		}
	}
	'b8: {
		v74 = (a5 != 0u64);
		if v74 {
			v81 = (cx.fp as u64).wrapping_add(8452);
			v82 = (((v81 as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 4294967295u32);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v74;
			break 'b8;
		}
	}
	'b11: {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v88 = fla((cx.fp as u64).wrapping_add(10240), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v36);
		v90 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v94 = fla((cx.fp as u64).wrapping_add(11776), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v52);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v98 = splat(if v73 { u32::MAX } else { 0 });
		v99 = and_r(v3, v98);
		v100 = bic_r(v3, v98);
		v101 = fla((cx.fp as u64).wrapping_add(9488), 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
		v103 = bsl_r(v100, splat(0u32 as u32), v102);
		if a2 {
			v105 = splat(if v86 { u32::MAX } else { 0 });
			v106 = bic_r(v3, v105);
			v107 = and_r(v106, v98);
			v108 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v109 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v112 = orr_r(splat(if v86 { u32::MAX } else { 0 }), and_r(splat(if v73 { u32::MAX } else { 0 }), ceq_r(v109, R([vdupq_n_u32(0); 1]))));
			v115 = v112;
			break 'b11;
		} else {
			v115 = splat(if a2 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	v116 = v115;
	v117 = and_r(v3, v116);
	v118 = bic_r(v3, v116);
	v119 = fla((cx.fp as u64).wrapping_add(11024), 24);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
	v121 = bsl_r(v118, splat(0u32 as u32), v120);
	v122 = (v73 & a2);
	v123 = splat(if v122 { u32::MAX } else { 0 });
	v124 = and_r(v3, v123);
	v125 = fla((cx.fp as u64).wrapping_add(9492), 24);
	v126 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
	v128 = and_r(splat(if v122 { u32::MAX } else { 0 }), ceq_r(v126, R([vdupq_n_u32(0); 1])));
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135, v136) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l12: loop {
		'b17: {
			v137 = any(&v133);
			if v137 {
				v140 = clt_r(v134, v103);
				v141 = and_r(v133, v140);
				v142 = any(&v141);
				if v142 {
					'b22: {
						v145 = iecf8c8d583771aed(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, splat64(a0 as u64), v87, v134);
						v146 = cne_r(v145, splat(4294967295u32 as u32));
						v147 = v146;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v152 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v153 = ia106a8a6de0faaa8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, splat64(a0 as u64), a1, a2, v145, v152);
							v155 = bsl_r(v148, cne_r(v153, splat((0i64 as i32) as u32)), v146);
							v158 = v155;
							break 'b22;
						} else {
							v158 = v146;
							break 'b22;
						}
					}
					v159 = v158;
					v160 = and_r(v141, v159);
					v161 = bic_r(v141, v159);
					v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v135));
					v165 = bsl_r(v141, add_r(v136, v163), v136);
					if v142 {
						v168 = bsl_r(v141, add_r(v134, splat(a7 as u32)), v134);
						(v133, v134, v135, v136) = (v141, v168, v163, v165);
						continue 'l12;
					} else {
						(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v165);
						break 'b17;
					}
				} else {
					(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
					break 'b17;
				}
			} else {
				(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
				break 'b17;
			}
		}
		'l17: loop {
			'b25: {
				v176 = any(&v171);
				if v176 {
					v188 = clt_r(v172, v121);
					v189 = and_r(v171, v188);
					v190 = any(&v189);
					if v190 {
						'b34: {
							v194 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v195 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v196 = i85912b636a0f3f74(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v189, splat64(a0 as u64), v93, splat64(v52 as u64), v194, v172, v195);
							v200 = ceq_r(v196, splat((0i64 as i32) as u32));
							v201 = and_r(v189, v200);
							v202 = bic_r(v189, v201);
							v203 = any(&v202);
							if v203 {
								v206 = splat(if v86 { u32::MAX } else { 0 });
								v207 = and_r(v202, v206);
								v208 = bic_r(v202, v206);
								v210 = bsl_r(v208, splat(0u32 as u32), bsl_r(v207, splat(1u32 as u32), v173));
								v212 = bsl_r(v202, add_r(v174, v210), v174);
								v213 = v128;
								v214 = and_r(v202, v213);
								v215 = any(&v214);
								if v215 {
									v223 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v225 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v226 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v227 = ie28f468e2c38688f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v214, a0, v36, v223, v225, v226, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v131);
									v229 = bsl_r(v214, add_r(v175, v227), v175);
									(v218, v219, v220) = (v210, v212, v229);
									break 'b34;
								} else {
									(v218, v219, v220) = (v210, v212, v175);
									break 'b34;
								}
							} else {
								(v218, v219, v220) = (v173, v174, v175);
								break 'b34;
							}
						}
						if v190 {
							v233 = bsl_r(v189, add_r(v172, splat(a7 as u32)), v172);
							(v171, v172, v173, v174, v175) = (v189, v233, v218, v219, v220);
							continue 'l17;
						} else {
							(v178, v179) = (v220, v219);
							break 'b25;
						}
					} else {
						(v178, v179) = (v175, v174);
						break 'b25;
					}
				} else {
					(v178, v179) = (v175, v174);
					break 'b25;
				}
			}
			'b37: {
				v180 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v178, a6, a7, a8);
				v181 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v179, a6, a7, a8);
				v183 = ceq_r(a6, splat(0u32 as u32));
				v184 = and_r(v3, v183);
				v185 = any(&v184);
				if v185 {
					'b40: {
						v236 = a9.wrapping_add(0u64);
						v237 = and_r(v184, v98);
						v238 = bic_r(v184, v98);
						v239 = any(&v237);
						if v239 {
							v250 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v237, a3, v180);
							v253 = v250;
							break 'b40;
						} else {
							v253 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v236 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v238, splat(4294967295u32 as u32), v253))[last(&v184)] as u32));
						v256 = a9.wrapping_add(4u64);
						v257 = splat(if v86 { u32::MAX } else { 0 });
						v258 = and_r(v184, v257);
						v259 = bic_r(v184, v257);
						v260 = any(&v258);
						if v260 {
							v262 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v258, a5, v181);
							v265 = v262;
							break 'b46;
						} else {
							v265 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v256 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v259, splat(4294967295u32 as u32), v265))[last(&v184)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v244 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v245 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v247 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v247 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v3, splat(0u32 as u32), splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l41: loop {
				'b49: {
					v279 = any(&v269);
					if v279 {
						v282 = clt_r(v270, v103);
						v283 = and_r(v269, v282);
						v284 = any(&v283);
						if v284 {
							'b54: {
								v287 = add_r(v270, a6);
								v288 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v283, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v291 = clt_r(v287, v103);
								v292 = and_r(v283, v291);
								v293 = bic_r(v283, v291);
								v294 = any(&v292);
								if v294 {
									v297 = iecf8c8d583771aed(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v292, splat64(a0 as u64), v87, v287);
									v298 = bsl_r(v292, v297, v271);
									v301 = v298;
									break 'b54;
								} else {
									v301 = v271;
									break 'b54;
								}
							}
							'b62: {
								v302 = bsl_r(v293, splat(4294967295u32 as u32), v301);
								v304 = cne_r(v302, splat(4294967295u32 as u32));
								v305 = and_r(v283, v304);
								v306 = bic_r(v283, v304);
								v307 = any(&v305);
								if v307 {
									v309 = ia106a8a6de0faaa8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v305, splat64(a0 as u64), a1, a2, v302, v288);
									v310 = bsl_r(v305, v309, v272);
									v313 = v310;
									break 'b62;
								} else {
									v313 = v272;
									break 'b62;
								}
							}
							'b70: {
								v314 = bsl_r(v306, splat((0i64 as i32) as u32), v313);
								v315 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v316 = cne_r(v314, splat((0i64 as i32) as u32));
								v317 = v316;
								v318 = and_r(v283, v317);
								v319 = bic_r(v283, v317);
								v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v273));
								v322 = fla((cx.fp as u64).wrapping_add(16896), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v321, a6, a7, a8);
								v324 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v283, 8);
								v327 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v331 = and_r(v316, ceq_r(v314, splat(v131 as u32)));
								v332 = and_r(v283, v331);
								v333 = bic_r(v283, v331);
								v335 = bsl_r(v333, splat(0u32 as u32), bsl_r(v332, splat(1u32 as u32), v274));
								v336 = fla((cx.fp as u64).wrapping_add(17408), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v335, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v283, 8);
								v342 = and_r(v316, splat(if ((v244 != 4294967295u32)) { u32::MAX } else { 0 }));
								v343 = and_r(v283, v342);
								v344 = any(&v343);
								if v344 {
									'b74: {
										if v344 {
											v380 = a1.wrapping_add(32u64);
											v381 = (((v380 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v381)) {
												(v351, v352) = (0u32, v276);
												'l79: loop {
													v353 = add_r(splat(v244 as u32), v275);
													v354 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v355 = add_r(v353, v354);
													v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
													v357 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v356, v302);
													v358 = fla((cx.fp as u64).wrapping_add(25344), 80);
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v357);
													v360 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v343, 80);
													v362 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, v358, v302, splat(v351 as u32));
													v363 = bsl_w(v343, v362, v352);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v343, a3, v355, v351, v363);
													if v344 {
														v387 = v351.wrapping_add(1u32);
														if v344 {
															v390 = (((v380 as u64)) as *const u32).read_unaligned();
															if ((v387 < v390)) {
																(v351, v352) = (v387, v363);
																continue 'l79;
															} else {
																v366 = v363;
																break 'b74;
															}
														} else {
															v366 = v363;
															break 'b74;
														}
													} else {
														v366 = v363;
														break 'b74;
													}
												}
											} else {
												v366 = v276;
												break 'b74;
											}
										} else {
											v366 = v276;
											break 'b74;
										}
									}
									v367 = add_r(splat(v244 as u32), v275);
									v368 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v369 = add_r(v367, v368);
									v371 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v372 = mul_r(splat(4u32 as u32), v369);
									{ let i = words1(v372); stj_u32(v343, v314, |j| ((0u64.wrapping_add((v371 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v343, a3, v369, v314);
									v348 = v366;
									break 'b70;
								} else {
									v348 = v276;
									break 'b70;
								}
							}
							'b80: {
								v349 = any(&v332);
								if v349 {
									v396 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v397 = add_r(v277, v396);
									v398 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v400 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v401 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v398, v302);
									v402 = fla((cx.fp as u64).wrapping_add(25344), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v401);
									v404 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v332, 80);
									v406 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, v402, v302, splat(v400 as u32));
									v407 = bsl_w(v332, v406, v278);
									v409 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v397));
									{ let i = words1(v409); stj_u64(v332, v407, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v415 = v407;
									break 'b80;
								} else {
									v415 = v278;
									break 'b80;
								}
							}
							v416 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v417 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v419 = bsl_r(v283, add_r(v275, v417), v275);
							v420 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v421 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v423 = bsl_r(v283, add_r(v277, v421), v277);
							if v284 {
								v426 = bsl_r(v283, add_r(v270, splat(a7 as u32)), v270);
								(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v283, v426, v302, v314, v321, v335, v419, v348, v423, v415);
								continue 'l41;
							} else {
								(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v419, v423);
								break 'b49;
							}
						} else {
							(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
							break 'b49;
						}
					} else {
						(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
						break 'b49;
					}
				}
				'l49: loop {
					'b57: {
						v439 = any(&v429);
						if v439 {
							v447 = clt_r(v430, v121);
							v448 = and_r(v429, v447);
							v449 = any(&v448);
							if v449 {
								'b63: {
									v452 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v448, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v454 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v456 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v458 = i85912b636a0f3f74(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, splat64(a0 as u64), v93, splat64(v52 as u64), v456, add_r(v430, a6), v452);
									{ let i = words1(iota(0)); stj_u32(v448, v458, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v461 = ceq_r(v460, splat((1i64 as i32) as u32));
									v463 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v464 = (v463 != 0u32);
									v465 = and_r(v461, splat(1));
									v468 = cne_r(v465, splat(((v464 as i32)) as u32));
									v469 = and_r(v448, v468);
									v470 = bic_r(v448, v468);
									v472 = bsl_r(v470, splat((-1i64 as i32) as u32), bsl_r(v469, splat((1i64 as i32) as u32), v431));
									v473 = v472;
									v474 = v128;
									v475 = and_r(v448, v474);
									v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v479 = and_r(v128, cne_r(v476, splat((0i64 as i32) as u32)));
									v480 = and_r(v448, v479);
									v481 = bic_r(v448, v479);
									v482 = any(&v480);
									if v482 {
										v486 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v488 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v489 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v491 = id9746ec929461c69(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v480, a0, v36, v486, v488, v489, v473, 0u64, 0u32, 0u64, 0u32, v131);
										v492 = bsl_r(v480, v491, v432);
										v495 = v492;
										break 'b63;
									} else {
										v495 = v432;
										break 'b63;
									}
								}
								'b71: {
									v496 = bsl_r(v481, splat(0u32 as u32), v495);
									v497 = v496;
									v498 = fla((cx.fp as u64).wrapping_add(16640), 8);
									v499 = splat(if v86 { u32::MAX } else { 0 });
									v500 = and_r(v448, v499);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v504 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v501, splat((0i64 as i32) as u32)));
									v505 = and_r(v448, v504);
									v506 = bic_r(v448, v504);
									v508 = bsl_r(v506, splat(0u32 as u32), bsl_r(v505, splat(1u32 as u32), v433));
									v509 = fla((cx.fp as u64).wrapping_add(16896), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v508, a6, a7, a8);
									v511 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v448, 8);
									v514 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v515 = v497;
									v516 = fla((cx.fp as u64).wrapping_add(17408), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v515, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v448, 8);
									v520 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v521 = v473;
									v524 = ceq_r(v521, splat(v131 as u32));
									v525 = and_r(v448, v524);
									v526 = bic_r(v448, v524);
									v528 = bsl_r(v526, splat(0u32 as u32), bsl_r(v525, v515, v434));
									v529 = fla((cx.fp as u64).wrapping_add(17920), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v528, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v448, 8);
									v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v535 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v533, splat((0i64 as i32) as u32)));
									v536 = v535;
									v537 = and_r(v448, v536);
									v538 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
									v541 = and_r(v535, cne_r(v538, splat(4294967295u32 as u32)));
									v542 = and_r(v448, v541);
									v543 = any(&v542);
									if v543 {
										v545 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v546 = add_r(v545, v435);
										v547 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v548 = add_r(v546, v547);
										v549 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v542, a5, v548, 0u32, v549);
										v551 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v552 = add_r(v551, v435);
										v553 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v554 = add_r(v552, v553);
										v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v557 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v558 = mul_r(splat(4u32 as u32), v554);
										{ let i = words1(v558); stj_u32(v542, v555, |j| ((0u64.wrapping_add((v557 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v542, a5, v554, v555);
										break 'b71;
									} else {
										break 'b71;
									}
								}
								'b83: {
									v568 = cne_r(v515, splat(0u32 as u32));
									v569 = and_r(v448, v568);
									v570 = any(&v569);
									if v570 {
										'b88: {
											v573 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v575 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v576 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v244 != 4294967295u32)) {
												v594 = bsl_w(v569, splat64(a3 as u64), v436);
												v598 = v594;
												break 'b88;
											} else {
												v596 = bsl_w(v569, splat64(0u64 as u64), v436);
												v598 = v596;
												break 'b88;
											}
										}
										v599 = add_r(splat(v244 as u32), v437);
										v600 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v601 = add_r(v599, v600);
										v602 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v603 = add_r(v438, v602);
										v604 = (l64(v598)[first(&v569) & 15] as u64);
										v605 = ib8e88951ab1c487e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v569, a0, v36, v573, v575, v576, v521, v604, v601, a4, v603, v131);
										v580 = v598;
										break 'b83;
									} else {
										v580 = v436;
										break 'b83;
									}
								}
								v581 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v582 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v584 = bsl_r(v448, add_r(v435, v582), v435);
								v585 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v586 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v588 = bsl_r(v448, add_r(v437, v586), v437);
								v589 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v590 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v592 = bsl_r(v448, add_r(v438, v590), v438);
								if v449 {
									v608 = bsl_r(v448, add_r(v430, splat(a7 as u32)), v430);
									(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v448, v608, v472, v496, v508, v528, v584, v580, v588, v592);
									continue 'l49;
								} else {
									v441 = v592;
									break 'b57;
								}
							} else {
								v441 = v438;
								break 'b57;
							}
						} else {
							v441 = v438;
							break 'b57;
						}
					}
					v443 = (words1(v441)[first(&v3) & 15] as u32);
					v444 = id1fbcd43484ba5e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v443, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e3211e560709fda(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, splat(a2 as u32));
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e3a41c0f673d63f(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: bool;
	let mut v8: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v20 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v18 = i97aeaddc116d122b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
			(v22, v23, v24, v25, v26) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = clt_r(v23, v18);
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = ib558ca5c11817299(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v14, v23);
								v41 = v40;
								v42 = and_r(v36, v41);
								v43 = any(&v42);
								if v43 {
									v46 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v14, v23);
									v47 = fla((cx.fp as u64).wrapping_add(14592), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v46);
									v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
									cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
									v51 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v47, v23, splat(2u32 as u32));
									v52 = bsl_w(v42, v51, v24);
									v54 = bsl_r(v42, eq64(v52, a1), v40);
									(v57, v58) = (v54, v52);
									break 'b12;
								} else {
									(v57, v58) = (v40, v24);
									break 'b12;
								}
							}
							v59 = v57;
							v60 = and_r(v36, v59);
							v61 = bsl_r(v60, splat(if true { u32::MAX } else { 0 }), v25);
							v62 = orr_r(v26, v60);
							v63 = bic_r(v36, v62);
							v64 = any(&v63);
							if v64 {
								v67 = bsl_r(v63, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v63, v67, v58, v61, v62);
								continue 'l4;
							} else {
								(v29, v30) = (v62, v61);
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
				v31 = bic_r(v2, v29);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
				v20 = v32;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e48a5a3e125ba13(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v16: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v141: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v16 = 0i64;
		v17 = (l64(a0)[first(&v1) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(240u64 as u64)), v1);
			v30 = add64(a1, splat64(20u64 as u64));
			v31 = lda_u32(v30, v1);
			v34 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v31, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
			(v40, v41, v42) = (v1, v34, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v40);
					if v43 {
						v70 = cgt_r(sub_r(v41, v42), splat(1u32 as u32));
						v71 = and_r(v40, v70);
						v72 = any(&v71);
						if v72 {
							v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v41).0[r], vdupq_n_s32(-1))));
							v78 = lda_u32(add64(a1, splat64(24u64 as u64)), v71);
							v80 = lda_u32(add64(a1, splat64(28u64 as u64)), v71);
							v86 = lda_u32(add64(v29, cat_w(add_r(add_r(v78, mul_r(v76, v80)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
							v88 = cle_r(v86, a2);
							v89 = and_r(v71, v88);
							v90 = bic_r(v71, v88);
							v91 = bsl_r(v89, v76, v42);
							v92 = bsl_r(v90, v76, v41);
							(v40, v41, v42) = (v71, v92, v91);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v45 = mul_r(v42, splat(128u32 as u32));
					v46 = lda_u32(v30, v1);
					v47 = add_r(v45, splat(128u32 as u32));
					v49 = clt_r(v46, v47);
					v50 = bic_r(v1, v49);
					v51 = bsl_r(v50, v47, v46);
					v53 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
					v55 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
					v61 = lda_u32(add64(v29, cat_w(add_r(add_r(v53, mul_r(v42, v55)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
					v63 = cgt_r(v45, splat(0u32 as u32));
					v64 = and_r(v1, v63);
					v65 = bic_r(v1, v63);
					v66 = any(&v64);
					if v66 {
						v96 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v64, a0, a1, sub_r(v45, splat(1u32 as u32)));
						v99 = v96;
						break 'b12;
					} else {
						v99 = splat64(v16 as u64);
						break 'b12;
					}
				}
				v100 = bsl_w(v65, splat64((0i64 as i64) as u64), v99);
				(v102, v103, v104, v105, v106, v107) = (v1, v45, v100, v61, splat(v8 as u32), v5);
				'l13: loop {
					'b18: {
						v108 = any(&v102);
						if v108 {
							v116 = clt_r(v103, v51);
							v117 = and_r(v102, v116);
							v118 = any(&v117);
							if v118 {
								v121 = i478eefbc8f767501(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, a0, a1, v103);
								v122 = ceq_r(v103, splat(0u32 as u32));
								v125 = orr_r(v122, ne64(v121, v104));
								v126 = and_r(v117, v125);
								v128 = ceq_r(v105, a2);
								v129 = and_r(v126, v128);
								v130 = bsl_r(v129, v103, v106);
								v131 = orr_r(v107, v129);
								v132 = bic_r(v126, v131);
								v134 = bsl_r(v132, add_r(v105, splat(1u32 as u32)), v105);
								v135 = bic_r(v117, v131);
								v136 = bsl_w(v135, v121, v104);
								v137 = any(&v135);
								if v137 {
									v141 = bsl_r(v135, add_r(v103, splat(1u32 as u32)), v103);
									(v102, v103, v104, v105, v106, v107) = (v135, v141, v136, v134, v130, v131);
									continue 'l13;
								} else {
									(v110, v111) = (v131, v130);
									break 'b18;
								}
							} else {
								(v110, v111) = (v107, v106);
								break 'b18;
							}
						} else {
							(v110, v111) = (v107, v106);
							break 'b18;
						}
					}
					v112 = bic_r(v1, v110);
					v113 = bsl_r(v112, v51, v111);
					v38 = v113;
					break 'b4;
				}
			}
		} else {
			v36 = i339c3bcb6d5abc52(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}


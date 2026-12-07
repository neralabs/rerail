//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbce89ac1c318695(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v250: u32;
	let mut v254: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: u32;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v357: R<2>;
	let mut v359: u32;
	let mut v363: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(45568);
	ifda0216f638d56dc(cx, fp.wrapping_add(28672), v16, v69.wrapping_sub(v70));
	v73 = fla((fp as u64).wrapping_add(7936), 176);
	v74 = (l64(v73)[first(&v16) & 7] as u64);
	core::ptr::copy((v74 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v76 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v16, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v16, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v67) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v96 = v95.wrapping_add(360u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v16, v117);
			v119 = bic_r(v16, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v123);
				v126 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v126);
				v129 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v130 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v129);
				v132 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v132);
				v135 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v135);
				v138 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v139 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v138);
				v140 = v136.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v110), splat(3u32 as u32))));
				v148 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v119, v145), 1);
				v150 = cne_r(v148, splat(1610612737u32 as u32));
				v151 = and_r(v119, v150);
				v152 = orr_r(v118, v151);
				v153 = bic_r(v119, v152);
				v154 = any(&v153);
				if v154 {
					'b16: {
						v157 = (((v87 as u64)) as *const u32).read_unaligned();
						v159 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = (((v140 as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v110), splat(0u32 as u32))));
						v167 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v153, v164), 1);
						v168 = ie50afa1099bab5a1(cx, fp.wrapping_add(28672), v153, v124, v167, v157);
						v169 = id2c270e16102143f(cx, fp.wrapping_add(28672), v153, splat64(v124 as u64), v133, v136, v110, v157);
						v170 = ic4242ac48d57752e(cx, fp.wrapping_add(28672), v153, v124, v133, v136, v110, v157, v159);
						v171 = v84.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v172);
						v175 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v175);
						v178 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v178);
						v180 = (fp as u64).wrapping_add(22784);
						v181 = (fp as u64).wrapping_add(32256);
						id5cf771a2a6cc491(cx, fp.wrapping_add(28672), v153, v84, v173, v176, 5u32, v159, 2u32, v179, v180.wrapping_sub(v181));
						v184 = fla((fp as u64).wrapping_add(22784), 56);
						v185 = (l64(v184)[first(&v153) & 7] as u64);
						core::ptr::copy((v185 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v188 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = cne_r(v169, splat(4294967295u32 as u32));
						v191 = and_r(v153, v190);
						v192 = bic_r(v153, v190);
						v193 = any(&v191);
						if v193 {
							'b17: {
								v196 = i190920a0ffaec246(cx, fp.wrapping_add(28672), v191, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
								v197 = add_r(v168, splat(8u32 as u32));
								v200 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v191, v197), 1);
								v201 = ia5dd072513218f5d(cx, fp.wrapping_add(28672), v191, v69, v133, v139, v196, v200, v169);
								v202 = mul_r(splat(4u32 as u32), v196);
								v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v191, v205), 1);
								v211 = add64(v201, sx64(v208));
								v213 = lt64s(v211, splat64((0i64 as i64) as u64));
								v214 = and_r(v191, v213);
								v215 = any(&v214);
								if v215 {
									v220 = (((v171 as u64)) as *const u32).read_unaligned();
									v221 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v214, v69, v220);
									{ let mut b = bits(&v214); if b != 0 { let a = [(v221.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v96 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v226 = orr_r(v152, v214);
									v229 = v226;
									break 'b17;
								} else {
									v229 = v152;
									break 'b17;
								}
							}
							v230 = bic_r(v191, v229);
							v231 = any(&v230);
							if v231 {
								v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32))));
								v237 = add64(splat64(v139 as u64), cat_w(v235, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v139 as u64))) as *mut u8, v235, 1, v230, (lo::<2, 4>(v201)));
								v240 = eq64(v201, splat64((0i64 as i64) as u64));
								v241 = eq64(v211, splat64((0i64 as i64) as u64));
								v242 = and_r(v240, splat(1));
								v245 = ceq_r(v242, and_r(v241, splat(1)));
								v246 = and_r(v230, v245);
								v247 = any(&v246);
								if v247 {
									v250 = (((v140 as u64)) as *const u32).read_unaligned();
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v110), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v254, 1, v246, splat(1879048190u32 as u32));
									break 'b16;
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
					v218 = any(&v192);
					if v218 {
						'b26: {
							v260 = (((v140 as u64)) as *const u32).read_unaligned();
							v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v110), splat(2u32 as u32))));
							v267 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v192, v264), 1);
							v269 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v270 = v269;
							v271 = and_r(v192, v270);
							v272 = any(&v271);
							if v272 {
								v275 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v271, v124, v133, v136, v110, v157);
								v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
								v280 = v277;
								break 'b26;
							} else {
								v280 = v269;
								break 'b26;
							}
						}
						v281 = v280;
						v282 = and_r(v192, v281);
						v283 = any(&v282);
						if v283 {
							'b33: {
								v285 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v282, v124, v133, v136, v110, v157);
								v286 = and_r(v170, splat(2147483647u32 as u32));
								v287 = i190920a0ffaec246(cx, fp.wrapping_add(28672), v282, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v286, v157, v159);
								v288 = cne_r(v287, splat(4294967295u32 as u32));
								v290 = add_r(splat(v159.wrapping_mul(8u32) as u32), v286);
								v292 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
								v298 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v282, v295), 1);
								v299 = cne_r(v298, splat(0u32 as u32));
								v302 = and_r(v299, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }));
								v303 = and_r(v282, v302);
								v304 = any(&v303);
								if v304 {
									'b34: {
										v307 = i190920a0ffaec246(cx, fp.wrapping_add(28672), v303, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
										v308 = add_r(v168, splat(8u32 as u32));
										v311 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v303, v308), 1);
										v312 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v312 as u64) as *mut u8, 176);
										v314 = mul_r(splat(8u32 as u32), v285);
										v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(2u32 as u32))));
										v319 = add64(splat64(v133 as u64), cat_w(v317, R([vdupq_n_u32(0); 2])));
										v320 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v303, v317), 1);
										v321 = icdf422d19e6b4277(cx, fp.wrapping_add(36352), v303, v312, v139, v307, v311, v320);
										v325 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v307), splat(2u32 as u32))));
										v328 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v303, v325), 1);
										v330 = cat_w(sub_r(splat(4294967295u32 as u32), v328), R([vdupq_n_u32(0); 2]));
										v331 = ceq_r(v321, splat(4294967295u32 as u32));
										v332 = v331;
										v333 = bic_r(v303, v332);
										v334 = any(&v333);
										if v334 {
											v343 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v317), 1);
											v346 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
											v349 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v346), 1);
											v351 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28672), v333, v69, v343, v321, sub_r(v349, splat(1u32 as u32)));
											v353 = bsl_r(v333, lt64s(v351, v330), v331);
											v356 = v353;
											break 'b34;
										} else {
											v356 = v331;
											break 'b34;
										}
									}
									v357 = bsl_r(v303, v356, splat(if false { u32::MAX } else { 0 }));
									v337 = v357;
									break 'b33;
								} else {
									v337 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v339 = orr_r(v288, v337);
							v340 = and_r(v282, v339);
							v341 = any(&v340);
							if v341 {
								v359 = (((v140 as u64)) as *const u32).read_unaligned();
								v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v359 as u32), v110), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v363, 1, v340, splat(1879048191u32 as u32));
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
		}
	}
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbd0de194e5b9011(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbfc02aa0522c1b3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v183: R<2>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v221: bool;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v317: R<2>;
	let mut v179: u32;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v295: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i75b9d41f61e5bbe3(cx, fp.wrapping_add(4608), v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v63 = { let mut b = bits(&v56); let mut o = [0; 8]; if b != 0 { let a = l64(v62);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let mut b = bits(&v66); let mut o = [0; 8]; if b != 0 { let a = l64(v62); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = ieccefceea7b07078(cx, fp.wrapping_add(4608), v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32_o(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v153 = add64(a0, v144);
											v154 = ic8c47fa31c466659(cx, fp.wrapping_add(4608), v148, a0, a1, splat(v131 as u32));
											v162 = add64(v153, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v164 = { let mut b = bits(&v148); let mut o = [0; 8]; if b != 0 { let a = l64(v162); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v144, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v164);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v179 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v179);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v183 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v219, v220) = (v127, 0u32);
						'l22: loop {
							v221 = any(&v219);
							if v221 {
								v224 = clt_r(splat(v220 as u32), v183);
								v225 = and_r(v219, v224);
								v226 = any(&v225);
								if v226 {
									'b38: {
										v229 = ic8c47fa31c466659(cx, fp.wrapping_add(4608), v225, a0, a1, splat(v220 as u32));
										v230 = v229;
										v234 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v220) as u64)) as u64)), v225);
										v236 = ceq_r(v234, splat(1u32 as u32));
										v237 = v230;
										v239 = eor_r(v237, splat64(9223372036854775808u64 as u64));
										v240 = v236;
										v241 = bic_r(v225, v240);
										v242 = lo::<2, 4>(v239);
										v246 = bsl_r(v241, eor_r(((lo::<2, 4>(v237))), splat(2147483648u32 as u32)), v242);
										v249 = bsl_r(v241, splat(0u32 as u32), (lo::<2, 4>(shr64(v239, (32u64 as u32) % 64))));
										v250 = add64(a0, splat64(776u64 as u64));
										v253 = add64(v250, splat64(((16u32.wrapping_mul(v220) as u64)) as u64));
										v254 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v253);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v256 = clt_r(v246, v254);
										v257 = and_r(v225, v256);
										v258 = any(&v257);
										if v258 {
											{ let mut b = bits(&v257); if b != 0 { let a = l64(v253); let xs = words2(v246);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v264 = add64(v253, splat64(4u64 as u64));
										v265 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v264);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v267 = cgt_r(v246, v265);
										v268 = and_r(v225, v267);
										v269 = any(&v268);
										if v269 {
											{ let mut b = bits(&v268); if b != 0 { let a = l64(v264); let xs = words2(v246);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v274 = add64(v253, splat64(8u64 as u64));
										v275 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v274);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v277 = clt_r(v249, v275);
										v278 = and_r(v225, v277);
										v279 = any(&v278);
										if v279 {
											{ let mut b = bits(&v278); if b != 0 { let a = l64(v274); let xs = words2(v249);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v284 = add64(v253, splat64(12u64 as u64));
										v285 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let a = l64(v284);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v287 = cgt_r(v249, v285);
										v288 = and_r(v225, v287);
										v289 = any(&v288);
										if v289 {
											{ let mut b = bits(&v288); if b != 0 { let a = l64(v284); let xs = words2(v249);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v226 {
										v295 = v220.wrapping_add(1u32);
										(v219, v220) = (v225, v295);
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
				'b33: {
					v187 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v189 = add64(a0, v187);
					v192 = add64(v189, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v194 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = l64(v192); let xs = words2(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v197 = v194;
					v198 = ceq_r(v197, splat((0i64 as i32) as u32));
					v201 = and_r(v198, cne_r(a2, splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v203 = bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v204 = cne_r(v197, splat((0i64 as i32) as u32));
					v208 = and_r(v204, ceq_r(add_r(v197, a2), splat((0i64 as i32) as u32)));
					v209 = bic_r(v18, v208);
					v213 = sub_r(v203, bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v215 = cne_r(v213, splat((0i64 as i32) as u32));
					v216 = and_r(v18, v215);
					v217 = any(&v216);
					if v217 {
						v298 = add64(a0, splat64(644u64 as u64));
						{ let mut b = bits(&v216); if b != 0 { let a = l64(v298); let xs = words2(v213);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v304 = mul64(v44, sx64(a2));
				v305 = add64(a0, splat64(636u64 as u64));
				v306 = lo::<2, 4>(v304);
				v307 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = l64(v305); let xs = words2(v306);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = add64(a0, splat64(640u64 as u64));
				{ let mut b = bits(&v18); if b != 0 { let a = l64(v313); let xs = words2(add_r((lo::<2, 4>(shr64(v304, (32u64 as u32) % 64))), v312));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			}
		}
	} else {
		ia8b57153808a9988(cx, fp.wrapping_add(0), v18, v38, a1, a2);
		return ;
	}
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icc46934647963168(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v35: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 368);
					v22 = fla((fp as u64).wrapping_add(18176), 368);
					if v12 {
						v24 = (fp as u64).wrapping_add(18176);
						v25 = (fp as u64).wrapping_add(61440);
						i5bb92c00972b34a6(cx, fp.wrapping_add(30720), v0, a0, a1, 0u32, a2, 1u32, a3, v24.wrapping_sub(v25));
						break 'b8;
					} else {
						v29 = (fp as u64).wrapping_add(18176);
						v30 = (fp as u64).wrapping_add(61440);
						ie81bc385f6fe1e0c(cx, fp.wrapping_add(30720), v0, v8, a1, 0u32, a2, 1u32, a3, v29.wrapping_sub(v30));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
				v35 = i6655a995e4991f7a(cx, fp.wrapping_add(30720), v0, v21);
				v18 = v35;
				break 'b5;
			}
		} else {
			v16 = idf658d91ef14a521(cx, fp.wrapping_add(0), v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `rows_init`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd25f1888ae7d14a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let i = words2(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words2(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	i3d278b8333390b19(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd3f22fc0af0eba4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i1c95a2146bf2d462(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i2c3dd251f2903593(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = if6e18e9ffd06c852(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `ord_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd566750d73a3ea2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = if4efe24dd03617c6(cx, fp.wrapping_add(18944), v2, a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	ie8321b0922d21666(cx, fp.wrapping_add(18944), v2, a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
						continue 'l1;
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
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = i386b050c858a261e(cx, fp.wrapping_add(23552), v2, v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd8bb5210202ef0e(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2be8cc72559a0601(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icde8b04b99539ca5(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i012362afd6e4c56b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_held_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icdf422d19e6b4277(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((fp as u64).wrapping_add(6656), 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((fp as u64).wrapping_add(18432), 368);
			v29 = (fp as u64).wrapping_add(18432);
			v30 = (fp as u64).wrapping_add(61440);
			ia5b70aaaaa479735(cx, fp.wrapping_add(30720), v15, a0, a4, a1, v27, a3, v29.wrapping_sub(v30));
			cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v15, 368);
			v34 = i6655a995e4991f7a(cx, fp.wrapping_add(30720), v15, v18);
			v35 = bsl_r(v15, v34, splat(4294967295u32 as u32));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice07057a28c3e1de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i0492d546b8d8015e(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice1a6855f188251b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	'b4: {
		v1 = k;
		v14 = (fp as u64).wrapping_add(7168);
		v15 = (fp as u64).wrapping_add(16384);
		v16 = (fp as u64).wrapping_add(44032);
		icbc0058ac61f02f4(cx, fp.wrapping_add(34304), v1, a0, v15.wrapping_sub(v16));
		v19 = fla((fp as u64).wrapping_add(16384), 20);
		v20 = (l64(v19)[first(&v1) & 7] as u64);
		core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 20);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 20);
		v24 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v25 = (v24 as u32);
		v26 = v14.wrapping_add(40u64);
		v27 = (fp as u64).wrapping_add(17152);
		v28 = (fp as u64).wrapping_add(51712);
		i8f26251ff5afb659(cx, fp.wrapping_add(34304), v1, a0, a1, v27.wrapping_sub(v28));
		v31 = fla((fp as u64).wrapping_add(17152), 248);
		v32 = (l64(v31)[first(&v1) & 7] as u64);
		core::ptr::copy((v32 as u64) as *const u8, (v27 as u64) as *mut u8, 248);
		core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 248);
		v35 = i7cea3fe42cf01dcb(cx, fp.wrapping_add(34304), v1, v26);
		v39 = (((a1.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v35)) {
			v42 = 1u32;
			'l3: loop {
				v43 = v42.wrapping_mul(2u32);
				v44 = any(&v1);
				if v44 {
					if ((v43 < v35)) {
						v42 = v43;
						continue 'l3;
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	v47 = fla((fp as u64).wrapping_add(25088), 288);
	v48 = add64(splat64(a2 as u64), v47);
	v49 = add64(v48, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 288), [(v14.wrapping_add(0u64) as u64); 8], &v1, 20);
	cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(40u64), iota(0), 288), [(v26 as u64); 8], &v1, 248);
	stj_u32(v1, splat(v25 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v35 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v39 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v46 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice2d2debfc5c7dff(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v173: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v142: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v154: u64;
	let mut v209: u32;
	let mut v292: u64;
	let mut v294: R<2>;
	let mut v161: u32;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v215: u8;
	let mut v217: bool;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v298: R<4>;
	let mut v299: u64;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v311: R<2>;
	let mut v228: R<2>;
	let mut v234: R<2>;
	let mut v232: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v264: u64;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i4e930fdcb4dd2b52(cx, fp.wrapping_add(4608), v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let mut b = bits(&v48); let mut o = [0; 8]; if b != 0 { let _ix = words2(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let mut b = bits(&v58); let mut o = [0; 8]; if b != 0 { let _ix = words2(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i845ba5f24cb4cf29(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v136 = a0.wrapping_add(((v124 as u64)));
											v137 = iedd7398fd8dc28ae(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
											v142 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v145 = add64(splat64(v136 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v147 = { let mut b = bits(&v110); let mut o = [0; 8]; if b != 0 { let _ix = words2(v142); let _ab: u64 = 0u64.wrapping_add((v136 as u64)); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v154 = v124.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words2(v103); stj_u32(v110, v147, |j| ((0u64.wrapping_add((v154 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v161 = v119.wrapping_add(1u32);
									if v111 {
										if ((v161 < v114)) {
											v119 = v161;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v173 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v173)) {
								v209 = 0u32;
								'l36: loop {
									'b44: {
										v210 = ic8c47fa31c466659(cx, fp.wrapping_add(4608), v18, splat64(a0 as u64), a1, splat(v209 as u32));
										v211 = v210;
										v215 = (((a0.wrapping_add(((376u32.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
										v217 = (((v215 as u32)) == 1u32);
										v218 = v211;
										v220 = eor_r(v218, splat64(9223372036854775808u64 as u64));
										if v217 {
											v228 = lo::<2, 4>(v220);
											v234 = v228;
											break 'b44;
										} else {
											v232 = eor_r(((lo::<2, 4>(v218))), splat(2147483648u32 as u32));
											v234 = v232;
											break 'b44;
										}
									}
									'b47: {
										if v217 {
											v237 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
											v240 = v237;
											break 'b47;
										} else {
											v240 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v241 = a0.wrapping_add(776u64);
										v244 = v241.wrapping_add(((16u32.wrapping_mul(v209) as u64)));
										v245 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v244 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v247 = clt_r(v234, v245);
										v248 = and_r(v18, v247);
										v249 = any(&v248);
										if v249 {
											{ let b = bits(&v248); let xs = words2(v234); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v244 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v254 = v244.wrapping_add(4u64);
										v255 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v254 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v257 = cgt_r(v234, v255);
										v258 = and_r(v18, v257);
										v259 = any(&v258);
										if v259 {
											{ let b = bits(&v258); let xs = words2(v234); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v264 = v244.wrapping_add(8u64);
										v265 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v264 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v267 = clt_r(v240, v265);
										v268 = and_r(v18, v267);
										v269 = any(&v268);
										if v269 {
											{ let b = bits(&v268); let xs = words2(v240); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v264 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v274 = v244.wrapping_add(12u64);
										v275 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v274 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v277 = cgt_r(v240, v275);
										v278 = and_r(v18, v277);
										v279 = any(&v278);
										if v279 {
											{ let b = bits(&v278); let xs = words2(v240); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v274 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v284 = v209.wrapping_add(1u32);
										if v117 {
											if ((v284 < v173)) {
												v209 = v284;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v177 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v179 = a0.wrapping_add(((v177 as u64)));
					v182 = add64(splat64(v179 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v184 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let _ix = words2(v96); let _ab: u64 = 0u64.wrapping_add((v179 as u64)); let xs = words2(splat(((a2 as u32)) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v187 = v184;
					v188 = ceq_r(v187, splat((0i64 as i32) as u32));
					v191 = and_r(v188, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v192 = bic_r(v18, v191);
					v193 = bsl_r(v192, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v194 = cne_r(v187, splat((0i64 as i32) as u32));
					v198 = and_r(v194, ceq_r(add_r(v187, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v199 = bic_r(v18, v198);
					v203 = sub_r(v193, bsl_r(v199, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v205 = cne_r(v203, splat((0i64 as i32) as u32));
					v206 = and_r(v18, v205);
					v207 = any(&v206);
					if v207 {
						v292 = a0.wrapping_add(644u64);
						{ let mut b = bits(&v206); if b != 0 { let a = [(v292 as u64); 8]; let xs = words2(v203);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v298 = mul64(v38, splat64(((a2 as u64)) as u64));
				v299 = a0.wrapping_add(636u64);
				v300 = lo::<2, 4>(v298);
				v301 = { let mut b = bits(&v18); let mut o = [0; 8]; if b != 0 { let a = [(v299 as u64); 8]; let xs = words2(v300);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v304 = clt_r(add_r(v301, v300), v301);
				v305 = bic_r(v18, v304);
				v306 = bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32));
				v307 = a0.wrapping_add(640u64);
				{ let mut b = bits(&v18); if b != 0 { let a = [(v307 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v298, (32u64 as u32) % 64))), v306));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ic_runs`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice8648972a976b57(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i3c1decf99773ebc6(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iceb1c3d4fc035a5b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v17: R<4>;
	let mut v47: u64;
	let mut v52: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v55: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v42 = clt_r(splat(v13 as u32), a4);
				v43 = and_r(v12, v42);
				v44 = any(&v43);
				if v44 {
					v47 = (v13 as u64);
					v52 = bsl_w(v43, orr_r(v14, splat64(v47.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32) as u64)), v14);
					if v44 {
						v55 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v43, v55, v52);
						continue 'l1;
					} else {
						v17 = v52;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		v18 = (fp as u64).wrapping_add(37632);
		v19 = (fp as u64).wrapping_add(91136);
		i98dbc7ce6baf89b5(cx, fp.wrapping_add(73216), v1, a0, a1, v18.wrapping_sub(v19));
		v22 = fla((fp as u64).wrapping_add(37936), 368);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(37808), 368);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(37808)).wrapping_add(j as u64 * 368)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(37928), 368);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(37928)).wrapping_add(j as u64 * 368)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(37912), 368);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(37920), 368);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(37920)).wrapping_add(j as u64 * 368)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(37632), 368);
		v33 = fla((fp as u64).wrapping_add(61440), 4);
		v35 = fla((fp as u64).wrapping_add(6912), 4);
		v37 = fla((fp as u64).wrapping_add(18944), 368);
		cpyb((fp as u64).wrapping_add(18944).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(37632), &v1, 368);
		return ;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icebb74eeccca2789(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(38912), 280);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							v122 = (fp as u64).wrapping_add(38912);
							v123 = (fp as u64).wrapping_add(76288);
							id9593beec4cf73cf(cx, fp.wrapping_add(57344), v82, a0, a1, a4, a6, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v122.wrapping_sub(v123));
							break 'b9;
						} else {
							v127 = (fp as u64).wrapping_add(38912);
							v128 = (fp as u64).wrapping_add(76288);
							ic8ed085facc9cf59(cx, fp.wrapping_add(57344), v82, v90, v94, v99, v104, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v127.wrapping_sub(v128));
							break 'b9;
						}
					}
					v132 = fla((fp as u64).wrapping_add(48128), 4);
					v134 = fla((fp as u64).wrapping_add(9472), 280);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(38912), &v82, 280);
					v140 = ibf6db8cec877231c(cx, fp.wrapping_add(30720), v82, v134, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v117, v118) = (v82, v140);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v142 = lda_u32(v60, v119);
					v149 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
					v150 = fla((fp as u64).wrapping_add(18688), 176);
					v152 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v153 = fla((fp as u64).wrapping_add(24320), 176);
					v154 = (l64(a0)[first(&v119) & 7] as u64);
					v156 = eq64(a0, splat64(v154 as u64));
					v157 = bic_r(v119, v156);
					v158 = (l64(a2)[first(&v119) & 7] as u64);
					v160 = eq64(a2, splat64(v158 as u64));
					v161 = bic_r(v119, v160);
					v162 = orr_r(v157, v161);
					v163 = (l64(a3)[first(&v119) & 7] as u64);
					v165 = eq64(a3, splat64(v163 as u64));
					v166 = bic_r(v119, v165);
					v167 = orr_r(v162, v166);
					v168 = (l64(v152)[first(&v119) & 7] as u64);
					v170 = eq64(v152, splat64(v168 as u64));
					v171 = bic_r(v119, v170);
					v172 = orr_r(v167, v171);
					v173 = any(&v172);
					if v173 {
						v176 = (fp as u64).wrapping_add(24320);
						v177 = (fp as u64).wrapping_add(48640);
						i8697e89f20564551(cx, fp.wrapping_add(30720), v119, a0, a2, v149, a3, v152, v176.wrapping_sub(v177));
						break 'b14;
					} else {
						v181 = (fp as u64).wrapping_add(24320);
						v182 = (fp as u64).wrapping_add(48640);
						ibd629e5b7fbbdb88(cx, fp.wrapping_add(30720), v119, v154, v158, v149, v163, v168, v181.wrapping_sub(v182));
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v119, 176);
				v193 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v149), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
				v194 = v193;
				v199 = i72e5f6272bac09a4(cx, fp.wrapping_add(30720), v119, a1, v150, v194, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v200 = bsl_w(v119, v199, v118);
				v87 = v200;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = i288db920d4325cb0(cx, fp.wrapping_add(0), v2, v24, v28, v33, v38, v43, v48, v53, a7, a8, a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf5be084f5c17707(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = ia7388196fdf7f68b(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = if376e1070511ea88(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ia7388196fdf7f68b(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = if376e1070511ea88(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = i4641b08ecb56df25(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i4641b08ecb56df25(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `rx_out`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf79607427d7226b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v50: bool;
	'b3: {
		v3 = k;
		v13 = ceq_r(a1, splat(92u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v13);
		v16 = any(&v14);
		if v16 {
			(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(1u32);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v15);
	if v22 {
		'b8: {
			v25 = ceq_r(a1, splat(91u32 as u32));
			v26 = and_r(v15, v25);
			v27 = bic_r(v15, v25);
			v28 = any(&v26);
			if v28 {
				(((a0.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(7u32);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v37 = any(&v27);
		if v37 {
			'b13: {
				v40 = ceq_r(a1, splat(40u32 as u32));
				v41 = and_r(v27, v40);
				v42 = bic_r(v27, v40);
				v43 = any(&v41);
				if v43 {
					(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(2u32);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v50 = any(&v42);
			if v50 {
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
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
}

/// `one_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf8651bd94c34cf8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v66: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v161: R<2>;
	let mut v167: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v186: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v188: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v234: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = ib846258a7cedf84f(cx, fp.wrapping_add(35840), v3, v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = i985ab7588c95b4ab(cx, fp.wrapping_add(35840), v46, a0, splat64(v38 as u64), splat(v31 as u32), v55, v36);
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = i985ab7588c95b4ab(cx, fp.wrapping_add(35840), v77, a0, splat64(v38 as u64), splat(v31 as u32), v85, v36);
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v134 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v130, v134, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v137 = fla((fp as u64).wrapping_add(10496), 368);
						v138 = (fp as u64).wrapping_add(42752);
						v139 = (fp as u64).wrapping_add(96256);
						i0c715286aed29137(cx, fp.wrapping_add(78336), v107, a0, v26, v138.wrapping_sub(v139));
						v142 = fla((fp as u64).wrapping_add(43056), 368);
						stj_u32(v107, splat(v31 as u32), |j| (((fp as u64).wrapping_add(43056)).wrapping_add(j as u64 * 368)) as *mut u8);
						v144 = fla((fp as u64).wrapping_add(42928), 368);
						stj_u64(v107, splat64(v28 as u64), |j| (((fp as u64).wrapping_add(42928)).wrapping_add(j as u64 * 368)) as *mut u8);
						v146 = fla((fp as u64).wrapping_add(43048), 368);
						stj_u32(v107, v36, |j| (((fp as u64).wrapping_add(43048)).wrapping_add(j as u64 * 368)) as *mut u8);
						v148 = fla((fp as u64).wrapping_add(43032), 368);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(43032)).wrapping_add(j as u64 * 368)) as *mut u8);
						v150 = fla((fp as u64).wrapping_add(43040), 368);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(43040)).wrapping_add(j as u64 * 368)) as *mut u8);
						v152 = fla((fp as u64).wrapping_add(42752), 368);
						v153 = fla((fp as u64).wrapping_add(66560), 4);
						v155 = fla((fp as u64).wrapping_add(22272), 4);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(42752), &v107, 368);
						v158 = i6655a995e4991f7a(cx, fp.wrapping_add(35840), v107, v137);
						(v163, v164, v165, v166) = (v107, v158, v105, v106);
						'l27: loop {
							'b33: {
								v167 = any(&v163);
								if v167 {
									v175 = cne_r(v164, splat(4294967295u32 as u32));
									v176 = and_r(v163, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i42e89271ff32c68a(cx, fp.wrapping_add(35840), v176, a0, v26, v164, v31);
										(v183, v184, v185) = (v176, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v186 = any(&v183);
												if v186 {
													v198 = clt_r(v184, v70);
													v201 = and_r(v198, ceq_r(v185, R([vdupq_n_u32(0); 2])));
													v202 = and_r(v183, v201);
													v203 = any(&v202);
													if v203 {
														'b44: {
															v206 = mul_r(splat(4u32 as u32), v184);
															v207 = add_r(splat(v24 as u32), v206);
															v210 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v202, v207), 1);
															v211 = cne_r(v210, splat(1u32 as u32));
															v212 = v211;
															v213 = and_r(v202, v212);
															v214 = any(&v213);
															if v214 {
																v217 = add_r(splat(v22 as u32), v206);
																v220 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v213, v217), 1);
																v221 = iad386d5268caaa7b(cx, fp.wrapping_add(35840), v213, a0, v220, v31);
																v223 = bsl_r(v213, eq64(v221, v180), v211);
																v226 = v223;
																break 'b44;
															} else {
																v226 = v211;
																break 'b44;
															}
														}
														v227 = bsl_r(v202, v226, v185);
														v228 = bic_r(v202, v165);
														v229 = any(&v228);
														if v229 {
															v231 = add_r(v184, splat(1u32 as u32));
															(v183, v184, v185) = (v228, v231, v227);
															continue 'l34;
														} else {
															v188 = v227;
															break 'b39;
														}
													} else {
														v188 = v185;
														break 'b39;
													}
												} else {
													v188 = v185;
													break 'b39;
												}
											}
											v189 = bic_r(v176, v165);
											v191 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
											v192 = and_r(v189, v191);
											v193 = bsl_r(v192, splat(if false { u32::MAX } else { 0 }), v166);
											v194 = orr_r(v165, v192);
											v195 = bic_r(v176, v194);
											v196 = any(&v195);
											if v196 {
												v234 = i6655a995e4991f7a(cx, fp.wrapping_add(35840), v195, v137);
												(v163, v164, v165, v166) = (v195, v234, v194, v193);
												continue 'l27;
											} else {
												(v169, v170) = (v194, v193);
												break 'b33;
											}
										}
									} else {
										(v169, v170) = (v165, v166);
										break 'b33;
									}
								} else {
									(v169, v170) = (v165, v166);
									break 'b33;
								}
							}
							v171 = bic_r(v107, v169);
							v172 = bsl_r(v171, splat(if true { u32::MAX } else { 0 }), v170);
							v161 = v172;
							break 'b28;
						}
					} else {
						v161 = v106;
						break 'b28;
					}
				}
				return v161;
			}
		}
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf91a007de98e9c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = if586aaff062e0686(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = ia5ee5be4c39949ac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfe87910c8937a94(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `enc_sampled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id01a17b41e26b4b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `ic_data`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0447aa072f4b9a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i956a659849854fd2(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0b39f11ada2da91(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = ia75d4123cbbbee01(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v9 = icd3f22fc0af0eba4(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0f9458d0514fc99(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 2])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<2, 4>(cat_w(v57, R([vdupq_n_u32(0); 2]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i8a47f6294bee93ed(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65b017ea4ce54330(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v376: bool;
	let mut v308: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v395: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v401: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v410: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v543: R<2>;
	let mut v333: u32;
	let mut v356: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v441: bool;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v458: u64;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v456: bool;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v541: R<2>;
	let mut v482: u64;
	let mut v484: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v493: R<2>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(50688);
	ifda0216f638d56dc(cx, fp.wrapping_add(33792), v17, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(7936), 176);
	v76 = (l64(v75)[first(&v17) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = i293a92c25bd9ddf3(cx, fp.wrapping_add(33792), v17, a3, a27);
	v80 = ceq_r(v78, splat(4294967295u32 as u32));
	v81 = and_r(v17, v80);
	v82 = bic_r(v17, v81);
	v83 = any(&v82);
	if v83 {
		v85 = (words2(v78)[first(&v82) & 7] as u32);
		v86 = i2a99190bff3d97c7(cx, fp.wrapping_add(33792), v82, a3, v85);
		v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v82);
		v89 = mul_r(v78, v88);
		v92 = add64(splat64(a1 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v82);
		v95 = mul_r(v78, v94);
		v97 = add64(splat64(a2 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
		v101 = mul_r(v78, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v104 = add64(splat64(a4 as u64), v103);
		v105 = add64(splat64(a5 as u64), v103);
		v107 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v82, v101), 4);
		v108 = cne_r(v107, splat(0u32 as u32));
		v109 = v108;
		v110 = bic_r(v82, v109);
		v112 = ld_u32(base_on(&v110, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v110, v101), 4);
		v115 = orr_r(v108, cne_r(v112, splat(0u32 as u32)));
		v116 = and_r(v82, v115);
		v117 = orr_r(v81, v116);
		v118 = bic_r(v82, v117);
		v119 = any(&v118);
		if v119 {
			v124 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
			v125 = lda_u32(a3, v118);
			v130 = lda_u32_o(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v125), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v118);
			v132 = cge_r(v124, v130);
			v133 = and_r(v118, v132);
			v134 = orr_r(v117, v133);
			v135 = bic_r(v118, v134);
			v136 = any(&v135);
			if v136 {
				v140 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v135, v89), 4);
				v141 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v140);
				v143 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v135, v89), 4);
				v144 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v143);
				v146 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v135, v89), 4);
				v147 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v146);
				v149 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u8, ix_on(v135, v89), 4);
				v150 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v149);
				v152 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v135, v89), 4);
				v153 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v152);
				v155 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v135, v89), 4);
				v156 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v135, v71, v155);
				v157 = add64(v153, splat64(324u64 as u64));
				v158 = lda_u32(v157, v135);
				v165 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v135);
				v168 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v169 = and_r(v135, v168);
				v170 = orr_r(v134, v169);
				v171 = bic_r(v135, v170);
				v172 = any(&v171);
				if v172 {
					'b11: {
						v175 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v171, v95), 1);
						v177 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v171, v95), 1);
						v178 = (words2(v175)[first(&v171) & 7] as u32);
						v179 = i3122488b2179f5ad(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
						v180 = lda_u32(v157, v171);
						v187 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v124), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
						v188 = i6bc3f9aa411e0cec(cx, fp.wrapping_add(33792), v171, v141, v187, v175);
						v189 = add64(v156, splat64(320u64 as u64));
						v190 = lda_u32(v189, v171);
						v191 = sub_r(v190, splat(1u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v171, v89), 4);
						v194 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v171, v71, v193);
						v196 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u8, ix_on(v171, v89), 4);
						v197 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v171, v71, v196);
						v199 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v171, v89), 4);
						v200 = i84933b8803f657d7(cx, fp.wrapping_add(33792), v171, v71, v199);
						v201 = fla((fp as u64).wrapping_add(22784), 56);
						v202 = (l64(v194)[first(&v171) & 7] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v171, v204);
						v206 = (l64(v197)[first(&v171) & 7] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v171, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v171) & 7] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v171, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v92)[first(&v171) & 7] as u64);
							v220 = (words2(v177)[first(&v171) & 7] as u32);
							v221 = (fp as u64).wrapping_add(22784);
							v222 = (fp as u64).wrapping_add(37376);
							ib8e0b36d807cd838(cx, fp.wrapping_add(33792), v171, v219, v194, v197, 5u32, v220, 2u32, v200, v221.wrapping_sub(v222));
							break 'b11;
						} else {
							v226 = (l64(v92)[first(&v171) & 7] as u64);
							v227 = (words2(v177)[first(&v171) & 7] as u32);
							v228 = (fp as u64).wrapping_add(22784);
							v229 = (fp as u64).wrapping_add(37376);
							id5cf771a2a6cc491(cx, fp.wrapping_add(33792), v171, v226, v202, v206, 5u32, v227, 2u32, v211, v228.wrapping_sub(v229));
							break 'b11;
						}
					}
					v234 = ld_u32(((fp as u64).wrapping_add(22784).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v235 = lda_u32(v157, v171);
					v242 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v235, v124), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
					v243 = v242;
					v244 = i9b69e61cfc8f2b32(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
					v245 = cne_r(v244, splat(4294967295u32 as u32));
					v246 = (words2(v177)[first(&v171) & 7] as u32);
					v247 = i7ed0838c3a4adef5(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178, v246);
					v248 = i1f86099997341efb(cx, fp.wrapping_add(33792), v171, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247);
					v249 = and_r(v248, v191);
					(v251, v252, v253, v254, v255) = (v171, 0u32, v249, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v256 = any(&v251);
							if v256 {
								v262 = cle_r(splat(v252 as u32), v191);
								v263 = and_r(v251, v262);
								v264 = any(&v263);
								if v264 {
									'b22: {
										v267 = add64(v156, splat64(384u64 as u64));
										v270 = add64(v267, cat_w(mul_r(splat(16u32 as u32), v253), R([vdupq_n_u32(0); 2])));
										v271 = { let mut b = bits(&v263); let mut o = [0; 8]; if b != 0 { let a = l64(v270);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v273 = ceq_r(v271, splat(0u32 as u32));
										v274 = and_r(v263, v273);
										v275 = any(&v274);
										if v275 {
											v279 = { let mut b = bits(&v274); let mut o = [0; 8]; if b != 0 { let a = l64(v270); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v124, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v280 = bsl_r(v274, v279, v271);
											v283 = v280;
											break 'b22;
										} else {
											v283 = v271;
											break 'b22;
										}
									}
									'b29: {
										v285 = ceq_r(v283, splat(0u32 as u32));
										v286 = and_r(v263, v285);
										v287 = any(&v286);
										if v287 {
											v289 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v254);
											v290 = lda_u32(v189, v286);
											v292 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v290));
											v294 = lda_u32(add64(v156, splat64(324u64 as u64)), v286);
											v297 = add_r(v292, mul_r(mul_r(splat(8u32 as u32), v294), v253));
											(v306, v307) = (v286, 0u32);
											'l28: loop {
												'b41: {
													v308 = any(&v306);
													if v308 {
														v316 = lda_u32(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v306);
														v318 = clt_r(splat(v307 as u32), v316);
														v319 = and_r(v306, v318);
														v320 = any(&v319);
														if v320 {
															v326 = add64(v156, cat_w(add_r(v297, splat(8u32.wrapping_mul(v307) as u32)), R([vdupq_n_u32(0); 2])));
															v327 = icebb74eeccca2789(cx, fp.wrapping_add(33792), v319, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v307);
															sta_u64(v326, v319, v327);
															v329 = bic_r(v319, v170);
															v330 = any(&v329);
															if v330 {
																v333 = v307.wrapping_add(1u32);
																(v306, v307) = (v329, v333);
																continue 'l28;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v310 = bic_r(v286, v170);
												v311 = orr_r(v255, v310);
												(v300, v301) = (v311, v289);
												break 'b29;
											}
										} else {
											(v300, v301) = (v255, v254);
											break 'b29;
										}
									}
									'b42: {
										v302 = bic_r(v263, v300);
										v303 = bic_r(v302, v170);
										v304 = any(&v303);
										if v304 {
											v336 = sub_r(v283, splat(1u32 as u32));
											v337 = (words2(v175)[first(&v303) & 7] as u32);
											v338 = (words2(v177)[first(&v303) & 7] as u32);
											v339 = id3a14bfd067fb031(cx, fp.wrapping_add(33792), v303, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247, v336, v337, v338);
											v340 = v339;
											v341 = and_r(v303, v340);
											v342 = orr_r(v300, v341);
											v343 = bic_r(v303, v342);
											v344 = bic_r(v343, v170);
											v347 = bsl_r(v344, and_r(add_r(v253, splat(1u32 as u32)), v191), v253);
											(v350, v351) = (v342, v347);
											break 'b42;
										} else {
											(v350, v351) = (v300, v253);
											break 'b42;
										}
									}
									v352 = bic_r(v263, v350);
									v353 = bic_r(v352, v170);
									v354 = any(&v353);
									if v354 {
										v356 = v252.wrapping_add(1u32);
										(v251, v252, v253, v254, v255) = (v353, v356, v351, v301, v350);
										continue 'l12;
									} else {
										(v258, v259) = (v351, v301);
										break 'b17;
									}
								} else {
									(v258, v259) = (v253, v254);
									break 'b17;
								}
							} else {
								(v258, v259) = (v253, v254);
								break 'b17;
							}
						}
						if v172 {
							'b27: {
								v359 = v245;
								v360 = and_r(v171, v359);
								v361 = bic_r(v171, v359);
								v362 = any(&v360);
								if v362 {
									v365 = add64(v156, splat64(384u64 as u64));
									v370 = add64(v365, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
									{ let mut b = bits(&v360); if b != 0 { let a = l64(v370); let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									v375 = v259;
									break 'b27;
								} else {
									v375 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v376 = any(&v361);
								if v376 {
									'b43: {
										v378 = and_r(v247, splat(2147483647u32 as u32));
										v380 = add_r(mul_r(v177, splat(8u32 as u32)), v378);
										v382 = lda_u32_o(add64(v150, splat64(324u64 as u64)), v361);
										v388 = lda_u32_o(add64(v150, cat_w(add_r(add_r(v382, mul_r(splat(128u32 as u32), v380)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v361);
										v389 = cne_r(v388, splat(0u32 as u32));
										v390 = v389;
										v391 = and_r(v361, v390);
										v392 = any(&v391);
										if v392 {
											v401 = add64(v156, splat64(384u64 as u64));
											v406 = add64(v401, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
											v407 = i8f299429e6f78883(cx, fp.wrapping_add(33792), v391, splat64(v71 as u64), v141, v150, v201, v153, v124);
											{ let mut b = bits(&v391); if b != 0 { let a = l64(v406); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v407))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v414 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
									v415 = and_r(v361, v414);
									v416 = bic_r(v361, v414);
									v417 = bsl_r(v415, splat(if false { u32::MAX } else { 0 }), v375);
									v418 = any(&v416);
									if v418 {
										'b56: {
											v422 = and_r(v389, cne_r(v234, splat(0u32 as u32)));
											v423 = and_r(v416, v422);
											v424 = bic_r(v416, v422);
											v425 = any(&v423);
											if v425 {
												v428 = fla((fp as u64).wrapping_add(28416), 128);
												v429 = ifcd969b7ce9621c7(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v428);
												v430 = i29589f9eaae57bb2(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v150, v201, v378, v428, v429);
												v432 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v433 = and_r(v423, v432);
												v434 = bic_r(v423, v432);
												v435 = ceq_r(v430, splat(0u32 as u32));
												v436 = bsl_r(v433, v435, v417);
												v437 = any(&v434);
												if v437 {
													'b63: {
														v443 = v435;
														v444 = and_r(v434, v443);
														v445 = bic_r(v434, v443);
														v446 = any(&v444);
														if v446 {
															'b66: {
																v449 = ceq_r(v179, splat(4294967295u32 as u32));
																v450 = v449;
																v451 = bic_r(v444, v450);
																v452 = any(&v451);
																if v452 {
																	v458 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v458 as u64) as *mut u8, 176);
																	v466 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v451);
																	v467 = i152ad0ecec091aed(cx, fp.wrapping_add(41472), v451, splat64(v458 as u64), v156, v258, v429, v466);
																	v469 = bsl_r(v451, ceq_r(v467, splat(4294967295u32 as u32)), v449);
																	v472 = v469;
																	break 'b66;
																} else {
																	v472 = v449;
																	break 'b66;
																}
															}
															v473 = bsl_r(v444, v472, v436);
															v455 = v473;
															break 'b63;
														} else {
															v455 = v436;
															break 'b63;
														}
													}
													v456 = any(&v445);
													if v456 {
														'b72: {
															v476 = ceq_r(and_r(v430, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v477 = v476;
															v478 = and_r(v445, v477);
															v479 = any(&v478);
															if v479 {
																v482 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v482 as u64) as *mut u8, 176);
																v484 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v478, 56);
																v486 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v487 = fla((fp as u64).wrapping_add(39456), 56);
																v488 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v493 = lda_u32_o(add64(v486, mul64(cat_w(add_r(v488, v378), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v478);
																v494 = i84933b8803f657d7(cx, fp.wrapping_add(41984), v478, v482, v493);
																v496 = sub_r(and_r(v430, splat(268435455u32 as u32)), splat(1u32 as u32));
																v498 = lda_u64_o(add64(v494, splat64(600u64 as u64)), v478);
																v504 = lda_u32_o(add64(v494, add64(v498, cat_w(mul_r(splat(4u32 as u32), v496), R([vdupq_n_u32(0); 2])))), v478);
																v506 = bsl_r(v478, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v476);
																v509 = v506;
																break 'b72;
															} else {
																v509 = v476;
																break 'b72;
															}
														}
														v510 = bsl_r(v445, v509, v455);
														v440 = v510;
														break 'b56;
													} else {
														v440 = v455;
														break 'b56;
													}
												} else {
													v440 = v436;
													break 'b56;
												}
											} else {
												v440 = v417;
												break 'b56;
											}
										}
										v441 = any(&v424);
										if v441 {
											'b69: {
												v512 = ceq_r(v179, splat(4294967295u32 as u32));
												v513 = v512;
												v514 = bic_r(v424, v513);
												v515 = any(&v514);
												if v515 {
													v521 = lda_u32_o(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v514);
													v522 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v522 as u64) as *mut u8, 176);
													v530 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v514);
													v531 = i152ad0ecec091aed(cx, fp.wrapping_add(41472), v514, splat64(v522 as u64), v156, v258, v521, v530);
													v532 = cne_r(v531, splat(4294967295u32 as u32));
													v533 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
													v534 = and_r(v532, splat(1));
													v537 = bsl_r(v514, ceq_r(v534, and_r(v533, splat(1))), v512);
													v540 = v537;
													break 'b69;
												} else {
													v540 = v512;
													break 'b69;
												}
											}
											v541 = bsl_r(v424, v540, v440);
											v395 = v541;
											break 'b38;
										} else {
											v395 = v440;
											break 'b38;
										}
									} else {
										v395 = v417;
										break 'b38;
									}
								} else {
									v395 = v375;
									break 'b38;
								}
							}
							v397 = ceq_r(v395, R([vdupq_n_u32(0); 2]));
							v398 = and_r(v171, v397);
							v399 = any(&v398);
							if v399 {
								v543 = lda_u32(v157, v398);
								sta_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v543, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v398, splat(1879048191u32 as u32));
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
	} else {
		return ;
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i661d6a5fa5bd6153(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ldg_u32_o((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i592f7daf6074f0a8(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6655a995e4991f7a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v134: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v212: bool;
	let mut v429: R<2>;
	let mut v166: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v242: R<2>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v255: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v297: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v266: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v354: R<2>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v364: R<2>;
	let mut v370: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v415: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v23 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v23 as u32));
			'l3: loop {
				(v47, v48, v49) = (v43, v44, v45);
				'l5: loop {
					'b10: {
						v50 = any(&v47);
						if v50 {
							v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v57 = ceq_r(v56, splat(3u32 as u32));
							v58 = v57;
							v59 = and_r(v47, v58);
							v60 = add64(a0, splat64(328u64 as u64));
							v61 = lda_u32(v60, v59);
							v64 = and_r(v57, cne_r(v61, splat(0u32 as u32)));
							v65 = and_r(v47, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v60, v65);
									v70 = sub_r(v69, splat(1u32 as u32));
									v71 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u32(add64(v71, splat64(44u64 as u64)), v65);
									v74 = add_r(v73, v70);
									v75 = lda_u64(v71, v65);
									v77 = lda_u64(add64(a0, splat64(344u64 as u64)), v65);
									v83 = lda_u32(add64(v75, add64(v77, cat_w(mul_r(splat(4u32 as u32), v70), R([vdupq_n_u32(0); 2])))), v65);
									sta_u32(v60, v65, v83);
									v86 = lda_u32(add64(a0, splat64(304u64 as u64)), v65);
									v87 = i099f947399f4afad(cx, fp.wrapping_add(1536), v65, a0, v71, v74, v86);
									v88 = cne_r(v87, splat((0i64 as i32) as u32));
									v89 = v88;
									v90 = bic_r(v65, v89);
									v91 = any(&v90);
									if v91 {
										'b20: {
											v94 = fla((fp as u64).wrapping_add(1792), 80);
											cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v71), &v90, 80);
											v96 = add64(a0, splat64(352u64 as u64));
											v97 = lda_u32(v96, v90);
											v98 = cne_r(v97, splat(4294967295u32 as u32));
											v99 = v98;
											v100 = and_r(v90, v99);
											v101 = any(&v100);
											if v101 {
												v111 = lda_u32(v96, v100);
												v112 = i173150b03fa0d79e(cx, fp.wrapping_add(5120), v100, v94, v74, v111);
												v114 = lda_u64(add64(a0, splat64(360u64 as u64)), v100);
												v116 = bsl_r(v100, ge64s(v112, v114), v98);
												v119 = v116;
												break 'b20;
											} else {
												v119 = v98;
												break 'b20;
											}
										}
										v120 = bsl_r(v90, v119, v88);
										v104 = v120;
										break 'b17;
									} else {
										v104 = v88;
										break 'b17;
									}
								}
								'b29: {
									v105 = v104;
									v106 = and_r(v65, v105);
									v107 = bic_r(v65, v106);
									v108 = bic_r(v107, v48);
									v109 = any(&v108);
									if v109 {
										'b35: {
											v123 = lda_u32(add64(a0, splat64(308u64 as u64)), v108);
											v125 = lda_u32(add64(a0, splat64(312u64 as u64)), v108);
											v126 = ia25887a1938ad644(cx, fp.wrapping_add(1536), v108, a0, v123, v125, v71, v74);
											v127 = v126;
											v128 = and_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												'b40: {
													v137 = lda_u64(add64(v71, splat64(72u64 as u64)), v128);
													v139 = ne64(v137, splat64(0u64 as u64));
													v140 = and_r(v128, v139);
													v141 = any(&v140);
													if v141 {
														{ let mut b = bits(&v140); if b != 0 { let a = l64(add64(v137, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b40;
													} else {
														break 'b40;
													}
												}
												v154 = bsl_r(v128, v74, v49);
												v155 = orr_r(v48, v128);
												(v144, v145) = (v155, v154);
												break 'b35;
											} else {
												(v144, v145) = (v48, v49);
												break 'b35;
											}
										}
										v146 = bic_r(v108, v106);
										v147 = bic_r(v146, v144);
										v148 = any(&v147);
										if v148 {
											v158 = lda_u64(add64(v71, splat64(72u64 as u64)), v147);
											v160 = ne64(v158, splat64(0u64 as u64));
											v161 = and_r(v147, v160);
											v162 = any(&v161);
											if v162 {
												{ let mut b = bits(&v161); if b != 0 { let a = l64(add64(v158, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												(v132, v133) = (v144, v145);
												break 'b29;
											} else {
												(v132, v133) = (v144, v145);
												break 'b29;
											}
										} else {
											(v132, v133) = (v144, v145);
											break 'b29;
										}
									} else {
										(v132, v133) = (v48, v49);
										break 'b29;
									}
								}
								v134 = bic_r(v65, v132);
								(v47, v48, v49) = (v134, v132, v133);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b19: {
						v52 = bic_r(v43, v48);
						v53 = any(&v52);
						if v53 {
							(v176, v177, v178) = (v52, v48, v49);
							'l18: loop {
								'b32: {
									v179 = any(&v176);
									if v179 {
										v184 = add64(a0, splat64(328u64 as u64));
										v185 = lda_u32(v184, v176);
										v186 = add64(a0, splat64(332u64 as u64));
										v187 = lda_u32(v186, v176);
										v189 = clt_r(v185, v187);
										v190 = and_r(v176, v189);
										v191 = any(&v190);
										if v191 {
											'b43: {
												v194 = add64(a0, splat64(320u64 as u64));
												v195 = lda_u32(v194, v190);
												v197 = ceq_r(v195, splat(1u32 as u32));
												v198 = and_r(v190, v197);
												v199 = bic_r(v190, v197);
												v200 = any(&v198);
												if v200 {
													v204 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
													v206 = lda_u32(add64(a0, splat64(324u64 as u64)), v198);
													v207 = lda_u32(v184, v198);
													v208 = i0b2de4ef114f6caa(cx, fp.wrapping_add(1536), v198, v204, 0u32, v206, v207);
													v211 = v208;
													break 'b43;
												} else {
													v211 = splat(v23 as u32);
													break 'b43;
												}
											}
											'b52: {
												v212 = any(&v199);
												if v212 {
													'b53: {
														v214 = lda_u32(v194, v199);
														v216 = ceq_r(v214, splat(4u32 as u32));
														v217 = and_r(v199, v216);
														v218 = bic_r(v199, v216);
														v219 = any(&v217);
														if v219 {
															v242 = lda_u32(v184, v217);
															v244 = lda_u64(add64(a0, splat64(184u64 as u64)), v217);
															v246 = lda_u32(add64(a0, splat64(340u64 as u64)), v217);
															v251 = lda_u32(add64(v244, cat_w(add_r(v246, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v217);
															v254 = v251;
															break 'b53;
														} else {
															v254 = splat(v23 as u32);
															break 'b53;
														}
													}
													'b63: {
														v255 = any(&v218);
														if v255 {
															'b65: {
																v257 = lda_u32(v194, v218);
																v259 = ceq_r(v257, splat(5u32 as u32));
																v260 = and_r(v218, v259);
																v261 = bic_r(v218, v259);
																v262 = any(&v260);
																if v262 {
																	v268 = add64(a0, splat64(184u64 as u64));
																	v270 = lda_u32(add64(v268, splat64(44u64 as u64)), v260);
																	v272 = lda_u64(add64(v268, splat64(32u64 as u64)), v260);
																	v274 = lda_u32(add64(a0, splat64(340u64 as u64)), v260);
																	v276 = add64(v272, cat_w(v274, R([vdupq_n_u32(0); 2])));
																	v277 = lda_u32(v184, v260);
																	v278 = i440f58ec3cee3394(cx, fp.wrapping_add(1536), v260, v276, v277);
																	v280 = add_r(v270, (lo::<2, 4>(v278)));
																	v283 = v280;
																	break 'b65;
																} else {
																	v283 = splat(v23 as u32);
																	break 'b65;
																}
															}
															v284 = lda_u32(v184, v261);
															v286 = bsl_r(v218, bsl_r(v261, v284, v283), v254);
															v265 = v286;
															break 'b63;
														} else {
															v265 = v254;
															break 'b63;
														}
													}
													v266 = bsl_r(v199, v265, v211);
													v222 = v266;
													break 'b52;
												} else {
													v222 = v211;
													break 'b52;
												}
											}
											'b60: {
												v223 = lda_u32(v184, v190);
												sta_u32(v184, v190, add_r(v223, splat(1u32 as u32)));
												v226 = add64(a0, splat64(184u64 as u64));
												v228 = lda_u32(add64(v226, splat64(44u64 as u64)), v190);
												v229 = clt_r(v222, v228);
												v230 = v229;
												v231 = bic_r(v190, v230);
												v233 = lda_u32(add64(v226, splat64(48u64 as u64)), v231);
												v236 = orr_r(v229, cge_r(v222, v233));
												v237 = and_r(v190, v236);
												v238 = bic_r(v190, v237);
												v239 = bic_r(v238, v177);
												v240 = any(&v239);
												if v240 {
													'b64: {
														v288 = lda_u32(v194, v239);
														v289 = ceq_r(v288, splat(0u32 as u32));
														v290 = v289;
														v291 = and_r(v239, v290);
														v292 = any(&v291);
														if v292 {
															v300 = lda_u32(add64(a0, splat64(336u64 as u64)), v291);
															v301 = i099f947399f4afad(cx, fp.wrapping_add(1536), v291, a0, v226, v222, v300);
															v303 = bsl_r(v291, cne_r(v301, splat((0i64 as i32) as u32)), v289);
															v306 = v303;
															break 'b64;
														} else {
															v306 = v289;
															break 'b64;
														}
													}
													'b68: {
														v307 = v306;
														v308 = and_r(v239, v307);
														v309 = any(&v308);
														if v309 {
															v311 = lda_u32(v186, v308);
															sta_u32(v184, v308, v311);
															v313 = orr_r(v237, v308);
															v316 = v313;
															break 'b68;
														} else {
															v316 = v237;
															break 'b68;
														}
													}
													v317 = bic_r(v239, v316);
													v318 = bic_r(v317, v177);
													v319 = any(&v318);
													if v319 {
														'b75: {
															v322 = lda_u32(add64(a0, splat64(304u64 as u64)), v318);
															v323 = i099f947399f4afad(cx, fp.wrapping_add(1536), v318, a0, v226, v222, v322);
															v324 = cne_r(v323, splat((0i64 as i32) as u32));
															v325 = v324;
															v326 = bic_r(v318, v325);
															v327 = any(&v326);
															if v327 {
																'b76: {
																	v330 = fla((fp as u64).wrapping_add(1792), 80);
																	cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v226), &v326, 80);
																	v332 = add64(a0, splat64(352u64 as u64));
																	v333 = lda_u32(v332, v326);
																	v334 = cne_r(v333, splat(4294967295u32 as u32));
																	v335 = v334;
																	v336 = and_r(v326, v335);
																	v337 = any(&v336);
																	if v337 {
																		v345 = lda_u32(v332, v336);
																		v346 = i173150b03fa0d79e(cx, fp.wrapping_add(5120), v336, v330, v222, v345);
																		v348 = lda_u64(add64(a0, splat64(360u64 as u64)), v336);
																		v350 = bsl_r(v336, ge64s(v346, v348), v334);
																		v353 = v350;
																		break 'b76;
																	} else {
																		v353 = v334;
																		break 'b76;
																	}
																}
																v354 = bsl_r(v326, v353, v324);
																v340 = v354;
																break 'b75;
															} else {
																v340 = v324;
																break 'b75;
															}
														}
														'b81: {
															v341 = v340;
															v342 = and_r(v318, v341);
															v343 = any(&v342);
															if v343 {
																'b82: {
																	v357 = lda_u64(add64(v226, splat64(72u64 as u64)), v342);
																	v359 = ne64(v357, splat64(0u64 as u64));
																	v360 = and_r(v342, v359);
																	v361 = any(&v360);
																	if v361 {
																		{ let mut b = bits(&v360); if b != 0 { let a = l64(add64(v357, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b82;
																	} else {
																		break 'b82;
																	}
																}
																v373 = orr_r(v316, v342);
																v364 = v373;
																break 'b81;
															} else {
																v364 = v316;
																break 'b81;
															}
														}
														v365 = bic_r(v318, v364);
														v366 = bic_r(v365, v177);
														v367 = any(&v366);
														if v367 {
															'b89: {
																v376 = lda_u32(add64(a0, splat64(308u64 as u64)), v366);
																v378 = lda_u32(add64(a0, splat64(312u64 as u64)), v366);
																v379 = ia25887a1938ad644(cx, fp.wrapping_add(1536), v366, a0, v376, v378, v226, v222);
																v380 = v379;
																v381 = and_r(v366, v380);
																v382 = any(&v381);
																if v382 {
																	'b90: {
																		v386 = lda_u64(add64(v226, splat64(72u64 as u64)), v381);
																		v388 = ne64(v386, splat64(0u64 as u64));
																		v389 = and_r(v381, v388);
																		v390 = any(&v389);
																		if v390 {
																			{ let mut b = bits(&v389); if b != 0 { let a = l64(add64(v386, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b90;
																		} else {
																			break 'b90;
																		}
																	}
																	v403 = bsl_r(v381, v222, v178);
																	v404 = orr_r(v177, v381);
																	(v393, v394) = (v404, v403);
																	break 'b89;
																} else {
																	(v393, v394) = (v177, v178);
																	break 'b89;
																}
															}
															v395 = bic_r(v366, v364);
															v396 = bic_r(v395, v393);
															v397 = any(&v396);
															if v397 {
																v407 = lda_u64(add64(v226, splat64(72u64 as u64)), v396);
																v409 = ne64(v407, splat64(0u64 as u64));
																v410 = and_r(v396, v409);
																v411 = any(&v410);
																if v411 {
																	{ let mut b = bits(&v410); if b != 0 { let a = l64(add64(v407, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v295, v296) = (v393, v394);
																	break 'b60;
																} else {
																	(v295, v296) = (v393, v394);
																	break 'b60;
																}
															} else {
																(v295, v296) = (v393, v394);
																break 'b60;
															}
														} else {
															(v295, v296) = (v177, v178);
															break 'b60;
														}
													} else {
														(v295, v296) = (v177, v178);
														break 'b60;
													}
												} else {
													(v295, v296) = (v177, v178);
													break 'b60;
												}
											}
											v297 = bic_r(v190, v295);
											(v176, v177, v178) = (v297, v295, v296);
											continue 'l18;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v181 = bic_r(v52, v177);
								v182 = any(&v181);
								if v182 {
									v418 = add64(a0, splat64(316u64 as u64));
									v419 = lda_u32(v418, v181);
									v421 = ceq_r(v419, splat(4294967295u32 as u32));
									v422 = and_r(v181, v421);
									v423 = bsl_r(v422, splat(4294967295u32 as u32), v178);
									v424 = orr_r(v177, v422);
									v425 = bic_r(v181, v424);
									v426 = any(&v425);
									if v426 {
										v429 = lda_u32(v418, v425);
										iaefdede4072b1581(cx, fp.wrapping_add(1536), v425, a0, v429);
										(v171, v172) = (v424, v423);
										break 'b19;
									} else {
										(v171, v172) = (v424, v423);
										break 'b19;
									}
								} else {
									(v171, v172) = (v177, v178);
									break 'b19;
								}
							}
						} else {
							(v171, v172) = (v48, v49);
							break 'b19;
						}
					}
					v173 = bic_r(v43, v171);
					v174 = any(&v173);
					if v174 {
						(v43, v44, v45) = (v173, v171, v172);
						continue 'l3;
					} else {
						v41 = v172;
						break 'b4;
					}
				}
			}
		} else {
			v39 = ie6a2e067e2e84a1f(cx, fp.wrapping_add(0), v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `ch_view_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i667364f0b6790664(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v70: R<2>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v76: R<2>;
	let mut v83: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 2])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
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
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i6cff221b3d515d62(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `blob_find`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i66822ba86db5dd98(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u32;
	let mut v45: R<2>;
	let mut v51: i64;
	let mut v55: i64;
	let mut v56: bool;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: i64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v89: u64;
	let mut v90: i64;
	let mut v93: bool;
	let mut v94: R<2>;
	let mut v97: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (fp as u64).wrapping_add(37632);
		v22 = (fp as u64).wrapping_add(91136);
		id5430aa3e82300b9(cx, fp.wrapping_add(73216), v4, a0, a1, v21.wrapping_sub(v22));
		v25 = (fp as u64).wrapping_add(37936);
		(((v25 as u64)) as *mut u32).write_unaligned(1u32);
		v27 = (fp as u64).wrapping_add(37912);
		(((v27 as u64)) as *mut u64).write_unaligned(0u64);
		v29 = (fp as u64).wrapping_add(37896);
		(((v29 as u64)) as *mut i64).write_unaligned(v20);
		v31 = (fp as u64).wrapping_add(61440);
		v33 = (fp as u64).wrapping_add(18176);
		core::ptr::copy((v21 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v36 = i24f4910b87b1a1a3(cx, fp.wrapping_add(31232), v4, v18);
		if ((v36 != 4294967295u32)) {
			(v39, v40, v41) = (v36, v10, v17);
			'l3: loop {
				v50 = 1u32;
				'l5: loop {
					'b10: {
						v51 = ibe3165bddf80fd75(cx, fp.wrapping_add(31232), v4, a0, a1, v39, v50);
						v55 = (((a2.wrapping_add((((v50 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v56 = (v51 == v55);
						v57 = bic_r(v4, v40);
						v58 = any(&v57);
						if v58 {
							v62 = v50.wrapping_add(1u32);
							if v58 {
								'b15: {
									v65 = (v62 < 4u32);
									if v65 {
										v68 = if any(&v57) { v56 } else { v65 };
										v71 = v68;
										break 'b15;
									} else {
										v71 = v65;
										break 'b15;
									}
								}
								if v71 {
									v50 = v62;
									continue 'l5;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b16: {
						if ((!v56)) {
							(v77, v78) = (v40, v41);
							break 'b16;
						} else {
							if v58 {
								v82 = ibe3165bddf80fd75(cx, fp.wrapping_add(31232), v57, a0, a1, v39, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v82 as u32)));
								v85 = a3.wrapping_add(4u64);
								v86 = ibe3165bddf80fd75(cx, fp.wrapping_add(31232), v57, a0, a1, v39, 5u32);
								(((v85 as u64)) as *mut u32).write_unaligned(((v86 as u32)));
								v89 = a3.wrapping_add(8u64);
								v90 = ibe3165bddf80fd75(cx, fp.wrapping_add(31232), v57, a0, a1, v39, 6u32);
								(((v89 as u64)) as *mut u32).write_unaligned(((v90 as u32)));
								v93 = if any(&v57) { true } else { v41 };
								v94 = orr_r(v40, v57);
								(v77, v78) = (v94, v93);
								break 'b16;
							} else {
								(v77, v78) = (v40, v41);
								break 'b16;
							}
						}
					}
					v79 = bic_r(v4, v77);
					v80 = any(&v79);
					if v80 {
						v97 = i24f4910b87b1a1a3(cx, fp.wrapping_add(31232), v79, v18);
						if v80 {
							if ((v97 != 4294967295u32)) {
								(v39, v40, v41) = (v97, v77, v78);
								continue 'l3;
							} else {
								(v43, v44) = (v77, v78);
								break 'b4;
							}
						} else {
							(v43, v44) = (v77, v78);
							break 'b4;
						}
					} else {
						(v43, v44) = (v77, v78);
						break 'b4;
					}
				}
			}
		} else {
			(v43, v44) = (v10, v17);
			break 'b4;
		}
	}
	v45 = bic_r(v4, v43);
	return (if any(&v45) { false } else { v44 });
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6726c4bfafd8b909(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<4>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v20 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v22 = i3156f28262064e8b(cx, fp.wrapping_add(17920), v0, a0, (lo::<2, 4>(v20)));
		v28 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v34 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v36 = i3156f28262064e8b(cx, fp.wrapping_add(17920), v0, a0, (lo::<2, 4>(v34)));
		v42 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v48 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v54 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v56 = i3156f28262064e8b(cx, fp.wrapping_add(17920), v0, a0, (lo::<2, 4>(v54)));
		v57 = fla((fp as u64).wrapping_add(6400), 176);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a2)[first(&v0) & 7] as u64);
		v74 = eq64(a2, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(25600);
			i40a6e192e018509b(cx, fp.wrapping_add(17920), v0, v22, v28, v36, v42, v48, v56, a2, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6400);
			v85 = (fp as u64).wrapping_add(25600);
			ia18fa1eedbe6a143(cx, fp.wrapping_add(17920), v0, v58, v28, v62, v42, v48, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 176);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i673bd3cd133a98d5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			(v20, v21, v22) = (v0, 0u32, splat(0u32 as u32));
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
					v30 = clt_r(splat(v21 as u32), v28);
					v31 = and_r(v20, v30);
					v32 = any(&v31);
					if v32 {
						v41 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32)), R([vdupq_n_u32(0); 2]))), v31);
						v42 = ceq_r(v41, splat(2u32 as u32));
						v44 = orr_r(v42, ceq_r(v41, splat(4u32 as u32)));
						v47 = orr_r(v44, ceq_r(v41, splat(5u32 as u32)));
						v48 = and_r(v31, v47);
						v51 = bsl_r(v48, orr_r(v22, splat(1u32.wrapping_shl(v21 as u32) as u32)), v22);
						if v32 {
							v54 = v21.wrapping_add(1u32);
							(v20, v21, v22) = (v31, v54, v51);
							continue 'l3;
						} else {
							v18 = v51;
							break 'b4;
						}
					} else {
						v18 = v22;
						break 'b4;
					}
				} else {
					v18 = v22;
					break 'b4;
				}
			}
		} else {
			v16 = i570f1de959a28ca5(cx, fp.wrapping_add(0), v0, v9, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `text_unicode`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67477b0ab8711d92(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v57: u8;
	let mut v59: bool;
	let mut v62: bool;
	let mut v88: R<2>;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: u8;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: u8;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v50: bool;
	let mut v117: u32;
	let mut v118: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v66: u32;
	let mut v83: u32;
	let mut v130: u32;
	let mut v128: u32;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v69: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v74: u8;
	let mut v76: bool;
	let mut v79: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v57 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v59 = (((v57 as i32)) != (125i64 as i32));
								v62 = v59;
								break 'b10;
							} else {
								v62 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v62 {
								v49 = v34;
								'l17: loop {
									v50 = any(&v1);
									if v50 {
										v66 = v49.wrapping_add(1u32);
										if v50 {
											'b37: {
												v69 = (v66 < v19);
												if v69 {
													v74 = (((v20.wrapping_add(((v66 as u64))) as u64)) as *const u8).read_unaligned();
													v76 = (((v74 as i32)) != (125i64 as i32));
													v79 = v76;
													break 'b37;
												} else {
													v79 = v69;
													break 'b37;
												}
											}
											if v79 {
												v49 = v66;
												continue 'l17;
											} else {
												v52 = v66;
												break 'b18;
											}
										} else {
											v52 = v66;
											break 'b18;
										}
									} else {
										v52 = v49;
										break 'b18;
									}
								}
							} else {
								v52 = v34;
								break 'b18;
							}
						}
						if ((v52 < v19)) {
							v83 = v52.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v52, v83);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v52, v52);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i02e89dccf3639937(cx, fp.wrapping_add(3584), v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v88 = splat(4294967295u32 as u32);
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = icb6c3d977d87e3a7(cx, fp.wrapping_add(3584), v1, splat64(v20 as u64), splat(v38 as u32), splat(v39 as u32));
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		v44 = ceq_r(v41, splat(4294967295u32 as u32));
		v45 = and_r(v1, v44);
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			'b27: {
				v90 = cge_r(v41, splat(55296u32 as u32));
				v92 = and_r(v90, clt_r(v41, splat(56320u32 as u32)));
				v93 = v40.wrapping_add(1u32);
				v95 = and_r(v92, splat(if ((v93 < v19)) { u32::MAX } else { 0 }));
				v96 = v95;
				v97 = and_r(v46, v96);
				v100 = (((base_on(&v97, (v20.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v103 = and_r(v95, splat(if ((((v100 as i32)) == (92i64 as i32))) { u32::MAX } else { 0 }));
				v104 = v103;
				v105 = and_r(v46, v104);
				v108 = (((base_on(&v105, (v20.wrapping_add(((v93 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v112 = and_r(v103, splat(if ((((v108 as i32)) == (117i64 as i32))) { u32::MAX } else { 0 }));
				v113 = and_r(v46, v112);
				v114 = any(&v113);
				if v114 {
					'b30: {
						v117 = v40.wrapping_add(2u32);
						v118 = i02e89dccf3639937(cx, fp.wrapping_add(3584), v113, v20, v117, v19, 4u32);
						if ((v118 == 4294967295u32)) {
							v130 = 4294967295u32;
							break 'b30;
						} else {
							v128 = ibfcfce43adfc8433(cx, fp.wrapping_add(3584), v113, v20, v117, v118);
							v130 = v128;
							break 'b30;
						}
					}
					if ((v130 >= 56320u32)) {
						if ((v130 < 57344u32)) {
							(((a1 as u64)) as *mut u32).write_unaligned(v118);
							v139 = add_r(splat(65536u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v41, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v142 = bsl_r(v113, add_r(v139, splat(v130.wrapping_sub(56320u32) as u32)), splat(4294967295u32 as u32));
							v143 = orr_r(v45, v113);
							(v122, v123) = (v143, v142);
							break 'b27;
						} else {
							(v122, v123) = (v45, splat(4294967295u32 as u32));
							break 'b27;
						}
					} else {
						(v122, v123) = (v45, splat(4294967295u32 as u32));
						break 'b27;
					}
				} else {
					(v122, v123) = (v45, splat(4294967295u32 as u32));
					break 'b27;
				}
			}
			v124 = bic_r(v46, v122);
			v125 = any(&v124);
			if v125 {
				v146 = clt_r(v41, splat(55296u32 as u32));
				v147 = cge_r(v41, splat(57344u32 as u32));
				v151 = orr_r(v146, and_r(v147, cle_r(v41, splat(1114111u32 as u32))));
				v152 = bic_r(v124, v151);
				v154 = bsl_r(v124, bsl_r(v152, splat(4294967295u32 as u32), v41), v123);
				v88 = v154;
				break 'b11;
			} else {
				v88 = v123;
				break 'b11;
			}
		} else {
			v88 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v88;
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i675d794dc42dc74d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = i39c67d1df459442f(cx, fp.wrapping_add(2048), v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i27f924efea11cc9a(cx, fp.wrapping_add(2048), v37, add64(a0, splat64((((v25 as u64)).wrapping_mul(80u64)) as u64)), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67660fa72254450e(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i5bee43f4e708e48e(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67a8d0f39222a9ba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67a9edfe35788fce(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i52170a55a77f4aac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67c00659b6859fa9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	'b4: {
		v1 = k;
		v14 = (fp as u64).wrapping_add(7168);
		v15 = (fp as u64).wrapping_add(16384);
		v16 = (fp as u64).wrapping_add(44032);
		i2fcce086e193c7fe(cx, fp.wrapping_add(34304), v1, a0, v15.wrapping_sub(v16));
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 20);
		v21 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		v23 = v14.wrapping_add(40u64);
		v24 = (fp as u64).wrapping_add(17152);
		v25 = (fp as u64).wrapping_add(51712);
		ic276bb1c1788e68b(cx, fp.wrapping_add(34304), v1, a0, a1, v24.wrapping_sub(v25));
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 248);
		v29 = i7cea3fe42cf01dcb(cx, fp.wrapping_add(34304), v1, v23);
		v33 = (((a1.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v29)) {
			v36 = 1u32;
			'l3: loop {
				v37 = v36.wrapping_mul(2u32);
				v38 = any(&v1);
				if v38 {
					if ((v37 < v29)) {
						v36 = v37;
						continue 'l3;
					} else {
						v40 = v37;
						break 'b4;
					}
				} else {
					v40 = v37;
					break 'b4;
				}
			}
		} else {
			v40 = 1u32;
			break 'b4;
		}
	}
	v41 = (fp as u64).wrapping_add(25088);
	v42 = a2.wrapping_add(v41);
	v43 = v42.wrapping_add(0u64);
	v44 = v14.wrapping_add(0u64);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 20);
	v46 = v42.wrapping_add(40u64);
	core::ptr::copy((v23 as u64) as *const u8, (v46 as u64) as *mut u8, 248);
	(((v42.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v42.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v42.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v42.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v40);
	return ;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i67ecde1c7dbef66e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i898e454887fac8be(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `k0_term`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6836c98442c82a83(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: R<4>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = i536c77087ed2a5fe(cx, fp.wrapping_add(3072), v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(176u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = i3dc966733ac5d69b(cx, fp.wrapping_add(2048), v30, a0, a2);
			i7ed5e3d39b22d63d(cx, fp.wrapping_add(2048), v30, a1, 3u32, v35, v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = add64(a0, splat64(16u64 as u64));
						v56 = lda_u64(v55, v45);
						v61 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(176u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						i7ed5e3d39b22d63d(cx, fp.wrapping_add(2048), v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = icad2afe3a46fcf3c(cx, fp.wrapping_add(2048), v94, a0, a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								sta_u32(a3, v103, a2);
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = lda_u64(add64(a0, splat64(176u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							i7ed5e3d39b22d63d(cx, fp.wrapping_add(2048), v118, a1, 5u32, v122, v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = lda_u64(add64(a0, splat64(176u64 as u64)), v130);
							i7ed5e3d39b22d63d(cx, fp.wrapping_add(2048), v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						sta_u32(a3, v131, a2);
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6859b9bf0d5deecf(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68629058bba767a9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i1daff8cd068f0f7a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i3951698ec0d028da(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `kill_less`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68812fafa23c9662(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 2]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32_o(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 2]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32_o(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 2]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32_o(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 2]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = ide86edee5f731918(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68a03d2ca01bee6b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = if7882998a59e021b(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `probe_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68d48602704be2a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = ib01055a7eb5277cd(cx, fp.wrapping_add(1024), v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}


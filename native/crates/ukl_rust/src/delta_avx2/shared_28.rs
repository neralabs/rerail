//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62b8a5767564e910(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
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
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v365: R<2>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v306: R<1>;
	let mut v307: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v376: bool;
	let mut v308: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v395: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v543: R<1>;
	let mut v333: u32;
	let mut v356: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v441: bool;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v455: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v458: u64;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v456: bool;
	let mut v521: R<1>;
	let mut v522: u64;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v541: R<1>;
	let mut v482: u64;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v493: R<1>;
	let mut v494: R<2>;
	let mut v496: R<1>;
	let mut v498: R<2>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(50688);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(33792), v17, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(7936), 176);
	v76 = (l64(v75)[first(&v17) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = if873a0907899c359(cx, fp.wrapping_add(33792), v17, a3, a27);
	v80 = ceq_r(v78, splat(4294967295u32 as u32));
	v81 = and_r(v17, v80);
	v82 = bic_r(v17, v81);
	v83 = any(&v82);
	if v83 {
		v85 = (words1(v78)[first(&v82) & 7] as u32);
		v86 = i27891ce86ca6cef4(cx, fp.wrapping_add(33792), v82, a3, v85);
		v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v82);
		v89 = mul_r(v78, v88);
		v92 = add64(splat64(a1 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v82);
		v95 = mul_r(v78, v94);
		v97 = add64(splat64(a2 as u64), cat_w(v95, R([vdupq_n_u32(0); 1])));
		v101 = mul_r(v78, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v104 = add64(splat64(a4 as u64), v103);
		v105 = add64(splat64(a5 as u64), v103);
		v107 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v101.0[r], v82.0[r])));
		v108 = cne_r(v107, splat(0u32 as u32));
		v109 = v108;
		v110 = bic_r(v82, v109);
		v112 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v101.0[r], v110.0[r])));
		v115 = orr_r(v108, cne_r(v112, splat(0u32 as u32)));
		v116 = and_r(v82, v115);
		v117 = orr_r(v81, v116);
		v118 = bic_r(v82, v117);
		v119 = any(&v118);
		if v119 {
			v124 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
			v125 = lda_u32(a3, v118);
			v130 = lda_u32_o(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v125), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v118);
			v132 = cge_r(v124, v130);
			v133 = and_r(v118, v132);
			v134 = orr_r(v117, v133);
			v135 = bic_r(v118, v134);
			v136 = any(&v135);
			if v136 {
				v140 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v89.0[r], v135.0[r])));
				v141 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v140);
				v143 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v89.0[r], v135.0[r])));
				v144 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v143);
				v146 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v89.0[r], v135.0[r])));
				v147 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v146);
				v149 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u32, v89.0[r], v135.0[r])));
				v150 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v149);
				v152 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v89.0[r], v135.0[r])));
				v153 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v152);
				v155 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u32, v89.0[r], v135.0[r])));
				v156 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v135, v71, v155);
				v157 = add64(v153, splat64(324u64 as u64));
				v158 = lda_u32(v157, v135);
				v165 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v135);
				v168 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v169 = and_r(v135, v168);
				v170 = orr_r(v134, v169);
				v171 = bic_r(v135, v170);
				v172 = any(&v171);
				if v172 {
					'b11: {
						v175 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v171, v95), 1);
						v177 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v171, v95), 1);
						v178 = (words1(v175)[first(&v171) & 7] as u32);
						v179 = i475c7a9cc94008ae(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
						v180 = lda_u32(v157, v171);
						v187 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v124), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
						v188 = i175e70350fa30a40(cx, fp.wrapping_add(33792), v171, v141, v187, v175);
						v189 = add64(v156, splat64(320u64 as u64));
						v190 = lda_u32(v189, v171);
						v191 = sub_r(v190, splat(1u32 as u32));
						v193 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u32, v89.0[r], v171.0[r])));
						v194 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v171, v71, v193);
						v196 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u32, v89.0[r], v171.0[r])));
						v197 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v171, v71, v196);
						v199 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u32, v89.0[r], v171.0[r])));
						v200 = i26aa269383ae28bc(cx, fp.wrapping_add(33792), v171, v71, v199);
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
							v220 = (words1(v177)[first(&v171) & 7] as u32);
							v221 = (fp as u64).wrapping_add(22784);
							v222 = (fp as u64).wrapping_add(37376);
							i012cb8e6f104af88(cx, fp.wrapping_add(33792), v171, v219, v194, v197, 5u32, v220, 2u32, v200, v221.wrapping_sub(v222));
							break 'b11;
						} else {
							v226 = (l64(v92)[first(&v171) & 7] as u64);
							v227 = (words1(v177)[first(&v171) & 7] as u32);
							v228 = (fp as u64).wrapping_add(22784);
							v229 = (fp as u64).wrapping_add(37376);
							i457f0031d8d30ec0(cx, fp.wrapping_add(33792), v171, v226, v202, v206, 5u32, v227, 2u32, v211, v228.wrapping_sub(v229));
							break 'b11;
						}
					}
					v234 = ld_u32(((fp as u64).wrapping_add(22784).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v235 = lda_u32(v157, v171);
					v242 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v235, v124), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
					v243 = v242;
					v244 = i5361ec7f980dc932(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
					v245 = cne_r(v244, splat(4294967295u32 as u32));
					v246 = (words1(v177)[first(&v171) & 7] as u32);
					v247 = i03958aa59eeb85e7(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178, v246);
					v248 = i9e57177c2c59e3d8(cx, fp.wrapping_add(33792), v171, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247);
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
										v270 = add64(v267, cat_w(mul_r(splat(16u32 as u32), v253), R([vdupq_n_u32(0); 1])));
										v271 = { let a = l64(v270); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v263); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v273 = ceq_r(v271, splat(0u32 as u32));
										v274 = and_r(v263, v273);
										v275 = any(&v274);
										if v275 {
											v279 = { let a = l64(v270); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v124, splat(1u32 as u32))); let b = bits(&v274); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
														v316 = lda_u32(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v306);
														v318 = clt_r(splat(v307 as u32), v316);
														v319 = and_r(v306, v318);
														v320 = any(&v319);
														if v320 {
															v326 = add64(v156, cat_w(add_r(v297, splat(8u32.wrapping_mul(v307) as u32)), R([vdupq_n_u32(0); 1])));
															v327 = i25792e26c7435813(cx, fp.wrapping_add(33792), v319, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v307);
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
											v337 = (words1(v175)[first(&v303) & 7] as u32);
											v338 = (words1(v177)[first(&v303) & 7] as u32);
											v339 = i0092586d83cc36bb(cx, fp.wrapping_add(33792), v303, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247, v336, v337, v338);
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
									v370 = add64(v365, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v370); let xs = words1(v243); let ys = [0; 8]; let b = bits(&v360); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
										v388 = lda_u32_o(add64(v150, cat_w(add_r(add_r(v382, mul_r(splat(128u32 as u32), v380)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v361);
										v389 = cne_r(v388, splat(0u32 as u32));
										v390 = v389;
										v391 = and_r(v361, v390);
										v392 = any(&v391);
										if v392 {
											v401 = add64(v156, splat64(384u64 as u64));
											v406 = add64(v401, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v407 = i7efca899e4ec6785(cx, fp.wrapping_add(33792), v391, splat64(v71 as u64), v141, v150, v201, v153, v124);
											{ let a = l64(v406); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v407)))); let ys = [0; 8]; let b = bits(&v391); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v414 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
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
												v429 = i15767f2f3603b18f(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v428);
												v430 = i8b77a6481aa13a4c(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v150, v201, v378, v428, v429);
												v432 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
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
																	v466 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v451);
																	v467 = i1f909efa0da5e841(cx, fp.wrapping_add(41472), v451, splat64(v458 as u64), v156, v258, v429, v466);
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
																v493 = lda_u32_o(add64(v486, mul64(cat_w(add_r(v488, v378), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v478);
																v494 = i26aa269383ae28bc(cx, fp.wrapping_add(41984), v478, v482, v493);
																v496 = sub_r(and_r(v430, splat(268435455u32 as u32)), splat(1u32 as u32));
																v498 = lda_u64_o(add64(v494, splat64(600u64 as u64)), v478);
																v504 = lda_u32_o(add64(v494, add64(v498, cat_w(mul_r(splat(4u32 as u32), v496), R([vdupq_n_u32(0); 1])))), v478);
																v506 = bsl_r(v478, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v476);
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
													v521 = lda_u32_o(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v514);
													v522 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v522 as u64) as *mut u8, 176);
													v530 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v514);
													v531 = i1f909efa0da5e841(cx, fp.wrapping_add(41472), v514, splat64(v522 as u64), v156, v258, v521, v530);
													v532 = cne_r(v531, splat(4294967295u32 as u32));
													v533 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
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
							v397 = ceq_r(v395, R([vdupq_n_u32(0); 1]));
							v398 = and_r(v171, v397);
							v399 = any(&v398);
							if v399 {
								v543 = lda_u32(v157, v398);
								sta_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v543, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v398, splat(1879048191u32 as u32));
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

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62e6ec39c651dc13(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<1>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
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
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
		return ;
	}
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62ee24830e5208d0(cx: Cx) {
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
	i45f0dfadeb99f47e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6310b7900e7069e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = i3da52405010071fc(cx, fp.wrapping_add(8704), v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6320615e9bad2bc4(cx: Cx) {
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
	i4ca1463106d23af5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6366727ef45c37c6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v180: R<2>;
	let mut v227: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(101376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(84480), v5, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(84480), v5, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(84480), v5, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(104448);
					id63f2054200a5945(cx, fp.wrapping_add(84480), v105, v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(84480), v105, v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(87552);
					i0ec926127775c1de(cx, fp.wrapping_add(84480), v105, v117, v114, v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = i3da52405010071fc(cx, fp.wrapping_add(84480), v105, v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = i3da52405010071fc(cx, fp.wrapping_add(84480), v105, v55, v132);
					v134 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(110592);
					i12c309f7ba4a8a66(cx, fp.wrapping_add(84480), v105, splat64(v133 as u64), v108, v138, v140.wrapping_sub(v141));
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(84504), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84524), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v168; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v162, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v162, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v170; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v162, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v162, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v180 = fla((fp as u64).wrapping_add(45056), 4);
						v227 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v162, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i87bac7acfbb48a54(cx, fp.wrapping_add(84480), v162, v227, v124, 24u32, v124, v186, v128, v185, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 480);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(121856);
					i1de72341bcaccdb5(cx, fp.wrapping_add(84480), v163, v108, splat64(v130 as u64), v193.wrapping_sub(v194));
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(112640);
					i45b135c100688c52(cx, fp.wrapping_add(84480), v163, v139, v192, splat64(v130 as u64), v198.wrapping_sub(v199));
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					v203 = (fp as u64).wrapping_add(70144);
					v204 = (fp as u64).wrapping_add(100352);
					i9b79ad0aaffb9361(cx, fp.wrapping_add(84480), v163, v108, v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v208 = fla((fp as u64).wrapping_add(77056), 216);
					v209 = (fp as u64).wrapping_add(77056);
					i9b79ad0aaffb9361(cx, fp.wrapping_add(84480), v163, v108, v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					i3cd7c2193648f3c1(cx, fp.wrapping_add(84480), v163, v197, v124, 32u32, v145, v147, v149, v219, sub_r(v96, v159));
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

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6366e1f432be5711(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i8b77583a537568f0(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6397ab7a5a7ec531(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(59904);
		i1a24eaf414c40895(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(43008);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(39936), v2, v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(55808);
				ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v2, v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(32512);
				ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v2, v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i82a11ea577231726(cx, fp.wrapping_add(39936), v2, v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63c349892c996ab8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = i5a1bc18d2fd91260(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63fe5d6a9e75febe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v159: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v254: u64;
	let mut v255: u64;
	let mut v259: u64;
	let mut v260: u64;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v292: u64;
	let mut v293: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v344: u64;
	let mut v345: u64;
	let mut v337: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v384: u64;
	let mut v385: u64;
	let mut v389: u64;
	let mut v390: u64;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v404: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: u64;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v406: R<1>;
	let mut v423: u64;
	let mut v424: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v33 = idebbd5fad8a1e61e(cx, fp.wrapping_add(35840), v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(200u64 as u64));
						v58 = i5d583e901cbdaf14(cx, fp.wrapping_add(35840), v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(35840), 56);
							cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v61);
							v78 = i912142b582c92c20(cx, fp.wrapping_add(35840), v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(35840), 56);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
						v124 = i27cd8a26c8187e5d(cx, fp.wrapping_add(35840), v50, a0, a1, v33, v40, v122);
						v125 = lda_u64(v25, v50);
						v127 = if46f4198d99b8321(cx, fp.wrapping_add(35840), v50, v125, add64(a0, splat64(200u64 as u64)), v33);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v50, v129);
						v131 = bic_r(v50, v129);
						v132 = any(&v130);
						if v132 {
							v140 = i3b4ecb0e4bd3e7d5(cx, fp.wrapping_add(35840), v130, a0, a1, a2, v127);
							v143 = v140;
							break 'b17;
						} else {
							v143 = splat(v13 as u32);
							break 'b17;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v124, splat(4294967295u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bsl_r(v147, v144, v65);
					v149 = orr_r(v66, v147);
					v150 = bic_r(v50, v149);
					v151 = any(&v150);
					if v151 {
						'b29: {
							v153 = ceq_r(v40, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v159 = lda_u64(v25, v155);
								v166 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v155);
								v168 = bsl_r(v155, ceq_r(v166, splat(4294967295u32 as u32)), v153);
								v171 = v168;
								break 'b29;
							} else {
								v171 = v153;
								break 'b29;
							}
						}
						v172 = v171;
						v173 = and_r(v150, v172);
						v174 = bsl_r(v173, splat(0u32 as u32), v148);
						v175 = orr_r(v149, v173);
						v176 = bic_r(v150, v175);
						v177 = any(&v176);
						if v177 {
							'b44: {
								v179 = fla((fp as u64).wrapping_add(10752), 368);
								v180 = fla((fp as u64).wrapping_add(22528), 368);
								v181 = (l64(a0)[first(&v176) & 7] as u64);
								v183 = eq64(a0, splat64(v181 as u64));
								v184 = bic_r(v176, v183);
								v185 = any(&v184);
								if v185 {
									v188 = (fp as u64).wrapping_add(22528);
									v189 = (fp as u64).wrapping_add(70656);
									i356514fcc2a243c2(cx, fp.wrapping_add(35840), v176, a0, a1, a2, v33, v124, v188.wrapping_sub(v189));
									break 'b44;
								} else {
									v193 = (fp as u64).wrapping_add(22528);
									v194 = (fp as u64).wrapping_add(70656);
									i0dbda0a77adaf410(cx, fp.wrapping_add(35840), v176, v181, a1, a2, v33, v124, v193.wrapping_sub(v194));
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22528), &v176, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(35840), v176, a0, a1, v179, v33, v127);
							v200 = ib7224bd88fe25f76(cx, fp.wrapping_add(35840), v176, v179);
							v202 = bsl_r(v176, add_r(v200, v144), v174);
							v203 = orr_r(v175, v176);
							(v135, v136) = (v203, v202);
							break 'b16;
						} else {
							(v135, v136) = (v175, v174);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v66, v65);
					break 'b16;
				}
			}
			v137 = bic_r(v44, v135);
			v138 = any(&v137);
			if v138 {
				'b28: {
					v205 = lda_u64(v25, v137);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
					v213 = lda_u64(v25, v137);
					v219 = lda_u32_o(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v137);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v137, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((fp as u64).wrapping_add(41728), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								v254 = (fp as u64).wrapping_add(41728);
								v255 = (fp as u64).wrapping_add(53760);
								i5c1bd8ac0779fd01(cx, fp.wrapping_add(45056), v222, a0, v212, v254.wrapping_sub(v255));
								break 'b30;
							} else {
								v259 = (fp as u64).wrapping_add(41728);
								v260 = (fp as u64).wrapping_add(53760);
								ibde4873f92057c3c(cx, fp.wrapping_add(45056), v222, v227, v212, v259.wrapping_sub(v260));
								break 'b30;
							}
						}
						v265 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v266 = bsl_r(v222, v265, splat(0u32 as u32));
						v234 = v266;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v137);
					v237 = lda_u32_o(add64(v235, v36), v137);
					v241 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v137, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = i47ea6a4079302792(cx, fp.wrapping_add(35840), v137, a0, a1);
					v245 = add64(a0, splat64(200u64 as u64));
					v246 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(35840), v137, v245, v243, v244);
					v248 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(35840), v137, v245, sub_r(R([vdupq_n_u32(0); 1]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v270 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
						v271 = and_r(v251, v270);
						v272 = bsl_r(v271, splat(0u32 as u32), v136);
						v273 = orr_r(v135, v271);
						v274 = bic_r(v251, v273);
						v275 = any(&v274);
						if v275 {
							'b45: {
								v283 = fla((fp as u64).wrapping_add(11776), 368);
								v284 = fla((fp as u64).wrapping_add(23552), 368);
								v285 = (l64(a0)[first(&v274) & 7] as u64);
								v287 = eq64(a0, splat64(v285 as u64));
								v288 = bic_r(v274, v287);
								v289 = any(&v288);
								if v289 {
									v292 = (fp as u64).wrapping_add(23552);
									v293 = (fp as u64).wrapping_add(53760);
									ia388d1c4fd47638b(cx, fp.wrapping_add(35840), v274, a0, v212, v292.wrapping_sub(v293));
									break 'b45;
								} else {
									v297 = (fp as u64).wrapping_add(23552);
									v298 = (fp as u64).wrapping_add(53760);
									ia4566d0e3873dd41(cx, fp.wrapping_add(35840), v274, v285, v212, v297.wrapping_sub(v298));
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v274, 368);
							v303 = ib7224bd88fe25f76(cx, fp.wrapping_add(35840), v274, v283);
							v304 = bsl_r(v274, v303, v272);
							v305 = orr_r(v273, v274);
							(v278, v279) = (v305, v304);
							break 'b37;
						} else {
							(v278, v279) = (v273, v272);
							break 'b37;
						}
					} else {
						(v278, v279) = (v135, v136);
						break 'b37;
					}
				}
				v280 = bic_r(v137, v278);
				v281 = any(&v280);
				if v281 {
					'b50: {
						v307 = v246;
						v308 = and_r(v280, v307);
						v309 = bic_r(v280, v307);
						v310 = any(&v308);
						if v310 {
							'b53: {
								v313 = bic_r(v308, v250);
								v314 = any(&v313);
								if v314 {
									'b56: {
										v328 = fla((fp as u64).wrapping_add(41728), 80);
										v329 = (l64(a0)[first(&v313) & 7] as u64);
										v331 = eq64(a0, splat64(v329 as u64));
										v332 = bic_r(v313, v331);
										v333 = any(&v332);
										if v333 {
											v339 = (fp as u64).wrapping_add(41728);
											v340 = (fp as u64).wrapping_add(53760);
											i5c1bd8ac0779fd01(cx, fp.wrapping_add(45056), v313, a0, v219, v339.wrapping_sub(v340));
											break 'b56;
										} else {
											v344 = (fp as u64).wrapping_add(41728);
											v345 = (fp as u64).wrapping_add(53760);
											ibde4873f92057c3c(cx, fp.wrapping_add(45056), v313, v329, v219, v344.wrapping_sub(v345));
											break 'b56;
										}
									}
									v350 = ld_u32(((fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v351 = bsl_r(v313, v350, splat(0u32 as u32));
									v336 = v351;
									break 'b53;
								} else {
									v336 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v337 = sub_r(v336, v234);
							v317 = v337;
							break 'b50;
						} else {
							v317 = splat(v13 as u32);
							break 'b50;
						}
					}
					v318 = bsl_r(v309, splat(0u32 as u32), v317);
					v321 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
					v322 = and_r(v280, v321);
					v323 = bsl_r(v322, v318, v279);
					v324 = orr_r(v278, v322);
					v325 = bic_r(v280, v324);
					v326 = any(&v325);
					if v326 {
						(v355, v356) = (v325, v219);
						'l57: loop {
							'b62: {
								v357 = any(&v355);
								if v357 {
									v368 = cne_r(v356, splat(4294967295u32 as u32));
									v371 = and_r(v368, cne_r(v356, v212));
									v372 = and_r(v355, v371);
									v373 = any(&v372);
									if v373 {
										'b67: {
											v376 = fla((fp as u64).wrapping_add(12288), 80);
											v377 = (l64(a0)[first(&v372) & 7] as u64);
											v379 = eq64(a0, splat64(v377 as u64));
											v380 = bic_r(v372, v379);
											v381 = any(&v380);
											if v381 {
												v384 = (fp as u64).wrapping_add(12288);
												v385 = (fp as u64).wrapping_add(44544);
												i5c1bd8ac0779fd01(cx, fp.wrapping_add(35840), v372, a0, v356, v384.wrapping_sub(v385));
												break 'b67;
											} else {
												v389 = (fp as u64).wrapping_add(12288);
												v390 = (fp as u64).wrapping_add(44544);
												ibde4873f92057c3c(cx, fp.wrapping_add(35840), v372, v377, v356, v389.wrapping_sub(v390));
												break 'b67;
											}
										}
										v395 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v396 = bsl_r(v372, v395, v356);
										v397 = bic_r(v372, v324);
										(v355, v356) = (v397, v396);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v360 = cne_r(v356, v212);
							v361 = and_r(v325, v360);
							v363 = bsl_r(v361, add_r(v318, v234), v323);
							v364 = orr_r(v324, v361);
							v365 = bic_r(v325, v364);
							v366 = any(&v365);
							if v366 {
								(v401, v402, v403) = (v365, v219, v318);
								'l68: loop {
									'b73: {
										v404 = any(&v401);
										if v404 {
											v409 = cne_r(v402, v212);
											v410 = and_r(v401, v409);
											v411 = any(&v410);
											if v411 {
												'b76: {
													v414 = fla((fp as u64).wrapping_add(12288), 80);
													v415 = fla((fp as u64).wrapping_add(14848), 80);
													v416 = (l64(a0)[first(&v410) & 7] as u64);
													v418 = eq64(a0, splat64(v416 as u64));
													v419 = bic_r(v410, v418);
													v420 = any(&v419);
													if v420 {
														v423 = (fp as u64).wrapping_add(14848);
														v424 = (fp as u64).wrapping_add(44544);
														i5c1bd8ac0779fd01(cx, fp.wrapping_add(35840), v410, a0, v402, v423.wrapping_sub(v424));
														break 'b76;
													} else {
														v428 = (fp as u64).wrapping_add(14848);
														v429 = (fp as u64).wrapping_add(44544);
														ibde4873f92057c3c(cx, fp.wrapping_add(35840), v410, v416, v402, v428.wrapping_sub(v429));
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v410, 80);
												v435 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v436 = i13888049e247ea3d(cx, fp.wrapping_add(35840), v410, v414);
												v438 = bsl_r(v410, add_r(v403, v436), v403);
												v439 = bsl_r(v410, v435, v402);
												v440 = bic_r(v410, v364);
												(v401, v402, v403) = (v440, v439, v438);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v406 = bsl_r(v365, v403, v363);
									v54 = v406;
									break 'b5;
								}
							} else {
								v54 = v363;
								break 'b5;
							}
						}
					} else {
						v54 = v323;
						break 'b5;
					}
				} else {
					v54 = v279;
					break 'b5;
				}
			} else {
				v54 = v136;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6402c10fcc318cb4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v162: R<1>;
	v7 = k;
	v28 = fla((fp as u64).wrapping_add(3584), 480);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v7, 480);
	v30 = fla((fp as u64).wrapping_add(3804), 480);
	v31 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v32 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v33 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v34 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = i89dca983723b3c14(cx, fp.wrapping_add(21504), v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32_o(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v39);
			v49 = fla((fp as u64).wrapping_add(3588), 480);
			v50 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 480);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
					v58 = bsl_r(v53, { let w0 = words1(v48); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32_o(add64(a0, cat_w(v59, R([vdupq_n_u32(0); 1]))), v53);
					v69 = lo::<1, 2>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v73 = add64(a0, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 1])));
					v74 = fla((fp as u64).wrapping_add(3808), 480);
					v75 = ld_u32(((fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
					sta_u32_o(v73, v53, add_r(v75, v58));
					v78 = add_r(v42, splat(72u32 as u32));
					v82 = lda_u32_o(add64(a0, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v98 = lda_u32_o(add64(a0, cat_w(v78, R([vdupq_n_u32(0); 1]))), v85);
						v104 = add64(a0, cat_w((lo::<1, 2>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 1])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 1]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32_o(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = i8b32c3c7991e9acd(cx, fp.wrapping_add(21504), v85, v107, v58, v111, v115);
						sta_u8_o(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v125 = lda_u32_o(add64(a0, cat_w(add_r(v121, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v141 = lda_u32_o(add64(a0, cat_w(v121, R([vdupq_n_u32(0); 1]))), v133);
						v145 = lo::<1, 2>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v150 = add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32_o(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = id6f7f4a96a2505ba(cx, fp.wrapping_add(21504), v133, v151, v58, v157);
						sta_u64_o(v150, v133, v158);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((fp as u64).wrapping_add(21760), 480);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(3584), &v90, 480);
			v166 = i89dca983723b3c14(cx, fp.wrapping_add(37888), v90, a0, v164, v32);
			v170 = lda_u32_o(add64(a0, cat_w(add_r(v166, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v185 = lda_u32_o(add64(a0, cat_w(v179, R([vdupq_n_u32(0); 1]))), v175);
				v189 = lo::<1, 2>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v193 = add64(a0, cat_w(add_r(v189, v190), R([vdupq_n_u32(0); 1])));
				v194 = fla((fp as u64).wrapping_add(3808), 480);
				v195 = ld_u32(((fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
				v196 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
				sta_u32_o(v193, v175, add_r(v195, bsl_r(v175, { let w0 = words1(v48); let w1 = words1(v196); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v205 = lda_u32_o(add64(a0, cat_w(v200, R([vdupq_n_u32(0); 1]))), v175);
				v212 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190), R([vdupq_n_u32(0); 1])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64_o(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 1]))), v175);
				v222 = lo::<1, 2>(shr64(v220, (32u64 as u32) % 64));
				sta_u32_o(v212, v175, and_r(v222, splat(((!1u32)) as u32)));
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

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6404f30bf48050da(cx: Cx) {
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
	i2b42f935748eb227(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i641b97b1120aa0e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i24c5ebf56b43752f(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64326df288d6bee6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i643d54e7e9f39d6d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ie120ac49c81d9cdb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}


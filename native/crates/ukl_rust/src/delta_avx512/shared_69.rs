//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1d8a6b0cce21417(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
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
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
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
	let mut v222: R<2>;
	let mut v225: u64;
	let mut v226: u32;
	let mut v228: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v364: R<2>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v375: bool;
	let mut v307: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v394: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v335: R<1>;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v400: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v409: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v542: R<1>;
	let mut v332: u32;
	let mut v355: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v440: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v457: u64;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v455: bool;
	let mut v520: R<1>;
	let mut v521: u64;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v540: R<1>;
	let mut v481: u64;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v495: R<1>;
	let mut v497: R<2>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(33792), v17);
	v74 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v74 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = i4caff4591b38563f(cx, fp.wrapping_add(33792), v17, a3, a27);
	v79 = ceq_r(v77, splat(4294967295u32 as u32));
	v80 = and_r(v17, v79);
	v81 = bic_r(v17, v80);
	v82 = any(&v81);
	if v82 {
		v84 = (words1(v77)[first(&v81) & 15] as u32);
		v85 = i11d65065709ea9ed(cx, fp.wrapping_add(33792), v81, a3, v84);
		v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v81);
		v88 = mul_r(v77, v87);
		v91 = add64(splat64(a1 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v81);
		v94 = mul_r(v77, v93);
		v96 = add64(splat64(a2 as u64), cat_w(v94, R([vdupq_n_u32(0); 1])));
		v100 = mul_r(v77, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v102 = mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v103 = add64(splat64(a4 as u64), v102);
		v104 = add64(splat64(a5 as u64), v102);
		v106 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v100.0[r], v81.0[r])));
		v107 = cne_r(v106, splat(0u32 as u32));
		v108 = v107;
		v109 = bic_r(v81, v108);
		v111 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v100.0[r], v109.0[r])));
		v114 = orr_r(v107, cne_r(v111, splat(0u32 as u32)));
		v115 = and_r(v81, v114);
		v116 = orr_r(v80, v115);
		v117 = bic_r(v81, v116);
		v118 = any(&v117);
		if v118 {
			v123 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(16u32 as u32)), a28);
			v124 = lda_u32(a3, v117);
			v129 = lda_u32_o(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v117);
			v131 = cge_r(v123, v129);
			v132 = and_r(v117, v131);
			v133 = orr_r(v116, v132);
			v134 = bic_r(v117, v133);
			v135 = any(&v134);
			if v135 {
				v139 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v88.0[r], v134.0[r])));
				v140 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v139);
				v142 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v88.0[r], v134.0[r])));
				v143 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v142);
				v145 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v88.0[r], v134.0[r])));
				v146 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v145);
				v148 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u32, v88.0[r], v134.0[r])));
				v149 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v148);
				v151 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v88.0[r], v134.0[r])));
				v152 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v151);
				v154 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u32, v88.0[r], v134.0[r])));
				v155 = ic40392be0397b996(cx, fp.wrapping_add(33792), v134, v71, v154);
				v156 = add64(v152, splat64(324u64 as u64));
				v157 = lda_u32(v156, v134);
				v164 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v123), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v134);
				v167 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v168 = and_r(v134, v167);
				v169 = orr_r(v133, v168);
				v170 = bic_r(v134, v169);
				v171 = any(&v170);
				if v171 {
					'b11: {
						v174 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v170, v94), 1);
						v176 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v170, v94), 1);
						v177 = (words1(v174)[first(&v170) & 15] as u32);
						v178 = i4cb28ecb15c4d4d9(cx, fp.wrapping_add(33792), v170, v140, v149, v152, v123, v177);
						v179 = lda_u32(v156, v170);
						v186 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v179, v123), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v170);
						v187 = i315b0e7f3c779852(cx, fp.wrapping_add(33792), v170, v140, v186, v174);
						v188 = add64(v155, splat64(320u64 as u64));
						v189 = lda_u32(v188, v170);
						v190 = sub_r(v189, splat(1u32 as u32));
						v191 = fla((fp as u64).wrapping_add(22784), 56);
						v193 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u32, v88.0[r], v170.0[r])));
						v194 = ic40392be0397b996(cx, fp.wrapping_add(33792), v170, v71, v193);
						v196 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u32, v88.0[r], v170.0[r])));
						v197 = ic40392be0397b996(cx, fp.wrapping_add(33792), v170, v71, v196);
						v199 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u32, v88.0[r], v170.0[r])));
						v200 = ic40392be0397b996(cx, fp.wrapping_add(33792), v170, v71, v199);
						v201 = fla((fp as u64).wrapping_add(24576), 56);
						v202 = (l64(v194)[first(&v170) & 15] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v170, v204);
						v206 = (l64(v197)[first(&v170) & 15] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v170, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v170) & 15] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v170, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v91)[first(&v170) & 15] as u64);
							v220 = (words1(v176)[first(&v170) & 15] as u32);
							i24f3619fcce869ec(cx, fp.wrapping_add(33792), v170, v219, v194, v197, 5u32, v220, 2u32, v200);
							v222 = fla((fp as u64).wrapping_add(37376), 56);
							cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(37376), &v170, 56);
							break 'b11;
						} else {
							v225 = (l64(v91)[first(&v170) & 15] as u64);
							v226 = (words1(v176)[first(&v170) & 15] as u32);
							i22c34b18c1947f56(cx, fp.wrapping_add(33792), v170, v225, v202, v206, 5u32, v226, 2u32, v211);
							v228 = (fp as u64).wrapping_add(37376);
							cpy(at((fp as u64).wrapping_add(24576), iota(0), 56), [(v228 as u64); 16], &v170, 56);
							break 'b11;
						}
					}
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(24576), &v170, 56);
					v233 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v234 = lda_u32(v156, v170);
					v241 = lda_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v234, v123), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v170);
					v242 = v241;
					v243 = i62456bb01bd97113(cx, fp.wrapping_add(33792), v170, v140, v149, v152, v123, v177);
					v244 = cne_r(v243, splat(4294967295u32 as u32));
					v245 = (words1(v176)[first(&v170) & 15] as u32);
					v246 = i456e5a742d2f0703(cx, fp.wrapping_add(33792), v170, v140, v149, v152, v123, v177, v245);
					v247 = id96f9205475001ee(cx, fp.wrapping_add(33792), v170, splat64(v71 as u64), v140, v143, v146, v149, v191, v152, v123, v187, v246);
					v248 = and_r(v247, v190);
					(v250, v251, v252, v253, v254) = (v170, 0u32, v248, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v255 = any(&v250);
							if v255 {
								v261 = cle_r(splat(v251 as u32), v190);
								v262 = and_r(v250, v261);
								v263 = any(&v262);
								if v263 {
									'b22: {
										v266 = add64(v155, splat64(384u64 as u64));
										v269 = add64(v266, cat_w(mul_r(splat(16u32 as u32), v252), R([vdupq_n_u32(0); 1])));
										v270 = { let a = l64(v269); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v262); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v272 = ceq_r(v270, splat(0u32 as u32));
										v273 = and_r(v262, v272);
										v274 = any(&v273);
										if v274 {
											v278 = { let a = l64(v269); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v123, splat(1u32 as u32))); let b = bits(&v273); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v279 = bsl_r(v273, v278, v270);
											v282 = v279;
											break 'b22;
										} else {
											v282 = v270;
											break 'b22;
										}
									}
									'b29: {
										v284 = ceq_r(v282, splat(0u32 as u32));
										v285 = and_r(v262, v284);
										v286 = any(&v285);
										if v286 {
											v288 = bsl_r(v285, splat(if true { u32::MAX } else { 0 }), v253);
											v289 = lda_u32(v188, v285);
											v291 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v289));
											v293 = lda_u32(add64(v155, splat64(324u64 as u64)), v285);
											v296 = add_r(v291, mul_r(mul_r(splat(8u32 as u32), v293), v252));
											(v305, v306) = (v285, 0u32);
											'l28: loop {
												'b41: {
													v307 = any(&v305);
													if v307 {
														v315 = lda_u32(add64(v140, cat_w(add_r(v187, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v305);
														v317 = clt_r(splat(v306 as u32), v315);
														v318 = and_r(v305, v317);
														v319 = any(&v318);
														if v319 {
															v325 = add64(v155, cat_w(add_r(v296, splat(8u32.wrapping_mul(v306) as u32)), R([vdupq_n_u32(0); 1])));
															v326 = i0194fc6c1b967ce7(cx, fp.wrapping_add(33792), v318, splat64(v71 as u64), v140, v143, v146, v149, v191, v152, v123, v187, v306);
															sta_u64(v325, v318, v326);
															v328 = bic_r(v318, v169);
															v329 = any(&v328);
															if v329 {
																v332 = v306.wrapping_add(1u32);
																(v305, v306) = (v328, v332);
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
												v309 = bic_r(v285, v169);
												v310 = orr_r(v254, v309);
												(v299, v300) = (v310, v288);
												break 'b29;
											}
										} else {
											(v299, v300) = (v254, v253);
											break 'b29;
										}
									}
									'b42: {
										v301 = bic_r(v262, v299);
										v302 = bic_r(v301, v169);
										v303 = any(&v302);
										if v303 {
											v335 = sub_r(v282, splat(1u32 as u32));
											v336 = (words1(v174)[first(&v302) & 15] as u32);
											v337 = (words1(v176)[first(&v302) & 15] as u32);
											v338 = if5ea385c70386cd1(cx, fp.wrapping_add(33792), v302, splat64(v71 as u64), v140, v143, v146, v149, v191, v152, v123, v187, v246, v335, v336, v337);
											v339 = v338;
											v340 = and_r(v302, v339);
											v341 = orr_r(v299, v340);
											v342 = bic_r(v302, v341);
											v343 = bic_r(v342, v169);
											v346 = bsl_r(v343, and_r(add_r(v252, splat(1u32 as u32)), v190), v252);
											(v349, v350) = (v341, v346);
											break 'b42;
										} else {
											(v349, v350) = (v299, v252);
											break 'b42;
										}
									}
									v351 = bic_r(v262, v349);
									v352 = bic_r(v351, v169);
									v353 = any(&v352);
									if v353 {
										v355 = v251.wrapping_add(1u32);
										(v250, v251, v252, v253, v254) = (v352, v355, v350, v300, v349);
										continue 'l12;
									} else {
										(v257, v258) = (v350, v300);
										break 'b17;
									}
								} else {
									(v257, v258) = (v252, v253);
									break 'b17;
								}
							} else {
								(v257, v258) = (v252, v253);
								break 'b17;
							}
						}
						if v171 {
							'b27: {
								v358 = v244;
								v359 = and_r(v170, v358);
								v360 = bic_r(v170, v358);
								v361 = any(&v359);
								if v361 {
									v364 = add64(v155, splat64(384u64 as u64));
									v369 = add64(v364, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v257), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v369); let xs = words1(v242); let ys = [0; 16]; let b = bits(&v359); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v374 = v258;
									break 'b27;
								} else {
									v374 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v375 = any(&v360);
								if v375 {
									'b43: {
										v377 = and_r(v246, splat(2147483647u32 as u32));
										v379 = add_r(mul_r(v176, splat(8u32 as u32)), v377);
										v381 = lda_u32_o(add64(v149, splat64(324u64 as u64)), v360);
										v387 = lda_u32_o(add64(v149, cat_w(add_r(add_r(v381, mul_r(splat(128u32 as u32), v379)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v360);
										v388 = cne_r(v387, splat(0u32 as u32));
										v389 = v388;
										v390 = and_r(v360, v389);
										v391 = any(&v390);
										if v391 {
											v400 = add64(v155, splat64(384u64 as u64));
											v405 = add64(v400, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v257), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v406 = i4f42cc97cbf74fce(cx, fp.wrapping_add(33792), v390, splat64(v71 as u64), v140, v149, v191, v152, v123);
											{ let a = l64(v405); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v406)))); let ys = [0; 16]; let b = bits(&v390); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v413 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
									v414 = and_r(v360, v413);
									v415 = bic_r(v360, v413);
									v416 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v374);
									v417 = any(&v415);
									if v417 {
										'b56: {
											v421 = and_r(v388, cne_r(v233, splat(0u32 as u32)));
											v422 = and_r(v415, v421);
											v423 = bic_r(v415, v421);
											v424 = any(&v422);
											if v424 {
												v427 = fla((fp as u64).wrapping_add(28416), 128);
												v428 = i13f3e01d87edf703(cx, fp.wrapping_add(33792), v422, splat64(v71 as u64), v140, v143, v146, v149, v191, v152, v123, v187, v427);
												v429 = i020064c1590df171(cx, fp.wrapping_add(33792), v422, splat64(v71 as u64), v149, v191, v377, v427, v428);
												v431 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v242.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v432 = and_r(v422, v431);
												v433 = bic_r(v422, v431);
												v434 = ceq_r(v429, splat(0u32 as u32));
												v435 = bsl_r(v432, v434, v416);
												v436 = any(&v433);
												if v436 {
													'b63: {
														v442 = v434;
														v443 = and_r(v433, v442);
														v444 = bic_r(v433, v442);
														v445 = any(&v443);
														if v445 {
															'b66: {
																v448 = ceq_r(v178, splat(4294967295u32 as u32));
																v449 = v448;
																v450 = bic_r(v443, v449);
																v451 = any(&v450);
																if v451 {
																	v457 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v457 as u64) as *mut u8, 176);
																	v465 = lda_u32_o(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v450);
																	v466 = i47c3c53ac972585e(cx, fp.wrapping_add(41472), v450, splat64(v457 as u64), v155, v257, v428, v465);
																	v468 = bsl_r(v450, ceq_r(v466, splat(4294967295u32 as u32)), v448);
																	v471 = v468;
																	break 'b66;
																} else {
																	v471 = v448;
																	break 'b66;
																}
															}
															v472 = bsl_r(v443, v471, v435);
															v454 = v472;
															break 'b63;
														} else {
															v454 = v435;
															break 'b63;
														}
													}
													v455 = any(&v444);
													if v455 {
														'b72: {
															v475 = ceq_r(and_r(v429, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v476 = v475;
															v477 = and_r(v444, v476);
															v478 = any(&v477);
															if v478 {
																v481 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v481 as u64) as *mut u8, 176);
																v483 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v477, 56);
																v485 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v486 = fla((fp as u64).wrapping_add(39456), 56);
																v487 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v492 = lda_u32_o(add64(v485, mul64(cat_w(add_r(v487, v377), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v477);
																v493 = ic40392be0397b996(cx, fp.wrapping_add(41984), v477, v481, v492);
																v495 = sub_r(and_r(v429, splat(268435455u32 as u32)), splat(1u32 as u32));
																v497 = lda_u64_o(add64(v493, splat64(600u64 as u64)), v477);
																v503 = lda_u32_o(add64(v493, add64(v497, cat_w(mul_r(splat(4u32 as u32), v495), R([vdupq_n_u32(0); 1])))), v477);
																v505 = bsl_r(v477, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v503.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v475);
																v508 = v505;
																break 'b72;
															} else {
																v508 = v475;
																break 'b72;
															}
														}
														v509 = bsl_r(v444, v508, v454);
														v439 = v509;
														break 'b56;
													} else {
														v439 = v454;
														break 'b56;
													}
												} else {
													v439 = v435;
													break 'b56;
												}
											} else {
												v439 = v416;
												break 'b56;
											}
										}
										v440 = any(&v423);
										if v440 {
											'b69: {
												v511 = ceq_r(v178, splat(4294967295u32 as u32));
												v512 = v511;
												v513 = bic_r(v423, v512);
												v514 = any(&v513);
												if v514 {
													v520 = lda_u32_o(add64(v140, cat_w(add_r(v187, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v513);
													v521 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v521 as u64) as *mut u8, 176);
													v529 = lda_u32_o(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v513);
													v530 = i47c3c53ac972585e(cx, fp.wrapping_add(41472), v513, splat64(v521 as u64), v155, v257, v520, v529);
													v531 = cne_r(v530, splat(4294967295u32 as u32));
													v532 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v242.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v533 = and_r(v531, splat(1));
													v536 = bsl_r(v513, ceq_r(v533, and_r(v532, splat(1))), v511);
													v539 = v536;
													break 'b69;
												} else {
													v539 = v511;
													break 'b69;
												}
											}
											v540 = bsl_r(v423, v539, v439);
											v394 = v540;
											break 'b38;
										} else {
											v394 = v439;
											break 'b38;
										}
									} else {
										v394 = v416;
										break 'b38;
									}
								} else {
									v394 = v374;
									break 'b38;
								}
							}
							v396 = ceq_r(v394, R([vdupq_n_u32(0); 1]));
							v397 = and_r(v170, v396);
							v398 = any(&v397);
							if v398 {
								v542 = lda_u32(v156, v397);
								sta_u32_o(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v542, v123), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v397, splat(1879048191u32 as u32));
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

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1da2dcbad34314b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1defffe78daab07(cx: Cx) {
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
	ie92017294d3cfd6a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1f6c4404291d42d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i3db640ab619ba5ea(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i3db640ab619ba5ea(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id21aaa3b06865b73(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = (fp as u64).wrapping_add(38912);
			iae0f54e8afd14029(cx, fp.wrapping_add(57344), v48, a0, a1, a4, a6, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = (fp as u64).wrapping_add(76288);
			v55 = (fp as u64).wrapping_add(48128);
			v57 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v53 as u64) as *const u8, (v57 as u64) as *mut u8, 280);
			v63 = i7e249918e3a0fbb5(cx, fp.wrapping_add(30720), v48, v57, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v66, v67) = (v48, v63);
			break 'b3;
		} else {
			(v66, v67) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v68 = bic_r(v2, v66);
		v69 = any(&v68);
		if v69 {
			v71 = (((v26 as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a7), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v68, v75), 1);
			v79 = fla((fp as u64).wrapping_add(18688), 176);
			v80 = fla((fp as u64).wrapping_add(24320), 4);
			i6e453eaa5d334f5a(cx, fp.wrapping_add(30720), v68, a0, a2, v78, a3, v25);
			v82 = fla((fp as u64).wrapping_add(48640), 176);
			cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(48640), &v68, 176);
			v88 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v78), splat(0u32 as u32))));
			v91 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v68, v88), 1);
			v92 = v91;
			v97 = i40933a2f99b28036(cx, fp.wrapping_add(30720), v68, splat64(a1 as u64), v79, v92, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v98 = bsl_w(v68, v97, v67);
			v101 = v98;
			break 'b6;
		} else {
			v101 = v67;
			break 'b6;
		}
	}
	return v101;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2203d7c909468bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v37 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22391e8c74a7e81(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `po_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22645279fb198f4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v161: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	v1 = k;
	v157 = fla((fp as u64).wrapping_add(0), 4);
	v158 = (fp as u64).wrapping_add(0);
	v159 = a4.wrapping_sub(v158);
	v160 = add64(v157, splat64(v159 as u64));
	v17 = i31bfa1d212b083fc(cx, fp.wrapping_add(12288), v1, a0, a1, a2);
	{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(10752), 4);
	v161 = (fp as u64).wrapping_add(10752);
	{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
				v49 = clt_r(v48, v17);
				v50 = v49;
				v51 = and_r(v22, v50);
				v52 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
				v55 = and_r(v49, clt_r(v52, splat(16u32 as u32)));
				v56 = and_r(v22, v55);
				v57 = any(&v56);
				if v57 {
					'b13: {
						v60 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
						v61 = fla((fp as u64).wrapping_add(11008), 8);
						v62 = (((fp as u64).wrapping_add(10752).wrapping_add(first(&v56) as u64 * 4)) as *const u32).read_unaligned();
						v63 = i7a047e41ba448d72(cx, fp.wrapping_add(12288), v56, a0, a1, a2, v62, v61);
						v64 = ceq_r(v63, splat(4u32 as u32));
						v67 = orr_r(v64, ceq_r(v63, splat(5u32 as u32)));
						v68 = and_r(v56, v67);
						v69 = bic_r(v56, v67);
						v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
						v73 = bsl_r(v68, orr_r(v23, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v70.0[r], vdupq_n_u32(31))))))), v23);
						v74 = any(&v69);
						if v74 {
							'b16: {
								v77 = ceq_r(v63, splat(1u32 as u32));
								v78 = v77;
								v79 = and_r(v69, v78);
								v80 = any(&v79);
								if v80 {
									v87 = ld64n((fp as u64).wrapping_add(11008) as u64);
									v88 = ie4e76a44b4b6e3ec(cx, fp.wrapping_add(12288), v79, a0, a1, v87, a3);
									v89 = bsl_r(v79, v88, v77);
									v92 = v89;
									break 'b16;
								} else {
									v92 = v77;
									break 'b16;
								}
							}
							v93 = v92;
							v94 = and_r(v69, v93);
							v95 = bic_r(v69, v93);
							v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
							v99 = bsl_r(v94, orr_r(v73, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v96.0[r], vdupq_n_u32(31))))))), v73);
							v100 = any(&v95);
							if v100 {
								'b24: {
									v102 = and_r(v95, v78);
									v103 = bic_r(v95, v78);
									v104 = any(&v102);
									if v104 {
										{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v102, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v111 = ceq_r(v63, splat(6u32 as u32));
								v112 = and_r(v103, v111);
								v113 = bic_r(v103, v111);
								v114 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
								v117 = bsl_r(v112, orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v114.0[r], vdupq_n_u32(31))))))), v24);
								v118 = ceq_r(v63, splat(0u32 as u32));
								v119 = v118;
								v120 = and_r(v113, v119);
								v121 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
								v125 = and_r(v118, clt_r(add_r(v121, splat(1u32 as u32)), v17));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, splat(1u32 as u32), v25);
								(v83, v84, v85) = (v99, v117, v127);
								break 'b13;
							} else {
								(v83, v84, v85) = (v99, v24, v25);
								break 'b13;
							}
						} else {
							(v83, v84, v85) = (v73, v24, v25);
							break 'b13;
						}
					}
					if v57 {
						v129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
						{ let v = add_r(v129, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v56, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						(v22, v23, v24, v25) = (v56, v83, v84, v85);
						continue 'l1;
					} else {
						(v28, v29, v30) = (v85, v83, v84);
						break 'b6;
					}
				} else {
					(v28, v29, v30) = (v25, v23, v24);
					break 'b6;
				}
			} else {
				(v28, v29, v30) = (v25, v23, v24);
				break 'b6;
			}
		}
		v31 = add64(a0, splat64(180u64 as u64));
		v32 = lda_u32(v31, v1);
		v33 = add64(a1, splat64(24u64 as u64));
		v34 = lda_u64(v33, v1);
		v35 = add64(a1, splat64(32u64 as u64));
		v36 = lda_u64(v35, v1);
		v37 = i3cd92c0618c2cfdb(cx, fp.wrapping_add(22016), v1, a0, v34, v36, a2);
		v38 = i9713e780f8a96329(cx, fp.wrapping_add(22016), v1, a0, v32, v37, splat(4u32 as u32));
		v39 = lda_u64(a1, v1);
		v41 = lda_u32_o(add64(v39, splat64(440u64 as u64)), v1);
		v44 = eq64(v38, cat_w(v41, R([vdupq_n_u32(0); 1])));
		v45 = and_r(v1, v44);
		v46 = any(&v45);
		if v46 {
			'b19: {
				v134 = ceq_r(v28, splat(0u32 as u32));
				v135 = v134;
				v136 = and_r(v45, v135);
				v137 = any(&v136);
				if v137 {
					v140 = lda_u64(a1, v136);
					v141 = lda_u32(v31, v136);
					v142 = lda_u64(v33, v136);
					v143 = lda_u64(v35, v136);
					v144 = i3cd92c0618c2cfdb(cx, fp.wrapping_add(22016), v136, a0, v142, v143, a2);
					v145 = i9713e780f8a96329(cx, fp.wrapping_add(22016), v136, a0, v141, v144, splat(5u32 as u32));
					v146 = i15bab40128afe33d(cx, fp.wrapping_add(12288), v136, v140, v145, v17, v29, v30, v161);
					v148 = bsl_r(v136, cne_r(v146, splat(4294967295u32 as u32)), v134);
					v151 = v148;
					break 'b19;
				} else {
					v151 = v134;
					break 'b19;
				}
			}
			v152 = v151;
			v153 = bic_r(v45, v152);
			{ let v = bsl_r(v153, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v159 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			return v29;
		} else {
			return v29;
		}
	}
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22e741ca9b800f8(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i8dbbf97d755636b9(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2309d0e651a5bf7(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	if6a1f67fbc9189d7(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id230a94e716e8ff9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `ord_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id27482fe736f16e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: bool;
	let mut v116: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v101: u64;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(18944), v2, a0, v22);
	v24 = (fp as u64).wrapping_add(6912);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	iee9670ae01b24017(cx, fp.wrapping_add(18944), v2, a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v24 as u64) as *mut u8, 80);
	v32 = (fp as u64).wrapping_add(7008);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	(((v32 as u64)) as *mut u32).write_unaligned(v34);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = v24.wrapping_add(80u64);
			v41 = v38.wrapping_add((((v37 as u64)).wrapping_mul(4u64)));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v104 = (((v19 as u64)) as *const u64).read_unaligned();
				v109 = (((v104.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v112 = v109;
				break 'b4;
			} else {
				v112 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v41 as u64)) as *mut u32).write_unaligned(v112);
			v114 = any(&v2);
			if v114 {
				v116 = v37.wrapping_add(1u32);
				if v114 {
					if ((v116 < 4u32)) {
						v37 = v116;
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
		v45 = (fp as u64).wrapping_add(7016);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(v47);
		v49 = (fp as u64).wrapping_add(7048);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v24 as u64) as *const u8, (v51 as u64) as *mut u8, 104);
		v53 = (fp as u64).wrapping_add(19552);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = i1d65ab002303f956(cx, fp.wrapping_add(23552), v2, v23, v50, v54, v51.wrapping_add(80u64));
		(((v49 as u64)) as *mut u8).write_unaligned((((v56 != 4294967295u32)) as u8));
		v59 = (fp as u64).wrapping_add(7020);
		v60 = (fp as u64).wrapping_add(6960);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = (fp as u64).wrapping_add(6956);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		(((v59 as u64)) as *mut u32).write_unaligned(v61.wrapping_sub(v63));
		v66 = (fp as u64).wrapping_add(7024);
		v67 = (((v59 as u64)) as *const u32).read_unaligned();
		(((v66 as u64)) as *mut u32).write_unaligned(v67.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v72 = (fp as u64).wrapping_add(7028);
		v74 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v72 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v74 as u32))));
		v78 = (fp as u64).wrapping_add(7032);
		v79 = (((v72 as u64)) as *const u32).read_unaligned();
		(((v78 as u64)) as *mut u32).write_unaligned(v79.wrapping_add(32u32));
		v82 = (fp as u64).wrapping_add(7036);
		v83 = (((v78 as u64)) as *const u32).read_unaligned();
		v84 = (((v59 as u64)) as *const u32).read_unaligned();
		v86 = 4u32.wrapping_mul(v84).wrapping_add(7u32);
		(((v82 as u64)) as *mut u32).write_unaligned(v83.wrapping_add(((v86 & ((!7u32))))));
		v91 = (fp as u64).wrapping_add(7040);
		v92 = (((v82 as u64)) as *const u32).read_unaligned();
		v93 = (((v66 as u64)) as *const u32).read_unaligned();
		(((v91 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(8u32.wrapping_mul(v93)));
		v97 = (fp as u64).wrapping_add(7044);
		v98 = (((v91 as u64)) as *const u32).read_unaligned();
		(((v97 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(16u32));
		v101 = (fp as u64).wrapping_add(14336);
		core::ptr::copy((v24 as u64) as *const u8, (v101 as u64) as *mut u8, 144);
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ad57e00e046617(cx: &Cx, fp: *mut u8, k: R<1>, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2d90a55d5f63874(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2eb553d36b9ad2f(cx: Cx) {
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
	i69d88e383ea457bc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id305cf2edb25bb16(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v52: u32;
	let mut v47: R<1>;
	let mut v53: i64;
	let mut v57: i64;
	let mut v58: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: i64;
	let mut v87: u64;
	let mut v88: i64;
	let mut v91: u64;
	let mut v92: i64;
	let mut v95: bool;
	let mut v96: R<1>;
	let mut v99: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (fp as u64).wrapping_add(37632);
		v22 = (fp as u64).wrapping_add(49408);
		i2e8ee27b6599c040(cx, fp.wrapping_add(73216), v4, a0, a1);
		v24 = (fp as u64).wrapping_add(91136);
		core::ptr::copy((v24 as u64) as *const u8, (v21 as u64) as *mut u8, 368);
		v27 = (fp as u64).wrapping_add(37936);
		(((v27 as u64)) as *mut u32).write_unaligned(1u32);
		v29 = (fp as u64).wrapping_add(37912);
		(((v29 as u64)) as *mut u64).write_unaligned(0u64);
		v31 = (fp as u64).wrapping_add(37896);
		(((v31 as u64)) as *mut i64).write_unaligned(v20);
		v33 = (fp as u64).wrapping_add(61440);
		v35 = (fp as u64).wrapping_add(18176);
		core::ptr::copy((v21 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v38 = i018c0ba408411c69(cx, fp.wrapping_add(31232), v4, v18);
		if ((v38 != 4294967295u32)) {
			(v41, v42, v43) = (v38, v10, v17);
			'l3: loop {
				v52 = 1u32;
				'l5: loop {
					'b10: {
						v53 = ic79096763cf2c604(cx, fp.wrapping_add(31232), v4, a0, a1, v41, v52);
						v57 = (((a2.wrapping_add((((v52 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v58 = (v53 == v57);
						v59 = bic_r(v4, v42);
						v60 = any(&v59);
						if v60 {
							v64 = v52.wrapping_add(1u32);
							if v60 {
								'b15: {
									v67 = (v64 < 4u32);
									if v67 {
										v70 = if any(&v59) { v58 } else { v67 };
										v73 = v70;
										break 'b15;
									} else {
										v73 = v67;
										break 'b15;
									}
								}
								if v73 {
									v52 = v64;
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
						if ((!v58)) {
							(v79, v80) = (v42, v43);
							break 'b16;
						} else {
							if v60 {
								v84 = ic79096763cf2c604(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v84 as u32)));
								v87 = a3.wrapping_add(4u64);
								v88 = ic79096763cf2c604(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 5u32);
								(((v87 as u64)) as *mut u32).write_unaligned(((v88 as u32)));
								v91 = a3.wrapping_add(8u64);
								v92 = ic79096763cf2c604(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 6u32);
								(((v91 as u64)) as *mut u32).write_unaligned(((v92 as u32)));
								v95 = if any(&v59) { true } else { v43 };
								v96 = orr_r(v42, v59);
								(v79, v80) = (v96, v95);
								break 'b16;
							} else {
								(v79, v80) = (v42, v43);
								break 'b16;
							}
						}
					}
					v81 = bic_r(v4, v79);
					v82 = any(&v81);
					if v82 {
						v99 = i018c0ba408411c69(cx, fp.wrapping_add(31232), v81, v18);
						if v82 {
							if ((v99 != 4294967295u32)) {
								(v41, v42, v43) = (v99, v79, v80);
								continue 'l3;
							} else {
								(v45, v46) = (v79, v80);
								break 'b4;
							}
						} else {
							(v45, v46) = (v79, v80);
							break 'b4;
						}
					} else {
						(v45, v46) = (v79, v80);
						break 'b4;
					}
				}
			}
		} else {
			(v45, v46) = (v10, v17);
			break 'b4;
		}
	}
	v47 = bic_r(v4, v45);
	return (if any(&v47) { false } else { v46 });
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id338a49a2485fb8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3ed2d3f21e93283(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v317: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v315: u64;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v271: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: u32;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v304: u64;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v310: R<1>;
	let mut v312: R<1>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v317 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v317 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v98, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v315 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words1(v42)[first(&v13) & 15] as u32);
		v79 = (words1(v77)[first(&v13) & 15] as u32);
		v80 = (words1(v48)[first(&v13) & 15] as u32);
		v81 = ib5bb088378c163dd(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v315, v78, v79, v80);
		v82 = (words1(v45)[first(&v13) & 15] as u32);
		v83 = i4ddfb53b681639b7(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words1(v49)[first(&v13) & 15] as u32);
		v85 = i4ddfb53b681639b7(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 15] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							i9ed97bdfbfe94ba1(cx, fp.wrapping_add(26112), v126, a0, v130);
							v147 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						} else {
							ic8c7ad680ec71fcd(cx, fp.wrapping_add(26112), v126, v132, v130);
							v151 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						}
					}
					v155 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v156 = lda_u32(v122, v126);
					v157 = lda_u32(v122, v126);
					v158 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(26112), v126, a0, v157);
					v160 = lda_u64_o(add64(v158, splat64(336u64 as u64)), v126);
					v161 = lo::<1, 2>(v160);
					v162 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v162, 1, v126, v155);
					v166 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v166, 1, v126, v156);
					v170 = add_r(v81, splat(144u32 as u32));
					v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v126, cat_w(v161, R([vdupq_n_u32(0); 1])));
					v175 = add_r(v81, splat(4u32 as u32));
					v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 1])));
					v178 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v175), 1);
					{ let i = words1(v175); stj_u32(v126, orr_r(v178, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 15] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					i736addff963a34b2(cx, fp.wrapping_add(26112), v93, a0);
					v183 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					ie910b696f65a9074(cx, fp.wrapping_add(26112), v93, v140);
					v187 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v190 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v191 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v192 = i741a2964961435cb(cx, fp.wrapping_add(26112), v93, a2, a5, 1u32, v81, v191, true);
				v193 = ceq_r(v192, R([vdupq_n_u32(0); 1]));
				v194 = v193;
				v195 = bic_r(v93, v194);
				v196 = any(&v195);
				if v196 {
					v198 = i741a2964961435cb(cx, fp.wrapping_add(26112), v195, a2, a5, 1u32, v83, 0u32, false);
					v200 = bsl_r(v195, ceq_r(v198, R([vdupq_n_u32(0); 1])), v193);
					v203 = v200;
					break 'b22;
				} else {
					v203 = v193;
					break 'b22;
				}
			}
			'b25: {
				v204 = v203;
				v205 = bic_r(v93, v204);
				v206 = any(&v205);
				if v206 {
					v208 = i741a2964961435cb(cx, fp.wrapping_add(26112), v205, a2, a5, 1u32, v85, 0u32, false);
					v210 = bsl_r(v205, ceq_r(v208, R([vdupq_n_u32(0); 1])), v203);
					v213 = v210;
					break 'b25;
				} else {
					v213 = v203;
					break 'b25;
				}
			}
			v214 = v213;
			v215 = and_r(v93, v214);
			v216 = orr_r(v92, v215);
			v217 = bic_r(v93, v216);
			v218 = any(&v217);
			if v218 {
				'b30: {
					v220 = lda_u64(v39, v217);
					v222 = lda_u32_o(add64(v220, splat64(12u64 as u64)), v217);
					v223 = cne_r(v222, splat(0u32 as u32));
					v224 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
					v225 = v224;
					v226 = and_r(v217, v225);
					v227 = any(&v226);
					if v227 {
						v230 = (words1(v48)[first(&v226) & 15] as u32);
						v231 = i29a23b180b4abef4(cx, fp.wrapping_add(26112), v226, a2, a5, 1u32, v81, v230);
						v233 = bsl_r(v226, ceq_r(v231, R([vdupq_n_u32(0); 1])), v224);
						v236 = v233;
						break 'b30;
					} else {
						v236 = v224;
						break 'b30;
					}
				}
				'b33: {
					v237 = v236;
					v238 = bic_r(v217, v237);
					v239 = any(&v238);
					if v239 {
						v241 = (words1(v49)[first(&v238) & 15] as u32);
						v242 = i29a23b180b4abef4(cx, fp.wrapping_add(26112), v238, a2, a5, 1u32, v85, v241);
						v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 1])), v236);
						v247 = v244;
						break 'b33;
					} else {
						v247 = v236;
						break 'b33;
					}
				}
				v248 = v247;
				v249 = and_r(v217, v248);
				v250 = orr_r(v216, v249);
				v251 = bic_r(v217, v250);
				v252 = any(&v251);
				if v252 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v260 = a2.wrapping_add(336u64);
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v263 = a2.wrapping_add(344u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v266 = a2.wrapping_add(352u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						if v252 {
							v271 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v271 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v252 {
									v282 = v271.wrapping_add(4u32);
									if v252 {
										if ((v282 < 432u32)) {
											v271 = v282;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v276 = v223;
						v277 = and_r(v251, v276);
						v278 = any(&v277);
						if v278 {
							v290 = (words1(v48)[first(&v277) & 15] as u32);
							v291 = ia0cb926628de5ba5(cx, fp.wrapping_add(26112), v277, a0, a2, v290, a5);
							v293 = ceq_r(v291, splat(4294967295u32 as u32));
							v294 = and_r(v277, v293);
							v295 = orr_r(v250, v294);
							v296 = bic_r(v277, v295);
							v297 = any(&v296);
							if v297 {
								v304 = a2.wrapping_add(392u64);
								(((v304 as u64)) as *mut u64).write_unaligned((l64(cat_w(v291, R([vdupq_n_u32(0); 1])))[last(&v296)] as u64));
								v300 = v295;
								break 'b48;
							} else {
								v300 = v295;
								break 'b48;
							}
						} else {
							v300 = v250;
							break 'b48;
						}
					}
					v301 = bic_r(v251, v300);
					v302 = any(&v301);
					if v302 {
						v310 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v301);
						v312 = i8cbe686790887801(cx, fp.wrapping_add(26112), v301, a5, a4, cat_w(v310, R([vdupq_n_u32(0); 1])));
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
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id41b723bac198bcb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = lda_u64_o(a0, v1);
		v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64_o(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id439dbef266a290f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32_o(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(44u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(40u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32_o(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = i3618b0345a45211f(cx, fp.wrapping_add(0), v0, v14, a1);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4ba4ad76c7e3da9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(2048), v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = i1388bd71e9c74a47(cx, fp.wrapping_add(2048), v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4ddaae282447bc5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i2d2a913f4cb2f013(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e599355fef62ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	stj_u64(v1, v8, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = ie5c5aafdcd609e6e(cx, fp.wrapping_add(2560), v1, v12, v13, v14, a1);
	stj_u32(v1, v15, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i55c4158c0bd797dd(cx, fp.wrapping_add(2560), v1, v18, v13, v19, a1);
	stj_u32(v1, v20, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5260fb24ca66283(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id527fbe6e8685796(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = (((base_on(&v35, (a4.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = cne_r(v44, splat(v48 as u32));
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5382fd619e64c25(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32768), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		ibc47fd26fe4b20c9(cx, fp.wrapping_add(32768), v3, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5451ed77bd2f551(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	'b3: {
		v3 = k;
		v20 = add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64));
		v22 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v3);
		v23 = lo::<1, 2>(v22);
		v25 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v26 = fla((fp as u64).wrapping_add(15104), 64);
		v27 = (l64(a1)[first(&v3) & 15] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			ic83a37e11acd4f24(cx, fp.wrapping_add(25600), v3, a1, v25);
			v34 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			ib2cf00c6ea2fdc93(cx, fp.wrapping_add(25600), v3, v27, v25);
			v38 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v42 = ld_u32(((fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v44 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v46 = lda_u32_o(add64(v44, splat64(12u64 as u64)), v3);
	v47 = cne_r(v46, splat(0u32 as u32));
	v48 = fla((fp as u64).wrapping_add(7168), 248);
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v51 = fla((fp as u64).wrapping_add(17408), 248);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, v20, |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(17408).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v42, |j| (((fp as u64).wrapping_add(17408).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u8(v3, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(17408).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58494afe4675fb2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i1054f4bc82c6f17c(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = iff8aaf5e1644254b(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = iff8aaf5e1644254b(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 15] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 15] as u64);
					v69 = (l64(a1)[first(&v67) & 15] as u64);
					v70 = (l64(a2)[first(&v67) & 15] as u64);
					v71 = (words1(v38)[first(&v67) & 15] as u32);
					v72 = ie6eebd05aa8ca113(cx, fp.wrapping_add(3584), v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5c22c9f2c9c5585(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32_o(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32_o(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v24);
				v41 = lda_u32_o(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = ib8d9122458f5cb71(cx, fp.wrapping_add(0), v2, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}


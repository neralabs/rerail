//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c595ba57ff2452b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v66: bool;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v195: R<4>;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u64;
	let mut v381: R<4>;
	let mut v382: u64;
	let mut v388: R<4>;
	let mut v393: R<2>;
	let mut v269: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v394: bool;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v314: u32;
	let mut v335: u32;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v590: u32;
	let mut v594: R<2>;
	let mut v417: u64;
	let mut v420: R<2>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v435: u32;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v448: u64;
	let mut v451: R<2>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v488: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v505: u64;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v503: bool;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: u64;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v588: R<2>;
	let mut v529: u64;
	let mut v531: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v535: u32;
	let mut v536: R<2>;
	let mut v540: R<2>;
	let mut v541: R<4>;
	let mut v543: R<2>;
	let mut v545: R<4>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v66 = false;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(51200);
	i9c8e94a77e689ade(cx, fp.wrapping_add(34304), v17, v77.wrapping_sub(v78));
	v81 = fla((fp as u64).wrapping_add(7936), 176);
	v82 = (l64(v81)[first(&v17) & 7] as u64);
	core::ptr::copy((v82 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v84 = ia215259217eebe44(cx, fp.wrapping_add(34304), v17, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i6506bd37c82c5674(cx, fp.wrapping_add(34304), v17, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v75) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v17, v125);
			v127 = bic_r(v17, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v127, v77, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					'b16: {
						v166 = (((v95 as u64)) as *const u32).read_unaligned();
						v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = i9d2b6c655e5ba272(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v170 = (((v148 as u64)) as *const u32).read_unaligned();
						v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), v118), splat(0u32 as u32))));
						v177 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v174), 1);
						v178 = i15e3c223888abed2(cx, fp.wrapping_add(34304), v162, v132, v177, v166);
						v179 = v147.wrapping_add(320u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = v180.wrapping_sub(1u32);
						v183 = (((v92.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v184 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v162, v77, v183);
						v186 = (((v92.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v187 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v162, v77, v186);
						v189 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v190 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v162, v77, v189);
						v191 = (fp as u64).wrapping_add(22784);
						v192 = (fp as u64).wrapping_add(37888);
						i1c573199502ecbeb(cx, fp.wrapping_add(34304), v162, v92, v184, v187, 5u32, v168, 2u32, v190, v191.wrapping_sub(v192));
						v195 = fla((fp as u64).wrapping_add(22784), 56);
						v196 = (l64(v195)[first(&v162) & 7] as u64);
						core::ptr::copy((v196 as u64) as *const u8, (v191 as u64) as *mut u8, 56);
						v199 = (((v191.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v200 = (((v148 as u64)) as *const u32).read_unaligned();
						v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v200 as u32), v118), splat(2u32 as u32))));
						v207 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v204), 1);
						v208 = v207;
						v209 = ia4d7349e7f4a70c3(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v210 = cne_r(v209, splat(4294967295u32 as u32));
						v211 = i557dba00870bbfe1(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166, v168);
						v212 = ib645f8f5db081c11(cx, fp.wrapping_add(34304), v162, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211);
						v213 = and_r(v212, splat(v181 as u32));
						if v163 {
							if ((0u32 <= v181)) {
								(v216, v217, v218, v219, v220) = (v162, v213, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v221 = v147.wrapping_add(384u64);
										v222 = mul_r(splat(16u32 as u32), v217);
										v224 = add64(splat64(v221 as u64), cat_w(v222, R([vdupq_n_u32(0); 2])));
										v225 = { let mut b = bits(&v216); let mut o = [0; 8]; if b != 0 { let _ix = words2(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v227 = ceq_r(v225, splat(0u32 as u32));
										v228 = and_r(v216, v227);
										v229 = any(&v228);
										if v229 {
											v240 = { let mut b = bits(&v228); let mut o = [0; 8]; if b != 0 { let _ix = words2(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v118, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v241 = bsl_r(v228, v240, v225);
											v244 = v241;
											break 'b24;
										} else {
											v244 = v225;
											break 'b24;
										}
									}
									'b31: {
										v246 = ceq_r(v244, splat(0u32 as u32));
										v247 = and_r(v216, v246);
										v248 = any(&v247);
										if v248 {
											v250 = bsl_r(v247, splat(if true { u32::MAX } else { 0 }), v218);
											v251 = (((v179 as u64)) as *const u32).read_unaligned();
											v253 = 384u32.wrapping_add(16u32.wrapping_mul(v251));
											v255 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v256 = 8u32.wrapping_mul(v255);
											v258 = add_r(splat(v253 as u32), mul_r(splat(v256 as u32), v217));
											(v267, v268) = (v247, 0u32);
											'l30: loop {
												'b41: {
													v269 = any(&v267);
													if v269 {
														v274 = add_r(v178, splat(8u32 as u32));
														v277 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v267, v274), 1);
														v278 = i50c276257e92f9f4(cx, fp.wrapping_add(35328), v267, v132, v178);
														v279 = v278;
														v280 = bic_r(v267, v279);
														v284 = clt_r(splat(v268 as u32), sub_r(v277, bsl_r(v280, splat(0u32 as u32), splat(1u32 as u32))));
														v285 = and_r(v267, v284);
														v286 = any(&v285);
														if v286 {
															v289 = 8u32.wrapping_mul(v268);
															v290 = add_r(v258, splat(v289 as u32));
															v292 = add64(splat64(v147 as u64), cat_w(v290, R([vdupq_n_u32(0); 2])));
															v293 = (fp as u64).wrapping_add(34304);
															core::ptr::copy((v77 as u64) as *const u8, (v293 as u64) as *mut u8, 176);
															v295 = (fp as u64).wrapping_add(40960);
															core::ptr::copy((v191 as u64) as *const u8, (v295 as u64) as *mut u8, 56);
															v297 = (fp as u64).wrapping_add(43776);
															v298 = (fp as u64).wrapping_add(81408);
															i32ac44ef0875a4aa(cx, fp.wrapping_add(53760), v285, v293, v132, v135, v138, v141, v295, v144, v297.wrapping_sub(v298));
															v301 = fla((fp as u64).wrapping_add(43776), 296);
															v302 = (l64(v301)[first(&v285) & 7] as u64);
															core::ptr::copy((v302 as u64) as *const u8, (v297 as u64) as *mut u8, 296);
															v308 = i50659ddda3f6bcc1(cx, fp.wrapping_add(53760), v285, v297, v118, add_r(v178, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v268))) as u32)));
															{ let i = words2(v290); stj_u64(v285, v308, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v310 = bic_r(v285, v161);
															v311 = any(&v310);
															if v311 {
																v314 = v268.wrapping_add(1u32);
																(v267, v268) = (v310, v314);
																continue 'l30;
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
												v271 = bic_r(v247, v161);
												v272 = orr_r(v219, v271);
												(v261, v262) = (v272, v250);
												break 'b31;
											}
										} else {
											(v261, v262) = (v219, v218);
											break 'b31;
										}
									}
									'b42: {
										v263 = bic_r(v216, v261);
										v264 = bic_r(v263, v161);
										v265 = any(&v264);
										if v265 {
											v318 = ia91bcaf865a83205(cx, fp.wrapping_add(34304), v264, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211, sub_r(v244, splat(1u32 as u32)), v166, v168);
											v319 = v318;
											v320 = and_r(v264, v319);
											v321 = orr_r(v261, v320);
											v322 = bic_r(v264, v321);
											v323 = bic_r(v322, v161);
											v326 = bsl_r(v323, and_r(add_r(v217, splat(1u32 as u32)), splat(v181 as u32)), v217);
											(v329, v330) = (v321, v326);
											break 'b42;
										} else {
											(v329, v330) = (v261, v217);
											break 'b42;
										}
									}
									v331 = bic_r(v216, v329);
									v332 = bic_r(v331, v161);
									v333 = any(&v332);
									if v333 {
										v335 = v220.wrapping_add(1u32);
										if v333 {
											if ((v335 <= v181)) {
												(v216, v217, v218, v219, v220) = (v332, v330, v262, v329, v335);
												continue 'l17;
											} else {
												(v231, v232) = (v330, v262);
												break 'b16;
											}
										} else {
											(v231, v232) = (v330, v262);
											break 'b16;
										}
									} else {
										(v231, v232) = (v330, v262);
										break 'b16;
									}
								}
							} else {
								(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v163 {
						'b25: {
							v343 = fla((fp as u64).wrapping_add(27648), 24);
							v344 = if6e45e584afa5ca3(cx, fp.wrapping_add(34304), v162, splat64(v132 as u64), splat64(v141 as u64), splat64(v144 as u64), v118, v166, v168, v343);
							v345 = v344;
							v346 = and_r(v162, v345);
							v347 = any(&v346);
							if v347 {
								idb95df5c81f8686f(cx, fp.wrapping_add(34304), v346, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), splat64(v147 as u64), v118, v178, v343, v166, v168);
								break 'b25;
							} else {
								break 'b25;
							}
						}
						'b32: {
							v353 = i50c276257e92f9f4(cx, fp.wrapping_add(34304), v162, v132, v178);
							v354 = v353;
							v355 = and_r(v162, v354);
							v356 = bic_r(v162, v354);
							v357 = any(&v355);
							if v357 {
								v362 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32))));
								v363 = sx64(v208);
								v364 = add_r(v178, splat(8u32 as u32));
								v367 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v355, v364), 1);
								v368 = i50c276257e92f9f4(cx, fp.wrapping_add(35328), v355, v132, v178);
								v369 = v368;
								v370 = bic_r(v355, v369);
								v372 = sub_r(v367, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32)));
								v373 = (fp as u64).wrapping_add(34304);
								core::ptr::copy((v77 as u64) as *const u8, (v373 as u64) as *mut u8, 176);
								v375 = (fp as u64).wrapping_add(40960);
								core::ptr::copy((v191 as u64) as *const u8, (v375 as u64) as *mut u8, 56);
								v377 = (fp as u64).wrapping_add(43776);
								v378 = (fp as u64).wrapping_add(81408);
								i32ac44ef0875a4aa(cx, fp.wrapping_add(53760), v355, v373, v132, v135, v138, v141, v375, v144, v377.wrapping_sub(v378));
								v381 = fla((fp as u64).wrapping_add(43776), 296);
								v382 = (l64(v381)[first(&v355) & 7] as u64);
								core::ptr::copy((v382 as u64) as *const u8, (v377 as u64) as *mut u8, 296);
								v388 = i50659ddda3f6bcc1(cx, fp.wrapping_add(53760), v355, v377, v118, add_r(v178, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v372)))));
								if59751c74ea8ceab(cx, fp.wrapping_add(34304), v355, v147, v362, mul64(v363, v388));
								v393 = v232;
								break 'b32;
							} else {
								v393 = splat(if v66 { u32::MAX } else { 0 });
								break 'b32;
							}
						}
						'b45: {
							v394 = any(&v356);
							if v394 {
								'b50: {
									v396 = v210;
									v397 = bic_r(v356, v396);
									v398 = any(&v397);
									if v398 {
										v407 = id6147b2fc718d4f0(cx, fp.wrapping_add(34304), v397, v132, v178);
										v408 = bsl_r(v397, v407, v210);
										v411 = v408;
										break 'b50;
									} else {
										v411 = v210;
										break 'b50;
									}
								}
								'b59: {
									v412 = v411;
									v413 = and_r(v356, v412);
									v414 = bic_r(v356, v412);
									v415 = any(&v413);
									if v415 {
										v417 = v147.wrapping_add(384u64);
										v420 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32)));
										v422 = add64(splat64(v417 as u64), cat_w(v420, R([vdupq_n_u32(0); 2])));
										{ let mut b = bits(&v413); if b != 0 { let _ix = words2(v420); let _ab: u64 = 0u64.wrapping_add((v417 as u64)); let xs = words2(v208);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										v425 = bsl_r(v413, v232, v393);
										v428 = v425;
										break 'b59;
									} else {
										v428 = v393;
										break 'b59;
									}
								}
								v429 = any(&v414);
								if v429 {
									'b64: {
										v431 = and_r(v211, splat(2147483647u32 as u32));
										v433 = add_r(splat(v168.wrapping_mul(8u32) as u32), v431);
										v435 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v438 = add_r(add_r(splat(v435 as u32), mul_r(splat(128u32 as u32), v433)), splat(8u32 as u32));
										v441 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v414, v438), 1);
										v442 = cne_r(v441, splat(0u32 as u32));
										v443 = v442;
										v444 = and_r(v414, v443);
										v445 = any(&v444);
										if v445 {
											v448 = v147.wrapping_add(384u64);
											v451 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(2u32 as u32)));
											v453 = add64(splat64(v448 as u64), cat_w(v451, R([vdupq_n_u32(0); 2])));
											v454 = iecb7438960906a12(cx, fp.wrapping_add(34304), v444, v77, v132, v141, v191, v144, v118);
											{ let mut b = bits(&v444); if b != 0 { let _ix = words2(v451); let _ab: u64 = 0u64.wrapping_add((v448 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v454))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b64;
										} else {
											break 'b64;
										}
									}
									v461 = ceq_r(v232, R([vdupq_n_u32(0); 2]));
									v462 = and_r(v414, v461);
									v463 = bic_r(v414, v461);
									v464 = bsl_r(v462, splat(if false { u32::MAX } else { 0 }), v428);
									v465 = any(&v463);
									if v465 {
										'b71: {
											v469 = and_r(v442, splat(if ((v199 != 0u32)) { u32::MAX } else { 0 }));
											v470 = and_r(v463, v469);
											v471 = bic_r(v463, v469);
											v472 = any(&v470);
											if v472 {
												v475 = fla((fp as u64).wrapping_add(29184), 128);
												v476 = i65694cb19057f840(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), v118, v178, v475);
												v477 = i5f00419fe48d3ae1(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v141 as u64), splat64(v191 as u64), v431, v475, v476);
												v479 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v480 = and_r(v470, v479);
												v481 = bic_r(v470, v479);
												v482 = ceq_r(v477, splat(0u32 as u32));
												v483 = bsl_r(v480, v482, v464);
												v484 = any(&v481);
												if v484 {
													'b78: {
														v490 = v482;
														v491 = and_r(v481, v490);
														v492 = bic_r(v481, v490);
														v493 = any(&v491);
														if v493 {
															'b81: {
																v496 = ceq_r(v169, splat(4294967295u32 as u32));
																v497 = v496;
																v498 = bic_r(v491, v497);
																v499 = any(&v498);
																if v499 {
																	v505 = (fp as u64).wrapping_add(34304);
																	core::ptr::copy((v77 as u64) as *const u8, (v505 as u64) as *mut u8, 176);
																	v510 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
																	v513 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v498, v510), 1);
																	v514 = i90740f5d083dedc3(cx, fp.wrapping_add(41984), v498, v505, v147, v231, v476, v513);
																	v516 = bsl_r(v498, ceq_r(v514, splat(4294967295u32 as u32)), v496);
																	v519 = v516;
																	break 'b81;
																} else {
																	v519 = v496;
																	break 'b81;
																}
															}
															v520 = bsl_r(v491, v519, v483);
															v502 = v520;
															break 'b78;
														} else {
															v502 = v483;
															break 'b78;
														}
													}
													v503 = any(&v492);
													if v503 {
														'b87: {
															v523 = ceq_r(and_r(v477, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v524 = v523;
															v525 = and_r(v492, v524);
															v526 = any(&v525);
															if v526 {
																v529 = (fp as u64).wrapping_add(34304);
																core::ptr::copy((v77 as u64) as *const u8, (v529 as u64) as *mut u8, 176);
																v531 = (fp as u64).wrapping_add(39936);
																core::ptr::copy((v191 as u64) as *const u8, (v531 as u64) as *mut u8, 56);
																v533 = (((v531 as u64)) as *const u64).read_unaligned();
																v534 = (fp as u64).wrapping_add(39968);
																v535 = (((v534 as u64)) as *const u32).read_unaligned();
																v536 = add_r(splat(v535 as u32), v431);
																v540 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v533 as u64))) as *const u32, v536.0[r], v525.0[r]); r += 1; } R(_o) };
																v541 = ie57194e366189d18(cx, fp.wrapping_add(42496), v525, v529, v540);
																v543 = sub_r(and_r(v477, splat(268435455u32 as u32)), splat(1u32 as u32));
																v545 = lda_u64_o(add64(v541, splat64(600u64 as u64)), v525);
																v551 = lda_u32_o(add64(v541, add64(v545, mul64(splat64(4u64 as u64), cat_w(v543, R([vdupq_n_u32(0); 2]))))), v525);
																v553 = bsl_r(v525, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v551.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v523);
																v556 = v553;
																break 'b87;
															} else {
																v556 = v523;
																break 'b87;
															}
														}
														v557 = bsl_r(v492, v556, v502);
														v487 = v557;
														break 'b71;
													} else {
														v487 = v502;
														break 'b71;
													}
												} else {
													v487 = v483;
													break 'b71;
												}
											} else {
												v487 = v464;
												break 'b71;
											}
										}
										v488 = any(&v471);
										if v488 {
											'b84: {
												v559 = ceq_r(v169, splat(4294967295u32 as u32));
												v560 = v559;
												v561 = bic_r(v471, v560);
												v562 = any(&v561);
												if v562 {
													v565 = add_r(v178, splat(8u32 as u32));
													v568 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v561, v565), 1);
													v569 = (fp as u64).wrapping_add(34304);
													core::ptr::copy((v77 as u64) as *const u8, (v569 as u64) as *mut u8, 176);
													v574 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
													v577 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v561, v574), 1);
													v578 = i90740f5d083dedc3(cx, fp.wrapping_add(41984), v561, v569, v147, v231, v568, v577);
													v579 = cne_r(v578, splat(4294967295u32 as u32));
													v580 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
													v581 = and_r(v579, splat(1));
													v584 = bsl_r(v561, ceq_r(v581, and_r(v580, splat(1))), v559);
													v587 = v584;
													break 'b84;
												} else {
													v587 = v559;
													break 'b84;
												}
											}
											v588 = bsl_r(v471, v587, v487);
											v401 = v588;
											break 'b45;
										} else {
											v401 = v487;
											break 'b45;
										}
									} else {
										v401 = v464;
										break 'b45;
									}
								} else {
									v401 = v428;
									break 'b45;
								}
							} else {
								v401 = v393;
								break 'b45;
							}
						}
						v403 = ceq_r(v401, R([vdupq_n_u32(0); 2]));
						v404 = and_r(v162, v403);
						v405 = any(&v404);
						if v405 {
							v590 = (((v148 as u64)) as *const u32).read_unaligned();
							v594 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v590 as u32), v118), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v594, 1, v404, splat(1879048191u32 as u32));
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
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c5e9a09f27d836d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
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

/// `wv_dvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c617c1019d2d303(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: u32;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	'b5: {
		v1 = k;
		v18 = and_r(a5, splat(255u32 as u32));
		v20 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v22 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v24 = ceq_r(v20, splat(255u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = ceq_r(v20, splat(253u32 as u32));
				v31 = and_r(v26, v30);
				v32 = any(&v31);
				if v32 {
					v38 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v39 = add_r(splat(4u32 as u32), v18);
					v41 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v45 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v41 as u32), a4), v39)));
					v48 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v31, v45), 1);
					v50 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v48));
					v53 = ldg_u64_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v31, v50), 1);
					v55 = bsl_w(v31, v53, a2);
					v56 = orr_r(v25, v31);
					(v59, v60) = (v56, v55);
					break 'b6;
				} else {
					(v59, v60) = (v25, a2);
					break 'b6;
				}
			}
			v61 = bic_r(v26, v59);
			v62 = any(&v61);
			if v62 {
				'b11: {
					v65 = ceq_r(v20, splat(252u32 as u32));
					v66 = and_r(v61, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(splat(4u32 as u32), v18);
						v72 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v76 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v72 as u32), a4), v70)));
						v79 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v66, v76), 1);
						v81 = bsl_w(v66, cat_w(v79, R([vdupq_n_u32(0); 2])), v60);
						v82 = orr_r(v59, v66);
						(v85, v86) = (v82, v81);
						break 'b11;
					} else {
						(v85, v86) = (v59, v60);
						break 'b11;
					}
				}
				v87 = bic_r(v61, v85);
				v88 = any(&v87);
				if v88 {
					'b16: {
						v90 = ceq_r(v20, splat(6u32 as u32));
						v93 = orr_r(v90, ceq_r(v18, splat(255u32 as u32)));
						v94 = bic_r(v87, v93);
						v95 = any(&v94);
						if v95 {
							v98 = add_r(splat(4u32 as u32), v18);
							v100 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v104 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v100 as u32), a4), v98)));
							v107 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v94, v104), 1);
							v108 = bsl_r(v94, v107, splat(0u32 as u32));
							v111 = v108;
							break 'b16;
						} else {
							v111 = splat(0u32 as u32);
							break 'b16;
						}
					}
					v112 = i4f9a19bd907ed7a8(cx, fp.wrapping_add(3072), v87, a0, a1, a2, v20, v111, v22);
					v113 = bsl_w(v87, v112, v86);
					v35 = v113;
					break 'b5;
				} else {
					v35 = v86;
					break 'b5;
				}
			} else {
				v35 = v60;
				break 'b5;
			}
		} else {
			v35 = a2;
			break 'b5;
		}
	}
	return v35;
}

/// `enc_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4cd228033115ee3e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<2>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `part_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4ce30474b03edc08(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v16);
			v27 = id21c91c52331dd0a(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4cf396d57174df9c(cx: Cx) {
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
	i97df9d6690177a96(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d03cb76dff8a321(cx: Cx) {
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
	i9c0fa57295c4f836(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d3e6ac45cb4a60f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i4ef037ece3743789(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}


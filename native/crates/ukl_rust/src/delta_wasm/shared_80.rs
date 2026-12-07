//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff9ecccbd9de7962(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v59: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v121: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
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
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v257: u32;
	let mut v259: u32;
	let mut v261: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v297: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v386: R<2>;
	let mut v308: R<4>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v415: R<2>;
	let mut v419: R<2>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v439: R<2>;
	let mut v440: u32;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v318: R<2>;
	let mut v441: bool;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v598: u32;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v322: bool;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v486: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v362: u32;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v516: R<2>;
	let mut v517: u32;
	let mut v510: R<2>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v461: u32;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v518: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v629: u64;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v648: R<2>;
	let mut v654: R<2>;
	let mut v660: R<2>;
	let mut v666: R<2>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v674: R<2>;
	let mut v342: u32;
	let mut v347: i32;
	let mut v469: R<4>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v476: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v557: R<2>;
	let mut v558: u32;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v686: R<4>;
	let mut v687: R<2>;
	let mut v690: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v348: u32;
	let mut v350: R<4>;
	let mut v355: R<4>;
	let mut v356: i32;
	let mut v360: R<2>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v523: u32;
	let mut v525: R<4>;
	let mut v530: R<4>;
	let mut v531: i32;
	let mut v535: R<2>;
	let mut v559: bool;
	let mut v555: R<2>;
	let mut v695: R<2>;
	let mut v697: R<4>;
	let mut v702: R<2>;
	let mut v708: R<2>;
	let mut v725: R<2>;
	let mut v729: R<2>;
	let mut v730: R<4>;
	let mut v733: R<2>;
	let mut v734: u32;
	let mut v550: u32;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v713: u32;
	let mut v714: u64;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v735: bool;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v561: R<2>;
	let mut v562: R<4>;
	let mut v565: R<4>;
	let mut v723: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v587: u32;
	let mut v747: R<4>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v753: u32;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v768: R<2>;
	let mut v770: R<4>;
	let mut v775: R<4>;
	let mut v776: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v782: u32;
	let mut v783: u64;
	let mut v784: R<4>;
	let mut v785: u64;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v808: u32;
	let mut v809: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v813: u32;
	v16 = k;
	v59 = 0u32;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(33280), v16);
	v84 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = ic2c17aa8155b9af3(cx, fp.wrapping_add(33280), v16, a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = ib9bd12cf59c960a7(cx, fp.wrapping_add(33280), v16, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v108 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v109 = (v108 != 0u32);
			if v109 {
				v116 = v109;
				break 'b5;
			} else {
				v113 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v114 = (v113 != 0u32);
				v116 = v114;
				break 'b5;
			}
		}
		if v116 {
			return ;
		} else {
			v121 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(8u32) as u32), a28);
			v126 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v121, splat(v126 as u32));
			v129 = and_r(v16, v128);
			v130 = bic_r(v16, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (((v95.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v135 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v134);
				v137 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v137);
				v140 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v141 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v140);
				v143 = (((v95.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v144 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v143);
				v146 = (((v95.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v147 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v146);
				v149 = (((v95.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v150 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v130, v81, v149);
				v151 = v147.wrapping_add(324u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v121), splat(3u32 as u32))));
				v159 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v130, v156), 1);
				v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v163 = and_r(v130, v162);
				v164 = orr_r(v129, v163);
				v165 = bic_r(v130, v164);
				v166 = any(&v165);
				if v166 {
					v169 = (((v98 as u64)) as *const u32).read_unaligned();
					v171 = (((v98.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i00a5e79ac4ebf4c5(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169);
					v173 = i65a40e9ca8538aaf(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169, v171);
					v174 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v174, cne_r(v173, splat(4294967294u32 as u32)));
					v178 = and_r(v176, cne_r(v173, splat(4294967293u32 as u32)));
					v182 = ceq_r(and_r(v178, cne_r(v173, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v183 = and_r(v165, v182);
					v184 = orr_r(v164, v183);
					v185 = bic_r(v165, v184);
					v186 = any(&v185);
					if v186 {
						'b18: {
							v189 = (((v151 as u64)) as *const u32).read_unaligned();
							v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v189 as u32), v121), splat(0u32 as u32))));
							v196 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v185, v193), 1);
							v197 = i7ee742356a8b8fcc(cx, fp.wrapping_add(33280), v185, v135, v196, v169);
							v198 = and_r(v159, splat(268435455u32 as u32));
							v199 = add_r(v197, splat(8u32 as u32));
							v202 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v185, v199), 1);
							v203 = (fp as u64).wrapping_add(23552);
							v204 = v95.wrapping_add(56u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v185, v81, v205);
							v207 = v95.wrapping_add(60u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v185, v81, v208);
							v211 = (((v95.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v212 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v185, v81, v211);
							v213 = (fp as u64).wrapping_add(25344);
							ib4e65cb38e3db20f(cx, fp.wrapping_add(33280), v185, v95, v206, v209, 5u32, v171, 2u32, v212);
							v215 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 56);
							core::ptr::copy((v213 as u64) as *const u8, (v203 as u64) as *mut u8, 56);
							v219 = (((v213.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v171.wrapping_mul(8u32) as u32), v173);
							v223 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v185, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = i00460b39f740df5a(cx, fp.wrapping_add(33280), v185, v135, v197);
							v232 = v231;
							v233 = and_r(v185, v232);
							v234 = any(&v233);
							if v234 {
								v237 = if563f309e8505bf5(cx, fp.wrapping_add(33280), v233, v81, v135, v138, v141, v144, v203, v147, v150, v121, v169, v171);
								v238 = sub_r(v202, splat(1u32 as u32));
								v239 = ceq_r(v237, splat(4294967295u32 as u32));
								v241 = orr_r(v239, ceq_r(v198, splat(268435455u32 as u32)));
								v244 = orr_r(v241, ceq_r(v198, splat(268435454u32 as u32)));
								v245 = and_r(v233, v244);
								v246 = orr_r(v184, v245);
								v247 = bic_r(v233, v246);
								v248 = any(&v247);
								if v248 {
									'b24: {
										v257 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v259 = 384u32.wrapping_add(16u32.wrapping_mul(v257));
										v261 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v262 = 8u32.wrapping_mul(v261);
										v264 = add_r(splat(v259 as u32), mul_r(splat(v262 as u32), v237));
										v266 = add_r(v264, mul_r(splat(8u32 as u32), v238));
										v269 = ldg_u64_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v266), 1);
										v270 = mul_r(splat(4u32 as u32), v237);
										v273 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(1u32 as u32))));
										v276 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v273), 1);
										v277 = cat_w(v276, R([vdupq_n_u32(0); 2]));
										v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(2u32 as u32))));
										v283 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v280), 1);
										v288 = add64(v269, orr_r(v277, shl64(cat_w(v283, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
										v289 = add_r(splat(5u32 as u32), v173);
										v293 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v247, v289), 4);
										v294 = i874e2f824ac30ba5(cx, fp.wrapping_add(33280), v247, v81, v293);
										if v248 {
											(v297, v298) = (0u32, v198);
											'l23: loop {
												'b32: {
													v299 = (v297 == 0u32);
													if v299 {
														v308 = v269;
														break 'b32;
													} else {
														v308 = v288;
														break 'b32;
													}
												}
												'b44: {
													v310 = eq64(v308, splat64((0i64 as i64) as u64));
													v311 = and_r(v247, v310);
													v312 = bic_r(v247, v311);
													v313 = bic_r(v312, v246);
													v314 = any(&v313);
													if v314 {
														(v320, v321) = (v313, 0u32);
														'l43: loop {
															'b63: {
																v322 = any(&v320);
																if v322 {
																	v327 = clt_r(splat(v321 as u32), v238);
																	v328 = and_r(v320, v327);
																	v329 = any(&v328);
																	if v329 {
																		v332 = 8u32.wrapping_mul(v321);
																		v333 = add_r(v264, splat(v332 as u32));
																		v336 = ld_u64((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v328, v333), 1);
																		i113db805c5cf9535(cx, fp.wrapping_add(33280), v328, v294, v298, splat(v321 as u32), v336);
																		v338 = bic_r(v328, v246);
																		v339 = any(&v338);
																		if v339 {
																			v342 = v321.wrapping_add(1u32);
																			(v320, v321) = (v338, v342);
																			continue 'l43;
																		} else {
																			break 'b63;
																		}
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															'b88: {
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v313, v294, v298, v238, v308);
																if v299 {
																	v347 = (-1i64 as i32);
																	break 'b88;
																} else {
																	v347 = (1i64 as i32);
																	break 'b88;
																}
															}
															v348 = (v347 as u32);
															v350 = lda_u64(add64(v294, splat64(600u64 as u64)), v313);
															v355 = add64(v294, add64(v350, cat_w(mul_r(splat(4u32 as u32), v298), R([vdupq_n_u32(0); 2]))));
															v356 = (v348 as i32);
															sta_u32(v355, v313, splat(v356 as u32));
															i924080ec9cc6f5c0(cx, fp.wrapping_add(34816), v313, v294, v298, splat(v356 as u32));
															v360 = bsl_r(v313, add_r(v298, splat(1u32 as u32)), v298);
															v318 = v360;
															break 'b44;
														}
													} else {
														v318 = v298;
														break 'b44;
													}
												}
												if v248 {
													v362 = v297.wrapping_add(1u32);
													if v248 {
														if ((v362 < 2u32)) {
															(v297, v298) = (v362, v318);
															continue 'l23;
														} else {
															v301 = v318;
															break 'b24;
														}
													} else {
														v301 = v318;
														break 'b24;
													}
												} else {
													v301 = v318;
													break 'b24;
												}
											}
										} else {
											v301 = v198;
											break 'b24;
										}
									}
									v302 = orr_r(v246, v247);
									(v251, v252) = (v302, v301);
									break 'b18;
								} else {
									(v251, v252) = (v246, v198);
									break 'b18;
								}
							} else {
								(v251, v252) = (v184, v198);
								break 'b18;
							}
						}
						v253 = bic_r(v185, v251);
						v254 = any(&v253);
						if v254 {
							'b31: {
								v370 = i140a2c3371caa86a(cx, fp.wrapping_add(33280), v253, v135, v144, v147, v121, v169);
								v372 = cne_r(v370, splat(4294967295u32 as u32));
								v373 = and_r(v253, v372);
								v374 = any(&v373);
								if v374 {
									v377 = ibde55cf10971aba1(cx, fp.wrapping_add(33280), v373, splat64(v81 as u64), v135, splat64(v138 as u64), v141, v144, v203, v147, v150, v121, v169, v171);
									v379 = ceq_r(v377, splat(4294967295u32 as u32));
									v380 = and_r(v373, v379);
									v381 = orr_r(v251, v380);
									v382 = bic_r(v373, v381);
									v383 = any(&v382);
									if v383 {
										'b40: {
											v390 = mul_r(splat(4u32 as u32), v377);
											v393 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(2u32 as u32))));
											v396 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v393), 1);
											v397 = cat_w(v396, R([vdupq_n_u32(0); 2]));
											v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(1u32 as u32))));
											v403 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v400), 1);
											v406 = add64(v397, sx64(v403));
											v407 = cne_r(v252, splat(268435455u32 as u32));
											v410 = and_r(v407, cne_r(v252, splat(268435454u32 as u32)));
											v411 = and_r(v382, v410);
											v412 = any(&v411);
											if v412 {
												v415 = add_r(splat(5u32 as u32), v173);
												v419 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v411, v415), 4);
												v420 = i874e2f824ac30ba5(cx, fp.wrapping_add(33280), v411, v81, v419);
												v421 = v420;
												(v439, v440) = (v411, 0u32);
												'l39: loop {
													'b57: {
														v441 = any(&v439);
														if v441 {
															v449 = clt_r(splat(v440 as u32), v202);
															v450 = and_r(v439, v449);
															v451 = any(&v450);
															if v451 {
																v454 = v421;
																v455 = i9a02fa5b4847a80c(cx, fp.wrapping_add(33280), v450, v81, v135, v138, v141, v144, v203, v147, v121, v197, v440);
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v450, v454, v252, splat(v440 as u32), v455);
																v457 = bic_r(v450, v381);
																v458 = any(&v457);
																if v458 {
																	v461 = v440.wrapping_add(1u32);
																	(v439, v440) = (v457, v461);
																	continue 'l39;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													'b80: {
														v443 = bic_r(v411, v381);
														v444 = v230;
														v445 = and_r(v443, v444);
														v446 = any(&v445);
														if v446 {
															v464 = v421;
															v465 = ie03c2fd8429c2b07(cx, fp.wrapping_add(33280), v445, v81, v135, v144, v203, v147, v121);
															i113db805c5cf9535(cx, fp.wrapping_add(33280), v445, v464, v252, v202, v465);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v469 = v421;
													v471 = eq64(v397, splat64((0i64 as i64) as u64));
													v472 = bic_r(v443, v471);
													v474 = bsl_r(v472, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v476 = lda_u64_o(add64(v469, splat64(600u64 as u64)), v443);
													v481 = add64(v469, add64(v476, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 2]))));
													v482 = v474;
													sta_u32_o(v481, v443, v482);
													i924080ec9cc6f5c0(cx, fp.wrapping_add(34816), v443, v469, v252, v482);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v426 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(3u32 as u32))));
										v429 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v426), 1);
										v430 = eq64(v397, v406);
										v433 = orr_r(v430, ceq_r(v429, splat(268435455u32 as u32)));
										v434 = and_r(v382, v433);
										v435 = orr_r(v381, v434);
										v436 = bic_r(v382, v435);
										v437 = any(&v436);
										if v437 {
											'b71: {
												v486 = i140a2c3371caa86a(cx, fp.wrapping_add(35328), v436, v135, v144, v147, v121, v169);
												v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v486), splat(4u32 as u32))));
												v493 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v436, v490), 1);
												v495 = add_r(splat(5u32 as u32), and_r(v493, splat(7)));
												v499 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v436, v495), 4);
												v500 = i874e2f824ac30ba5(cx, fp.wrapping_add(33280), v436, v81, v499);
												v501 = v500;
												v503 = lt64s(splat64((0i64 as i64) as u64), v397);
												v504 = and_r(v436, v503);
												v505 = any(&v504);
												if v505 {
													(v516, v517) = (v504, 0u32);
													'l70: loop {
														'b91: {
															v518 = any(&v516);
															if v518 {
																v538 = clt_r(splat(v517 as u32), v202);
																v539 = and_r(v516, v538);
																v540 = any(&v539);
																if v540 {
																	v543 = v501;
																	v544 = i9a02fa5b4847a80c(cx, fp.wrapping_add(33280), v539, v81, v135, v138, v141, v144, v203, v147, v121, v197, v517);
																	i113db805c5cf9535(cx, fp.wrapping_add(33280), v539, v543, v429, splat(v517 as u32), v544);
																	v546 = bic_r(v539, v435);
																	v547 = any(&v546);
																	if v547 {
																		v550 = v517.wrapping_add(1u32);
																		(v516, v517) = (v546, v550);
																		continue 'l70;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
														v520 = bic_r(v504, v435);
														v521 = v501;
														i113db805c5cf9535(cx, fp.wrapping_add(33280), v520, v521, v429, v202, v397);
														v523 = ((-1i64 as i32) as u32);
														v525 = lda_u64_o(add64(v521, splat64(600u64 as u64)), v520);
														v530 = add64(v521, add64(v525, cat_w(mul_r(splat(4u32 as u32), v429), R([vdupq_n_u32(0); 2]))));
														v531 = (v523 as i32);
														sta_u32_o(v530, v520, splat(v531 as u32));
														i924080ec9cc6f5c0(cx, fp.wrapping_add(34816), v520, v521, v429, splat(v531 as u32));
														v535 = bsl_r(v520, add_r(v429, splat(1u32 as u32)), v429);
														v510 = v535;
														break 'b71;
													}
												} else {
													v510 = v429;
													break 'b71;
												}
											}
											'b93: {
												v512 = lt64s(splat64((0i64 as i64) as u64), v406);
												v513 = and_r(v436, v512);
												v514 = any(&v513);
												if v514 {
													(v557, v558) = (v513, 0u32);
													'l92: loop {
														'b106: {
															v559 = any(&v557);
															if v559 {
																v575 = clt_r(splat(v558 as u32), v202);
																v576 = and_r(v557, v575);
																v577 = any(&v576);
																if v577 {
																	v580 = v501;
																	v581 = i9a02fa5b4847a80c(cx, fp.wrapping_add(33280), v576, v81, v135, v138, v141, v144, v203, v147, v121, v197, v558);
																	i113db805c5cf9535(cx, fp.wrapping_add(33280), v576, v580, v510, splat(v558 as u32), v581);
																	v583 = bic_r(v576, v435);
																	v584 = any(&v583);
																	if v584 {
																		v587 = v558.wrapping_add(1u32);
																		(v557, v558) = (v583, v587);
																		continue 'l92;
																	} else {
																		break 'b106;
																	}
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v561 = bic_r(v513, v435);
														v562 = v501;
														i113db805c5cf9535(cx, fp.wrapping_add(33280), v561, v562, v510, v202, v406);
														v565 = lda_u64_o(add64(v562, splat64(600u64 as u64)), v561);
														sta_u32_o(add64(v562, add64(v565, cat_w(mul_r(splat(4u32 as u32), v510), R([vdupq_n_u32(0); 2])))), v561, splat((1i64 as i32) as u32));
														i924080ec9cc6f5c0(cx, fp.wrapping_add(34816), v561, v562, v510, splat((1i64 as i32) as u32));
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v555 = orr_r(v435, v436);
											v386 = v555;
											break 'b31;
										} else {
											v386 = v435;
											break 'b31;
										}
									} else {
										v386 = v381;
										break 'b31;
									}
								} else {
									v386 = v251;
									break 'b31;
								}
							}
							v387 = bic_r(v253, v386);
							v388 = any(&v387);
							if v388 {
								v591 = ceq_r(v252, splat(268435455u32 as u32));
								v592 = and_r(v387, v591);
								v593 = orr_r(v386, v592);
								v594 = bic_r(v387, v593);
								v595 = any(&v594);
								if v595 {
									'b60: {
										v598 = (((v151 as u64)) as *const u32).read_unaligned();
										v602 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v598 as u32), v121), splat(2u32 as u32))));
										v605 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v594, v602), 1);
										v607 = v605;
										v608 = i2dc3b667661200bf(cx, fp.wrapping_add(33280), v594, splat64(v135 as u64), v144, v147, v121, v169, v171);
										v609 = i5be02c06f4d87c49(cx, fp.wrapping_add(33280), v594, splat64(v81 as u64), v135, v138, v141, v144, v203, v147, v150, v121, v197, v608, v169, v171);
										v611 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
										v612 = v611;
										v613 = and_r(v594, v612);
										v614 = any(&v613);
										if v614 {
											v617 = fla((fp as u64).wrapping_add(28160), 128);
											v618 = i15225263e3d2c854(cx, fp.wrapping_add(33280), v613, splat64(v81 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v147 as u64), v121, v197, v617);
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v621 = v607;
										v623 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v621.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v624 = and_r(v594, v623);
										v625 = any(&v624);
										if v625 {
											'b94: {
												v627 = (((v204 as u64)) as *const u32).read_unaligned();
												v628 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v624, v81, v627);
												v629 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v81 as u64) as *const u8, (v629 as u64) as *mut u8, 176);
												v631 = mul_r(splat(8u32 as u32), v172);
												v634 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(2u32 as u32))));
												v636 = add64(splat64(v144 as u64), cat_w(v634, R([vdupq_n_u32(0); 2])));
												v637 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v624, v634), 1);
												v638 = i065a62550934bf2f(cx, fp.wrapping_add(40960), v624, v629, v150, v609, v202, v637);
												v639 = mul_r(splat(8u32 as u32), v252);
												v642 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v642, 1, v624, v172);
												v648 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v648, 1, v624, v638);
												v654 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v654, 1, v624, splat(0u32 as u32));
												v660 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v660, 1, v624, splat(268435455u32 as u32));
												v666 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(4u32 as u32))));
												v668 = add64(splat64(v628 as u64), cat_w(v666, R([vdupq_n_u32(0); 2])));
												v669 = and_r(v624, v612);
												v670 = bic_r(v624, v612);
												v671 = any(&v669);
												if v671 {
													v678 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v634), 1);
													v681 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(1u32 as u32))));
													v684 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v681), 1);
													v686 = ia4308b50906eeef5(cx, fp.wrapping_add(33280), v669, v81, v678, v638, sub_r(v684, splat(1u32 as u32)));
													v687 = lo::<2, 4>(v686);
													v690 = v687;
													break 'b94;
												} else {
													v690 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v666, 1, v624, bsl_r(v670, splat(0u32 as u32), v690));
												v695 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(5u32 as u32))));
												v697 = add64(splat64(v628 as u64), cat_w(v695, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v695, 1, v624, bsl_r(v670, splat(0u32 as u32), splat(1u32 as u32)));
												v702 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v702, 1, v624, splat(0u32 as u32));
												v708 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v708, 1, v624, splat(0u32 as u32));
												if v671 {
													v713 = (((v207 as u64)) as *const u32).read_unaligned();
													v714 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v669, v81, v713);
													v715 = fla((fp as u64).wrapping_add(28160), 128);
													v717 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
													i4ef4a5737c05119a(cx, fp.wrapping_add(33280), v669, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v714 as u64), v173, v715, v202, splat(if false { u32::MAX } else { 0 }), orr_r(v717, add_r(v252, splat(1u32 as u32))));
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v723 = orr_r(v593, v624);
											v674 = v723;
											break 'b87;
										} else {
											v674 = v593;
											break 'b87;
										}
									}
									v675 = bic_r(v594, v674);
									v676 = any(&v675);
									if v676 {
										v725 = add_r(splat(5u32 as u32), v173);
										v729 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v675, v725), 4);
										v730 = i874e2f824ac30ba5(cx, fp.wrapping_add(33280), v675, v81, v729);
										(v733, v734) = (v675, 0u32);
										'l103: loop {
											'b114: {
												v735 = any(&v733);
												if v735 {
													v742 = clt_r(splat(v734 as u32), v202);
													v743 = and_r(v733, v742);
													v744 = any(&v743);
													if v744 {
														v747 = i9a02fa5b4847a80c(cx, fp.wrapping_add(33280), v743, v81, v135, v138, v141, v144, v203, v147, v121, v197, v734);
														i113db805c5cf9535(cx, fp.wrapping_add(33280), v743, v730, v252, splat(v734 as u32), v747);
														v749 = bic_r(v743, v674);
														v750 = any(&v749);
														if v750 {
															v753 = v734.wrapping_add(1u32);
															(v733, v734) = (v749, v753);
															continue 'l103;
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												} else {
													break 'b114;
												}
											}
											'b119: {
												v737 = v230;
												v738 = and_r(v675, v737);
												v739 = any(&v738);
												if v739 {
													v759 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v609), splat(2u32 as u32))));
													v762 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v738, v759), 1);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v738, v730, v252, v202, cat_w(sub_r(splat(4294967295u32 as u32), v762), R([vdupq_n_u32(0); 2])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v768 = v621;
												v770 = lda_u64_o(add64(v730, splat64(600u64 as u64)), v675);
												v775 = add64(v730, add64(v770, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 2]))));
												v776 = v768;
												sta_u32_o(v775, v675, v776);
												i924080ec9cc6f5c0(cx, fp.wrapping_add(34816), v675, v730, v252, v776);
												v779 = and_r(v675, v612);
												v780 = any(&v779);
												if v780 {
													v782 = (((v207 as u64)) as *const u32).read_unaligned();
													v783 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v779, v81, v782);
													v784 = fla((fp as u64).wrapping_add(28160), 128);
													v785 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v81 as u64) as *const u8, (v785 as u64) as *mut u8, 176);
													v790 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
													v793 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v779, v790), 1);
													v794 = i065a62550934bf2f(cx, fp.wrapping_add(40960), v779, v785, v150, v609, v202, v793);
													v795 = cne_r(v794, splat(4294967295u32 as u32));
													v796 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
													i4ef4a5737c05119a(cx, fp.wrapping_add(33280), v779, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v783 as u64), v173, v784, v202, v795, orr_r(v796, add_r(v252, splat(1u32 as u32))));
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v804 = and_r(v611, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v621.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
											v805 = and_r(v675, v804);
											v806 = any(&v805);
											if v806 {
												v808 = (((v207 as u64)) as *const u32).read_unaligned();
												v809 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v805, v81, v808);
												v810 = (((v204 as u64)) as *const u32).read_unaligned();
												v811 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v805, v81, v810);
												v813 = (((v811.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												ice72ee4961729ec6(cx, fp.wrapping_add(33280), v805, splat64(v809 as u64), splat(v813 as u32), v173, v730, v252);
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

/// `ch_pv_head_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iffe40827dedc65cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: i64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v14 = add64(a2, splat64(28u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(0u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = lda_u64(a2, v18);
			v23 = lda_u64(add64(a2, splat64(8u64 as u64)), v18);
			v24 = ((-1i64 as i32) as i64);
			v25 = ib2d3cdedef2b17f3(cx, fp.wrapping_add(9728), v18, a0, v21, v23, splat64(v24 as u64), splat64(v24 as u64));
			(v28, v29) = (v18, v25);
			break 'b3;
		} else {
			(v28, v29) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v30 = bic_r(v0, v28);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = lda_u32(v14, v30);
				v35 = ceq_r(v33, splat(1u32 as u32));
				v36 = and_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v43 = lda_u32(add64(a2, splat64(32u64 as u64)), v36);
					v47 = lda_u32_o(add64(a1, cat_w(add_r(v43, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
					v48 = R(core::array::from_fn(|r| vpopcntq_u32(v47.0[r])));
					v49 = bsl_r(v36, v48, v29);
					v50 = orr_r(v28, v36);
					(v53, v54) = (v50, v49);
					break 'b9;
				} else {
					(v53, v54) = (v28, v29);
					break 'b9;
				}
			}
			v55 = bic_r(v30, v53);
			v56 = any(&v55);
			if v56 {
				v59 = lda_u32(add64(a2, splat64(32u64 as u64)), v55);
				v63 = lda_u32_o(add64(a1, cat_w(add_r(v59, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
				v65 = bsl_r(v55, add_r(v63, splat(1u32 as u32)), v54);
				v40 = v65;
				break 'b8;
			} else {
				v40 = v54;
				break 'b8;
			}
		} else {
			v40 = v29;
			break 'b8;
		}
	}
	return v40;
}


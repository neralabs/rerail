//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b05c9133729312f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v16: R<1>;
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
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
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
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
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
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v257: u32;
	let mut v259: u32;
	let mut v261: u32;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v297: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v386: R<1>;
	let mut v308: R<2>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v318: R<1>;
	let mut v441: bool;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v598: u32;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v322: bool;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v362: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v510: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v461: u32;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v518: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v629: u64;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v648: R<1>;
	let mut v654: R<1>;
	let mut v660: R<1>;
	let mut v666: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v674: R<1>;
	let mut v342: u32;
	let mut v347: i32;
	let mut v469: R<2>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v476: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v557: R<1>;
	let mut v558: u32;
	let mut v678: R<1>;
	let mut v681: R<1>;
	let mut v684: R<1>;
	let mut v686: R<2>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v348: u32;
	let mut v350: R<2>;
	let mut v355: R<2>;
	let mut v356: i32;
	let mut v360: R<1>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v523: u32;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v531: i32;
	let mut v535: R<1>;
	let mut v559: bool;
	let mut v555: R<1>;
	let mut v695: R<1>;
	let mut v697: R<2>;
	let mut v702: R<1>;
	let mut v708: R<1>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: u32;
	let mut v550: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v713: u32;
	let mut v714: u64;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v735: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v561: R<1>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v723: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v587: u32;
	let mut v747: R<2>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v753: u32;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v768: R<1>;
	let mut v770: R<2>;
	let mut v775: R<2>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v782: u32;
	let mut v783: u64;
	let mut v784: R<2>;
	let mut v785: u64;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(33280), v16);
	v84 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = if762121b01fc084b(cx, fp.wrapping_add(33280), v16, a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = id2ad57e00e046617(cx, fp.wrapping_add(33280), v16, v87);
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
			v121 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(16u32) as u32), a28);
			v126 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v121, splat(v126 as u32));
			v129 = and_r(v16, v128);
			v130 = bic_r(v16, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (((v95.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v134);
				v137 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v137);
				v140 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v140);
				v143 = (((v95.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v144 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v143);
				v146 = (((v95.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v147 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v146);
				v149 = (((v95.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v150 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v130, v81, v149);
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
					v172 = i5a5df0f91a40b973(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169);
					v173 = ic50e7f0f5249c0bf(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169, v171);
					v174 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v174, cne_r(v173, splat(4294967294u32 as u32)));
					v178 = and_r(v176, cne_r(v173, splat(4294967293u32 as u32)));
					v182 = ceq_r(and_r(v178, cne_r(v173, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v183 = and_r(v165, v182);
					v184 = orr_r(v164, v183);
					v185 = bic_r(v165, v184);
					v186 = any(&v185);
					if v186 {
						'b18: {
							v189 = (((v151 as u64)) as *const u32).read_unaligned();
							v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v189 as u32), v121), splat(0u32 as u32))));
							v196 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v185, v193), 1);
							v197 = i5bac8f01e32aaaa0(cx, fp.wrapping_add(33280), v185, v135, v196, v169);
							v198 = and_r(v159, splat(268435455u32 as u32));
							v199 = add_r(v197, splat(8u32 as u32));
							v202 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v185, v199), 1);
							v203 = (fp as u64).wrapping_add(23552);
							v204 = v95.wrapping_add(56u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v185, v81, v205);
							v207 = v95.wrapping_add(60u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v185, v81, v208);
							v211 = (((v95.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v212 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v185, v81, v211);
							v213 = (fp as u64).wrapping_add(25344);
							i22c34b18c1947f56(cx, fp.wrapping_add(33280), v185, v95, v206, v209, 5u32, v171, 2u32, v212);
							v215 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 56);
							core::ptr::copy((v213 as u64) as *const u8, (v203 as u64) as *mut u8, 56);
							v219 = (((v213.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v171.wrapping_mul(8u32) as u32), v173);
							v223 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v185, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = if17aef225a54105b(cx, fp.wrapping_add(33280), v185, v135, v197);
							v232 = v231;
							v233 = and_r(v185, v232);
							v234 = any(&v233);
							if v234 {
								v237 = i901c1bd1af2a23ad(cx, fp.wrapping_add(33280), v233, v81, v135, v138, v141, v144, v203, v147, v150, v121, v169, v171);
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
										v277 = cat_w(v276, R([vdupq_n_u32(0); 1]));
										v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(2u32 as u32))));
										v283 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v280), 1);
										v288 = add64(v269, orr_r(v277, shl64(cat_w(v283, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
										v289 = add_r(splat(5u32 as u32), v173);
										v293 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v289.0[r], v247.0[r])));
										v294 = ic40392be0397b996(cx, fp.wrapping_add(33280), v247, v81, v293);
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
																		ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v328, v294, v298, splat(v321 as u32), v336);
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
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v313, v294, v298, v238, v308);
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
															v355 = add64(v294, add64(v350, cat_w(mul_r(splat(4u32 as u32), v298), R([vdupq_n_u32(0); 1]))));
															v356 = (v348 as i32);
															sta_u32(v355, v313, splat(v356 as u32));
															id87dac3ae7fb1ff1(cx, fp.wrapping_add(34816), v313, v294, v298, splat(v356 as u32));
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
								v370 = ia1e6ee440639b656(cx, fp.wrapping_add(33280), v253, v135, v144, v147, v121, v169);
								v372 = cne_r(v370, splat(4294967295u32 as u32));
								v373 = and_r(v253, v372);
								v374 = any(&v373);
								if v374 {
									v377 = i50f5e21b43a2b920(cx, fp.wrapping_add(33280), v373, splat64(v81 as u64), v135, splat64(v138 as u64), v141, v144, v203, v147, v150, v121, v169, v171);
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
											v397 = cat_w(v396, R([vdupq_n_u32(0); 1]));
											v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v390, splat(1u32 as u32))));
											v403 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v382, v400), 1);
											v406 = add64(v397, sx64(v403));
											v407 = cne_r(v252, splat(268435455u32 as u32));
											v410 = and_r(v407, cne_r(v252, splat(268435454u32 as u32)));
											v411 = and_r(v382, v410);
											v412 = any(&v411);
											if v412 {
												v415 = add_r(splat(5u32 as u32), v173);
												v419 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v415.0[r], v411.0[r])));
												v420 = ic40392be0397b996(cx, fp.wrapping_add(33280), v411, v81, v419);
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
																v455 = i06adaab8e59f5f31(cx, fp.wrapping_add(33280), v450, v81, v135, v138, v141, v144, v203, v147, v121, v197, v440);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v450, v454, v252, splat(v440 as u32), v455);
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
															v465 = ieaa5d7d187cc90a0(cx, fp.wrapping_add(33280), v445, v81, v135, v144, v203, v147, v121);
															ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v445, v464, v252, v202, v465);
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
													v481 = add64(v469, add64(v476, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1]))));
													v482 = v474;
													sta_u32_o(v481, v443, v482);
													id87dac3ae7fb1ff1(cx, fp.wrapping_add(34816), v443, v469, v252, v482);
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
												v486 = ia1e6ee440639b656(cx, fp.wrapping_add(35328), v436, v135, v144, v147, v121, v169);
												v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v486), splat(4u32 as u32))));
												v493 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v436, v490), 1);
												v495 = add_r(splat(5u32 as u32), and_r(v493, splat(7)));
												v499 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v495.0[r], v436.0[r])));
												v500 = ic40392be0397b996(cx, fp.wrapping_add(33280), v436, v81, v499);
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
																	v544 = i06adaab8e59f5f31(cx, fp.wrapping_add(33280), v539, v81, v135, v138, v141, v144, v203, v147, v121, v197, v517);
																	ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v539, v543, v429, splat(v517 as u32), v544);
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
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v520, v521, v429, v202, v397);
														v523 = ((-1i64 as i32) as u32);
														v525 = lda_u64_o(add64(v521, splat64(600u64 as u64)), v520);
														v530 = add64(v521, add64(v525, cat_w(mul_r(splat(4u32 as u32), v429), R([vdupq_n_u32(0); 1]))));
														v531 = (v523 as i32);
														sta_u32_o(v530, v520, splat(v531 as u32));
														id87dac3ae7fb1ff1(cx, fp.wrapping_add(34816), v520, v521, v429, splat(v531 as u32));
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
																	v581 = i06adaab8e59f5f31(cx, fp.wrapping_add(33280), v576, v81, v135, v138, v141, v144, v203, v147, v121, v197, v558);
																	ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v576, v580, v510, splat(v558 as u32), v581);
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
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v561, v562, v510, v202, v406);
														v565 = lda_u64_o(add64(v562, splat64(600u64 as u64)), v561);
														sta_u32_o(add64(v562, add64(v565, cat_w(mul_r(splat(4u32 as u32), v510), R([vdupq_n_u32(0); 1])))), v561, splat((1i64 as i32) as u32));
														id87dac3ae7fb1ff1(cx, fp.wrapping_add(34816), v561, v562, v510, splat((1i64 as i32) as u32));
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
										v608 = i0ccd7787aa3fcd13(cx, fp.wrapping_add(33280), v594, splat64(v135 as u64), v144, v147, v121, v169, v171);
										v609 = ia8ff2f9d04c380af(cx, fp.wrapping_add(33280), v594, splat64(v81 as u64), v135, v138, v141, v144, v203, v147, v150, v121, v197, v608, v169, v171);
										v611 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
										v612 = v611;
										v613 = and_r(v594, v612);
										v614 = any(&v613);
										if v614 {
											v617 = fla((fp as u64).wrapping_add(28160), 128);
											v618 = i62052baa986415c2(cx, fp.wrapping_add(33280), v613, splat64(v81 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v147 as u64), v121, v197, v617);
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
												v628 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v624, v81, v627);
												v629 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v81 as u64) as *const u8, (v629 as u64) as *mut u8, 176);
												v631 = mul_r(splat(8u32 as u32), v172);
												v634 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(2u32 as u32))));
												v636 = add64(splat64(v144 as u64), cat_w(v634, R([vdupq_n_u32(0); 1])));
												v637 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v624, v634), 1);
												v638 = icc893f5e09b574e1(cx, fp.wrapping_add(40960), v624, v629, v150, v609, v202, v637);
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
												v668 = add64(splat64(v628 as u64), cat_w(v666, R([vdupq_n_u32(0); 1])));
												v669 = and_r(v624, v612);
												v670 = bic_r(v624, v612);
												v671 = any(&v669);
												if v671 {
													v678 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v634), 1);
													v681 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v631, splat(1u32 as u32))));
													v684 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v669, v681), 1);
													v686 = ib970d53ed4c37558(cx, fp.wrapping_add(33280), v669, v81, v678, v638, sub_r(v684, splat(1u32 as u32)));
													v687 = lo::<1, 2>(v686);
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
												v697 = add64(splat64(v628 as u64), cat_w(v695, R([vdupq_n_u32(0); 1])));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v695, 1, v624, bsl_r(v670, splat(0u32 as u32), splat(1u32 as u32)));
												v702 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v702, 1, v624, splat(0u32 as u32));
												v708 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v639, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v628 as u64))) as *mut u8, v708, 1, v624, splat(0u32 as u32));
												if v671 {
													v713 = (((v207 as u64)) as *const u32).read_unaligned();
													v714 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v669, v81, v713);
													v715 = fla((fp as u64).wrapping_add(28160), 128);
													v717 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
													i8714bb4abd3981c1(cx, fp.wrapping_add(33280), v669, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v714 as u64), v173, v715, v202, splat(if false { u32::MAX } else { 0 }), orr_r(v717, add_r(v252, splat(1u32 as u32))));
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
										v729 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v725.0[r], v675.0[r])));
										v730 = ic40392be0397b996(cx, fp.wrapping_add(33280), v675, v81, v729);
										(v733, v734) = (v675, 0u32);
										'l103: loop {
											'b114: {
												v735 = any(&v733);
												if v735 {
													v742 = clt_r(splat(v734 as u32), v202);
													v743 = and_r(v733, v742);
													v744 = any(&v743);
													if v744 {
														v747 = i06adaab8e59f5f31(cx, fp.wrapping_add(33280), v743, v81, v135, v138, v141, v144, v203, v147, v121, v197, v734);
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v743, v730, v252, splat(v734 as u32), v747);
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
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v738, v730, v252, v202, cat_w(sub_r(splat(4294967295u32 as u32), v762), R([vdupq_n_u32(0); 1])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v768 = v621;
												v770 = lda_u64_o(add64(v730, splat64(600u64 as u64)), v675);
												v775 = add64(v730, add64(v770, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1]))));
												v776 = v768;
												sta_u32_o(v775, v675, v776);
												id87dac3ae7fb1ff1(cx, fp.wrapping_add(34816), v675, v730, v252, v776);
												v779 = and_r(v675, v612);
												v780 = any(&v779);
												if v780 {
													v782 = (((v207 as u64)) as *const u32).read_unaligned();
													v783 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v779, v81, v782);
													v784 = fla((fp as u64).wrapping_add(28160), 128);
													v785 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v81 as u64) as *const u8, (v785 as u64) as *mut u8, 176);
													v790 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
													v793 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v779, v790), 1);
													v794 = icc893f5e09b574e1(cx, fp.wrapping_add(40960), v779, v785, v150, v609, v202, v793);
													v795 = cne_r(v794, splat(4294967295u32 as u32));
													v796 = R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
													i8714bb4abd3981c1(cx, fp.wrapping_add(33280), v779, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v783 as u64), v173, v784, v202, v795, orr_r(v796, add_r(v252, splat(1u32 as u32))));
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
												v809 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v805, v81, v808);
												v810 = (((v204 as u64)) as *const u32).read_unaligned();
												v811 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v805, v81, v810);
												v813 = (((v811.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												ibd413489ffb8dc9c(cx, fp.wrapping_add(33280), v805, splat64(v809 as u64), splat(v813 as u32), v173, v730, v252);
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

/// `po_keyed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2d472a10ff6b31(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v30: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v66: u32;
	'b4: {
		v0 = k;
		v13 = lda_u64(a1, v0);
		v14 = add64(a1, splat64(72u64 as u64));
		v15 = i6a7c6472a61772fd(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
		v16 = i4752b7dc72e004f5(cx, fp.wrapping_add(12800), v0, a0, v13, v14, v15);
		v18 = ceq_r(v16, splat(4294967295u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = lda_u64(a1, v20);
			v27 = lda_u32_o(add64(v23, cat_w(add_r(v16, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			(v32, v33, v34, v35) = (v20, 0u32, splat(2u32 as u32), v19);
			'l3: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = clt_r(splat(v33 as u32), v27);
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							v49 = lda_u64(a1, v45);
							v50 = add_r(v16, splat(40u32 as u32));
							v55 = lda_u64(add64(v49, cat_w(add_r(v50, splat(8u32.wrapping_mul(v33) as u32)), R([vdupq_n_u32(0); 1]))), v45);
							v56 = ief1ed0603512b14a(cx, fp.wrapping_add(12800), v45, a0, a1, v55, a3);
							v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
							v59 = and_r(v45, v58);
							v60 = bsl_r(v59, splat(0u32 as u32), v34);
							v61 = orr_r(v35, v59);
							v62 = bic_r(v45, v61);
							v63 = any(&v62);
							if v63 {
								v66 = v33.wrapping_add(1u32);
								(v32, v33, v34, v35) = (v62, v66, v60, v61);
								continue 'l3;
							} else {
								(v38, v39) = (v61, v60);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v20, v38);
				v41 = bsl_r(v40, splat(1u32 as u32), v39);
				v30 = v41;
				break 'b4;
			}
		} else {
			v30 = splat(2u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b32c36716e98134(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = i0a21ec77b25a2f12(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b63b4f7f61a1fe3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words1(v19); let ys = words1(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `po_subset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b7ba62d4a8185a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v16: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: u32;
	v2 = k;
	(v11, v12, v13) = (v2, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(splat(v12 as u32), a2);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v28 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), splat(v12 as u32)), R([vdupq_n_u32(0); 1]))), v20);
					v33 = ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v28, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
					v34 = and_r(v20, v33);
					v37 = bsl_r(v34, orr_r(v13, splat(1u32.wrapping_shl(v12 as u32) as u32)), v13);
					if v21 {
						v40 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v20, v40, v37);
						continue 'l1;
					} else {
						v16 = v37;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b7f6b405a52c446(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bce8ba5ab599067(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v16: R<2>;
	let mut v46: u64;
	let mut v51: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v54: u32;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v41 = clt_r(splat(v12 as u32), a4);
				v42 = and_r(v11, v41);
				v43 = any(&v42);
				if v43 {
					v46 = (v12 as u64);
					v51 = bsl_w(v42, orr_r(v13, splat64(v46.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v43 {
						v54 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v42, v54, v51);
						continue 'l1;
					} else {
						v16 = v51;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla((fp as u64).wrapping_add(38144), 376);
		v18 = fla((fp as u64).wrapping_add(50176), 376);
		icb4a6b1717348632(cx, fp.wrapping_add(74752), v1, a0, a1);
		v20 = fla((fp as u64).wrapping_add(92672), 376);
		cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
		cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v1, 376);
		v23 = fla((fp as u64).wrapping_add(38448), 376);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(38320), 376);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38320)).wrapping_add(j as u64 * 376)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(38440), 376);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38440)).wrapping_add(j as u64 * 376)) as *mut u8);
		v29 = fla((fp as u64).wrapping_add(38424), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
		v31 = fla((fp as u64).wrapping_add(38432), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38432)).wrapping_add(j as u64 * 376)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(62464), 376);
		cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
		v35 = fla((fp as u64).wrapping_add(6912), 376);
		cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(62464), &v1, 376);
		v37 = fla((fp as u64).wrapping_add(18944), 376);
		cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(6912), &v1, 376);
		return ;
	}
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bf114624e637c52(cx: Cx) {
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
	i31b4072080e8b0e8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bf6c0a85da039b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8192), 376);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(40192), 376);
					v35 = fla((fp as u64).wrapping_add(52224), 376);
					v36 = (l64(a0)[first(&v25) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						i0a6f6ce25140bde8(cx, fp.wrapping_add(76800), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					} else {
						icb4a6b1717348632(cx, fp.wrapping_add(76800), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v25, 376);
				v52 = fla((fp as u64).wrapping_add(40496), 376);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(40472), 376);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(40456), 376);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(40464), 376);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(64512), 376);
				cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v25, 376);
				v62 = fla((fp as u64).wrapping_add(20224), 376);
				cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(64512), &v25, 376);
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20224), &v25, 376);
				v65 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(4294967295u32 as u32), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = i9713e780f8a96329(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = i9713e780f8a96329(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(3u32 as u32));
										v95 = bsl_r(v88, eq64(v93, a4), v86);
										v98 = v95;
										break 'b17;
									} else {
										v98 = v86;
										break 'b17;
									}
								}
								'b20: {
									v99 = v98;
									v100 = and_r(v80, v99);
									v101 = any(&v100);
									if v101 {
										v103 = lda_u32(v20, v100);
										v104 = i9713e780f8a96329(cx, fp.wrapping_add(33280), v100, a0, v103, v68, splat(4u32 as u32));
										v106 = bsl_r(v100, eq64(v104, a5), v98);
										v109 = v106;
										break 'b20;
									} else {
										v109 = v98;
										break 'b20;
									}
								}
								'b23: {
									v110 = v109;
									v111 = and_r(v80, v110);
									v112 = any(&v111);
									if v112 {
										v114 = lda_u32(v20, v111);
										v115 = i9713e780f8a96329(cx, fp.wrapping_add(33280), v111, a0, v114, v68, splat(5u32 as u32));
										v117 = bsl_r(v111, (lo::<1, 2>(v115)), v69);
										v118 = orr_r(v70, v111);
										(v121, v122) = (v118, v117);
										break 'b23;
									} else {
										(v121, v122) = (v70, v69);
										break 'b23;
									}
								}
								v123 = bic_r(v80, v121);
								v124 = any(&v123);
								if v124 {
									v126 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v123, v32);
									(v67, v68, v69, v70) = (v123, v126, v122, v121);
									continue 'l9;
								} else {
									(v73, v74) = (v121, v122);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = idf498d46a57c93ae(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c332cb7a301dff5(cx: Cx) {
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
	i5acb8308dae85136(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `sk_label_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c5758fac96ac81c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i630a0a660f8aa85a(cx, fp.wrapping_add(2048), v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v36 = bsl_w(v35, v32, splat64(a2 as u64));
		v38 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v39 = ne64(v38, a1);
		v42 = orr_r(v39, eq64(v36, splat64(0u64 as u64)));
		v43 = and_r(v22, v42);
		v44 = orr_r(v21, v43);
		v45 = bic_r(v22, v44);
		v46 = any(&v45);
		if v46 {
			v49 = a0.wrapping_add(64u64);
			v51 = mul64(mul64(splat64(2u64 as u64), v32), v36);
			v53 = sub64(v51, mul64(v36, v36));
			v54 = (((v49 as u64)) as *const u64).read_unaligned();
			(((v49 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v54 as u64), v53))[last(&v45)] as u64));
			v57 = v36;
			v58 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v25), 16);
			{ let i = words1(v25); stj_u64(v45, sub64(v58, v57), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v62 = eq64(v32, v36);
			v63 = and_r(v45, v62);
			v64 = any(&v63);
			if v64 {
				v67 = a0.wrapping_add(72u64);
				v68 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(1u64));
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

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c59aaa004145e68(cx: Cx) {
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
	ia0a8d2194d31828e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c7176fa2f7a6512(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v136: R<2>;
	let mut v292: R<1>;
	let mut v293: u32;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v294: bool;
	let mut v157: R<1>;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v189: R<2>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v192: R<2>;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v315: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v208: bool;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v323: u32;
	let mut v326: R<1>;
	let mut v330: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v210: R<1>;
	let mut v289: u32;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v578: u64;
	let mut v228: R<2>;
	let mut v579: u64;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<1>;
	let mut v244: u32;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v355: R<2>;
	let mut v580: u64;
	let mut v356: R<2>;
	let mut v581: u64;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v353: bool;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v374: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v436: R<1>;
	let mut v265: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v379: bool;
	let mut v438: R<1>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<2>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v381: R<1>;
	let mut v468: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v490: R<1>;
	let mut v491: u32;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v556: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: u32;
	let mut v567: R<2>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v425: R<1>;
	let mut v573: R<1>;
	v10 = k;
	v50 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a4));
	v52 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a4));
	v57 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v54), 1);
	v58 = add_r(v50, splat(416u32 as u32));
	v60 = add64(splat64(a3 as u64), cat_w(v58, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v58); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v62 = add_r(v57, splat(16u32 as u32));
	v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v62), 1);
	v66 = add_r(v57, splat(20u32 as u32));
	v69 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v66), 1);
	v70 = add_r(v57, splat(36u32 as u32));
	v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v70), 1);
	v74 = add_r(v57, splat(24u32 as u32));
	v77 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v74), 1);
	v78 = ceq_r(v69, splat(0u32 as u32));
	v80 = orr_r(v78, ceq_r(v69, splat(5u32 as u32)));
	v82 = orr_r(v80, ceq_r(v69, splat(6u32 as u32)));
	v83 = v82;
	v84 = bic_r(v10, v83);
	v87 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v73)), splat(12u32 as u32));
	v90 = ldg_u32_o(base_on(&v84, 0u64.wrapping_add((a1 as u64))), ix_on(v84, v87), 1);
	v93 = orr_r(v82, cne_r(v90, splat(0u32 as u32)));
	v94 = and_r(v10, v93);
	v95 = bic_r(v10, v94);
	v96 = any(&v95);
	if v96 {
		v98 = fla((fp as u64).wrapping_add(9472), 128);
		v99 = fla((fp as u64).wrapping_add(13568), 128);
		if96385dbf3437b4e(cx, fp.wrapping_add(22016), v95, a0, a1, a2, a3, a4, v57);
		v101 = fla((fp as u64).wrapping_add(34304), 128);
		cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(13568), &v95, 128);
		v105 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v107 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v109 = ceq_r(v107, splat(0u32 as u32));
		v110 = and_r(v95, v109);
		v111 = orr_r(v94, v110);
		v112 = bic_r(v95, v111);
		v113 = any(&v112);
		if v113 {
			v116 = add_r(v50, splat(424u32 as u32));
			v117 = add_r(v116, splat(0u32 as u32));
			v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v112, v117), 1);
			v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
			v123 = add_r(v116, splat(4u32 as u32));
			v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v112, v123), 1);
			v127 = add_r(v57, splat(48u32 as u32));
			(v130, v131, v132, v133) = (v112, 0u32, splat64(0u64 as u64), v127);
			'l5: loop {
				'b10: {
					v134 = any(&v130);
					if v134 {
						v138 = clt_r(splat(v131 as u32), v77);
						v139 = (v131 < 64u32);
						v141 = and_r(v138, splat(if v139 { u32::MAX } else { 0 }));
						v142 = and_r(v130, v141);
						v143 = any(&v142);
						if v143 {
							'b14: {
								if v139 {
									v148 = 4u32.wrapping_mul(v131);
									v149 = add_r(v116, splat(v148 as u32));
									v152 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v142, v149), 1);
									v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
									v156 = v153;
									break 'b14;
								} else {
									v156 = splat64(0u64 as u64);
									break 'b14;
								}
							}
							'b23: {
								v157 = add_r(v50, splat(680u32 as u32));
								v158 = 4u32.wrapping_mul(v131);
								v159 = add_r(v157, splat(v158 as u32));
								v162 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v142, v159), 1);
								v163 = cat_w(v162, R([vdupq_n_u32(0); 1]));
								v165 = lt64(splat64(0u64 as u64), v156);
								v166 = and_r(v142, v165);
								v167 = any(&v166);
								if v167 {
									v169 = add64(v156, v163);
									v171 = v132;
									v172 = add64(v171, v169);
									v174 = lt64(v172, v171);
									v175 = bic_r(v166, v174);
									v177 = bsl_w(v166, bsl_w(v175, v172, splat64(18446744073709551615u64 as u64)), v132);
									v178 = add_r(v133, splat(16u32 as u32));
									v181 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v166, v178), 1);
									v183 = sx64(v181);
									v184 = add_r(v133, splat(20u32 as u32));
									v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v166, v184), 1);
									v189 = sx64(v187);
									(v205, v206, v207) = (v166, 0u32, splat(4294967295u32 as u32));
									'l22: loop {
										'b35: {
											v208 = any(&v205);
											if v208 {
												v217 = clt_r(splat(v206 as u32), v105);
												v220 = and_r(v217, ceq_r(v207, splat(4294967295u32 as u32)));
												v221 = and_r(v205, v220);
												v222 = any(&v221);
												if v222 {
													v225 = add64(v98, splat64(72u64 as u64));
													v226 = i6a7c6472a61772fd(cx, fp.wrapping_add(22016), v221, splat64(a0 as u64), v98, splat(v206 as u32));
													v227 = fla((fp as u64).wrapping_add(20480), 4);
													v578 = (fp as u64).wrapping_add(20480);
													v228 = fla((fp as u64).wrapping_add(20736), 4);
													v579 = (fp as u64).wrapping_add(20736);
													i5521d0af6603e131(cx, fp.wrapping_add(22016), v221, splat64(a0 as u64), splat64(a1 as u64), v225, v226, v578, v579);
													v230 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
													v231 = eq64(v230, v183);
													v232 = v231;
													v233 = and_r(v221, v232);
													v234 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
													v237 = and_r(v231, eq64(v234, v189));
													v238 = and_r(v221, v237);
													v239 = bsl_r(v238, splat(v206 as u32), v207);
													v240 = bic_r(v221, v111);
													v241 = any(&v240);
													if v241 {
														v244 = v206.wrapping_add(1u32);
														(v205, v206, v207) = (v240, v244, v239);
														continue 'l22;
													} else {
														v210 = v239;
														break 'b35;
													}
												} else {
													v210 = v207;
													break 'b35;
												}
											} else {
												v210 = v207;
												break 'b35;
											}
										}
										v211 = bic_r(v166, v111);
										v213 = cne_r(v210, splat(4294967295u32 as u32));
										v214 = and_r(v211, v213);
										v215 = any(&v214);
										if v215 {
											'b50: {
												v247 = add_r(v50, splat(936u32 as u32));
												v249 = add_r(v247, mul_r(splat(8u32 as u32), v210));
												v251 = add64(splat64(a3 as u64), cat_w(v249, R([vdupq_n_u32(0); 1])));
												v252 = v131.wrapping_add(1u32);
												if ((v252 < 64u32)) {
													v256 = 4u32.wrapping_mul(v252);
													v257 = add_r(v116, splat(v256 as u32));
													v260 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v214, v257), 1);
													v261 = cat_w(v260, R([vdupq_n_u32(0); 1]));
													v264 = v261;
													break 'b50;
												} else {
													v264 = splat64(0u64 as u64);
													break 'b50;
												}
											}
											v265 = i50800e5a39d5359d(cx, fp.wrapping_add(22016), v214, v264, 65536u64);
											{ let i = words1(v249); stj_u64(v214, bsl_w(v214, { let w0 = l64(v265); let w1 = l64(v156); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v268 = add_r(v50, splat(1448u32 as u32));
											v270 = add_r(v268, mul_r(splat(4u32 as u32), v210));
											v272 = add64(splat64(a3 as u64), cat_w(v270, R([vdupq_n_u32(0); 1])));
											v273 = add_r(v133, splat(28u32 as u32));
											v276 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v214, v273), 1);
											v277 = add_r(v133, splat(12u32 as u32));
											v280 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v214, v277), 1);
											v283 = cne_r(and_r(v280, splat(234881024u32 as u32)), splat(0u32 as u32));
											v284 = bic_r(v214, v283);
											{ let i = words1(v270); stj_u32(v214, orr_r(v276, bsl_r(v284, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v192 = v177;
											break 'b23;
										} else {
											v192 = v177;
											break 'b23;
										}
									}
								} else {
									v192 = v132;
									break 'b23;
								}
							}
							v193 = add_r(v133, splat(8u32 as u32));
							v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v142, v193), 1);
							v201 = bsl_r(v142, add_r(v133, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v196)))), v133);
							v202 = bic_r(v142, v111);
							v203 = any(&v202);
							if v203 {
								v289 = v131.wrapping_add(1u32);
								(v130, v131, v132, v133) = (v202, v289, v192, v201);
								continue 'l5;
							} else {
								v136 = v192;
								break 'b10;
							}
						} else {
							v136 = v132;
							break 'b10;
						}
					} else {
						v136 = v132;
						break 'b10;
					}
				}
				(v292, v293) = (v112, 0u32);
				'l13: loop {
					'b21: {
						v294 = any(&v292);
						if v294 {
							v301 = clt_r(splat(v293 as u32), add_r(v77, splat(1u32 as u32)));
							v304 = and_r(v301, splat(if ((v293 < 64u32)) { u32::MAX } else { 0 }));
							v305 = and_r(v292, v304);
							v306 = any(&v305);
							if v306 {
								v309 = 4u32.wrapping_mul(v293);
								v310 = add_r(v116, splat(v309 as u32));
								{ let i = words1(v310); stj_u32(v305, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v315 = add_r(add_r(v50, splat(680u32 as u32)), splat(v309 as u32));
								{ let i = words1(v315); stj_u32(v305, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v319 = bic_r(v305, v111);
								v320 = any(&v319);
								if v320 {
									v323 = v293.wrapping_add(1u32);
									(v292, v293) = (v319, v323);
									continue 'l13;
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
					'b32: {
						v296 = v122;
						v297 = and_r(v112, v296);
						v298 = any(&v297);
						if v298 {
							v326 = add_r(v50, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v326, 1, v297, v126);
							v330 = add_r(v50, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v330, 1, v297, v136);
							break 'b32;
						} else {
							break 'b32;
						}
					}
					'b44: {
						v336 = add_r(v50, splat(16u32 as u32));
						v339 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v112, v336), 1);
						v341 = ceq_r(v339, splat(0u32 as u32));
						v342 = and_r(v112, v341);
						v343 = bic_r(v112, v341);
						v344 = any(&v342);
						if v344 {
							'b47: {
								v347 = cne_r(v65, splat(4294967295u32 as u32));
								v348 = and_r(v342, v347);
								v349 = any(&v348);
								if v349 {
									v355 = fla((fp as u64).wrapping_add(19456), 4);
									v580 = (fp as u64).wrapping_add(19456);
									v356 = fla((fp as u64).wrapping_add(19712), 4);
									v581 = (fp as u64).wrapping_add(19712);
									v357 = i2878e29d751dbecd(cx, fp.wrapping_add(22016), v348, splat64(a0 as u64), v98, v65, v580, v581);
									v358 = cne_r(v357, splat(4294967295u32 as u32));
									v359 = v358;
									v360 = and_r(v348, v359);
									v361 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
									v363 = and_r(v358, cne_r(v361, splat(4294967295u32 as u32)));
									v364 = v363;
									v365 = and_r(v348, v364);
									v366 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
									v367 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
									v370 = bsl_r(v348, and_r(v363, cne_r(v366, v367)), splat(if false { u32::MAX } else { 0 }));
									v373 = v370;
									break 'b47;
								} else {
									v373 = splat(if false { u32::MAX } else { 0 });
									break 'b47;
								}
							}
							v374 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v342, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							(v377, v378) = (v342, v373);
							'l51: loop {
								'b62: {
									v379 = any(&v377);
									if v379 {
										v387 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
										v388 = clt_r(v387, v105);
										v391 = and_r(v388, ceq_r(v378, R([vdupq_n_u32(0); 1])));
										v392 = and_r(v377, v391);
										v393 = any(&v392);
										if v393 {
											'b70: {
												v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
												v397 = cne_r(v396, v65);
												v398 = v397;
												v399 = and_r(v392, v398);
												v400 = any(&v399);
												if v400 {
													v403 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
													v404 = ia752838448377bc2(cx, fp.wrapping_add(22016), v399, splat64(a0 as u64), v98, v403);
													v405 = bsl_r(v399, v404, v397);
													v408 = v405;
													break 'b70;
												} else {
													v408 = v397;
													break 'b70;
												}
											}
											'b82: {
												v409 = v408;
												v410 = and_r(v392, v409);
												v411 = any(&v410);
												if v411 {
													v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
													v414 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v410) as u64 * 4)) as *const u32).read_unaligned();
													v415 = i70105d8323a120ea(cx, fp.wrapping_add(22016), v410, splat64(a0 as u64), v98, v414);
													v417 = bsl_r(v410, lt64(splat64(0u64 as u64), v415), v408);
													v420 = v417;
													break 'b82;
												} else {
													v420 = v408;
													break 'b82;
												}
											}
											v421 = bsl_r(v392, v420, v378);
											v422 = bic_r(v392, v111);
											v423 = any(&v422);
											if v423 {
												v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r))));
												{ let v = add_r(v425, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v422, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												(v377, v378) = (v422, v421);
												continue 'l51;
											} else {
												v381 = v421;
												break 'b62;
											}
										} else {
											v381 = v378;
											break 'b62;
										}
									} else {
										v381 = v378;
										break 'b62;
									}
								}
								v382 = bic_r(v342, v111);
								v383 = v381;
								v384 = and_r(v382, v383);
								v385 = bsl_r(v384, splat(1u32 as u32), splat(0u32 as u32));
								v352 = v385;
								break 'b44;
							}
						} else {
							v352 = splat(0u32 as u32);
							break 'b44;
						}
					}
					'b54: {
						v353 = any(&v343);
						if v353 {
							v431 = cne_r(v339, splat(4u32 as u32));
							v432 = and_r(v343, v431);
							v433 = any(&v432);
							if v433 {
								v438 = add_r(v50, splat(408u32 as u32));
								v441 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v432, v438), 1);
								v442 = add_r(v50, splat(0u32 as u32));
								v445 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v432, v442), 1);
								v446 = v445;
								v447 = add_r(v50, splat(420u32 as u32));
								v450 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v432, v447), 1);
								v451 = cat_w(v450, R([vdupq_n_u32(0); 1]));
								v452 = v446;
								v454 = lt64(splat64(1u64 as u64), v451);
								v455 = bic_r(v432, v454);
								v457 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(22016), v432, v452, bsl_w(v455, splat64(1u64 as u64), v451));
								v459 = lt64(splat64(1u64 as u64), v441);
								v460 = bic_r(v432, v459);
								v461 = bsl_w(v460, splat64(1u64 as u64), v441);
								(v464, v465, v466, v467) = (v432, 0u32, v461, splat(if false { u32::MAX } else { 0 }));
								'l57: loop {
									'b69: {
										v468 = any(&v464);
										if v468 {
											v476 = clt_r(splat(v465 as u32), v105);
											v477 = and_r(v464, v476);
											v478 = any(&v477);
											if v478 {
												'b79: {
													v481 = ia752838448377bc2(cx, fp.wrapping_add(22016), v477, splat64(a0 as u64), v98, splat(v465 as u32));
													v483 = ceq_r(v481, R([vdupq_n_u32(0); 1]));
													v484 = and_r(v477, v483);
													v485 = bic_r(v477, v484);
													v486 = bic_r(v485, v111);
													v487 = any(&v486);
													if v487 {
														'b83: {
															v490 = add_r(v50, splat(152u32 as u32));
															v491 = 4u32.wrapping_mul(v465);
															v492 = add_r(v490, splat(v491 as u32));
															v495 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v486, v492), 1);
															v496 = cat_w(v495, R([vdupq_n_u32(0); 1]));
															v497 = i70105d8323a120ea(cx, fp.wrapping_add(22016), v486, splat64(a0 as u64), v98, v465);
															v498 = lt64(splat64(0u64 as u64), v496);
															v501 = and_r(v498, lt64(v496, v497));
															v502 = and_r(v486, v501);
															v503 = any(&v502);
															if v503 {
																v511 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(22016), v502, v466, v497);
																v513 = bsl_w(v502, bsl_w(v502, { let w0 = l64(v511); let w1 = l64(v496); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v466);
																v516 = v513;
																break 'b83;
															} else {
																v516 = v466;
																break 'b83;
															}
														}
														v517 = eq64(v441, splat64(0u64 as u64));
														v518 = v517;
														v519 = and_r(v486, v518);
														v521 = add_r(add_r(v50, splat(88u32 as u32)), splat(v465 as u32));
														v524 = ld_u8(base_on(&v519, 0u64.wrapping_add((a3 as u64))), ix_on(v519, v521), 1);
														v527 = and_r(v517, cne_r(v524, splat(0u32 as u32)));
														v528 = v527;
														v529 = and_r(v486, v528);
														v531 = lt64(splat64(1u64 as u64), v496);
														v532 = bic_r(v529, v531);
														v537 = and_r(v527, ge64(v497, mul64(splat64(2u64 as u64), bsl_w(v532, splat64(1u64 as u64), v496))));
														v538 = and_r(v486, v537);
														v539 = bsl_r(v538, splat(if true { u32::MAX } else { 0 }), v467);
														(v506, v507) = (v516, v539);
														break 'b79;
													} else {
														(v506, v507) = (v466, v467);
														break 'b79;
													}
												}
												v508 = bic_r(v477, v111);
												v509 = any(&v508);
												if v509 {
													v541 = v465.wrapping_add(1u32);
													(v464, v465, v466, v467) = (v508, v541, v506, v507);
													continue 'l57;
												} else {
													(v470, v471) = (v506, v507);
													break 'b69;
												}
											} else {
												(v470, v471) = (v466, v467);
												break 'b69;
											}
										} else {
											(v470, v471) = (v466, v467);
											break 'b69;
										}
									}
									v472 = bic_r(v432, v111);
									v473 = any(&v472);
									if v473 {
										'b88: {
											v544 = and_r(v472, v296);
											v545 = any(&v544);
											if v545 {
												'b91: {
													v548 = lt64(v457, splat64(250u64 as u64));
													v550 = and_r(v548, ge64(v441, splat64(250u64 as u64)));
													v551 = v550;
													v552 = bic_r(v544, v551);
													v553 = any(&v552);
													if v553 {
														v567 = ie4dbd04d72b851c2(cx, fp.wrapping_add(22016), v552, 8u64, v457);
														v569 = bsl_r(v552, lt64(v567, v441), v550);
														v572 = v569;
														break 'b91;
													} else {
														v572 = v550;
														break 'b91;
													}
												}
												v573 = bsl_r(v544, v572, v122);
												v556 = v573;
												break 'b88;
											} else {
												v556 = v122;
												break 'b88;
											}
										}
										v557 = v556;
										v558 = and_r(v472, v557);
										v559 = bic_r(v472, v557);
										v560 = bsl_r(v558, splat(2u32 as u32), v352);
										v563 = orr_r(ge64(v470, splat64(250u64 as u64)), v471);
										v564 = and_r(v559, v563);
										v565 = bsl_r(v564, splat(1u32 as u32), v560);
										v436 = v565;
										break 'b54;
									} else {
										v436 = v352;
										break 'b54;
									}
								}
							} else {
								v436 = v352;
								break 'b54;
							}
						} else {
							v436 = v352;
							break 'b54;
						}
					}
					if v113 {
						{ let i = words1(v58); stj_u32(v112, v436, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						return ;
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c8acc3a68ac7b75(cx: Cx) {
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
	i668051dc7d08ab6e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cbe686790887801(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cd86fa852875a46(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	'b3: {
		v2 = k;
		v18 = lda_u64(a1, v2);
		v20 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
		v21 = mul_r(splat(4u32 as u32), a2);
		v25 = lda_u32_o(add64(v18, cat_w(add_r(v20, v21), R([vdupq_n_u32(0); 1]))), v2);
		v27 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
		v28 = (words1(v27)[first(&v2) & 15] as u32);
		v29 = if5edb7840ce376d4(cx, fp.wrapping_add(10752), v2, a0, v28, v25);
		v30 = lda_u64(a1, v2);
		v32 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
		v36 = lda_u32_o(add64(v30, cat_w(add_r(v32, v21), R([vdupq_n_u32(0); 1]))), v2);
		v37 = cne_r(v36, splat(1u32 as u32));
		v40 = and_r(v37, ceq_r(v29, splat(4294967295u32 as u32)));
		v41 = and_r(v2, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			{ let a = l64(add64(v44, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v41); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v49 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
		v52 = and_r(v49, cne_r(v29, splat(4294967295u32 as u32)));
		v53 = and_r(v2, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u64(a1, v53);
			{ let a = l64(add64(v56, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v53); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v61 = v49;
		v62 = and_r(v2, v61);
		v64 = lda_u64(add64(a0, splat64(176u64 as u64)), v62);
		v66 = and_r(v49, ne64(v64, splat64(0u64 as u64)));
		v67 = v66;
		v68 = and_r(v2, v67);
		v70 = lda_u64(add64(a0, splat64(184u64 as u64)), v68);
		v72 = lda_u32_o(add64(v70, splat64(8u64 as u64)), v68);
		v74 = and_r(v66, cne_r(v72, splat(0u32 as u32)));
		v75 = v74;
		v76 = and_r(v2, v75);
		v77 = any(&v76);
		if v77 {
			v79 = i6ebc3a803b047168(cx, fp.wrapping_add(10752), v76, a0, a1, a2);
			v81 = bsl_r(v76, ceq_r(v79, R([vdupq_n_u32(0); 1])), v74);
			v84 = v81;
			break 'b9;
		} else {
			v84 = v74;
			break 'b9;
		}
	}
	'b12: {
		v85 = v84;
		v86 = and_r(v2, v85);
		v87 = any(&v86);
		if v87 {
			v89 = lda_u64(a1, v86);
			{ let a = l64(add64(v89, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v86); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v94 = lda_u64(a1, v2);
	v96 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
	v99 = add64(v94, cat_w(add_r(v96, v21), R([vdupq_n_u32(0); 1])));
	v100 = v37;
	v101 = bic_r(v2, v100);
	sta_u32_o(v99, v2, bsl_r(v101, splat(4294967295u32 as u32), v29));
	return ;
}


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
pub(super) unsafe fn ifc777adeef3ac6d4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v308: R<2>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v437: R<1>;
	let mut v438: u32;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v318: R<1>;
	let mut v439: bool;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v592: u32;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v322: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v482: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v360: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v512: R<1>;
	let mut v513: u32;
	let mut v506: R<1>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v459: u32;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v514: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v621: u32;
	let mut v622: u64;
	let mut v623: u64;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v642: R<1>;
	let mut v648: R<1>;
	let mut v654: R<1>;
	let mut v660: R<1>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v668: R<1>;
	let mut v342: u32;
	let mut v347: i32;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v473: R<2>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v551: R<1>;
	let mut v552: u32;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v684: R<1>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v349: R<2>;
	let mut v358: R<1>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v529: R<1>;
	let mut v553: bool;
	let mut v549: R<1>;
	let mut v689: R<1>;
	let mut v691: R<2>;
	let mut v696: R<1>;
	let mut v702: R<1>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v724: R<2>;
	let mut v727: R<1>;
	let mut v728: u32;
	let mut v544: u32;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v707: u32;
	let mut v708: u64;
	let mut v709: R<2>;
	let mut v711: R<1>;
	let mut v729: bool;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v717: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v581: u32;
	let mut v741: R<2>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v747: u32;
	let mut v753: R<1>;
	let mut v756: R<1>;
	let mut v763: R<2>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v774: u32;
	let mut v775: u64;
	let mut v776: R<2>;
	let mut v777: u64;
	let mut v782: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v800: u32;
	let mut v801: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v805: u32;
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
				v162 = cne_r(R([{ let r = 0usize; vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v163 = and_r(v130, v162);
				v164 = orr_r(v129, v163);
				v165 = bic_r(v130, v164);
				v166 = any(&v165);
				if v166 {
					v169 = (((v98 as u64)) as *const u32).read_unaligned();
					v171 = (((v98.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i5a5df0f91a40b973(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169);
					v173 = ib71b8697315bf3a1(cx, fp.wrapping_add(33280), v165, v135, v144, v147, v121, v169, v171);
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
							v231 = idb665a28b3657148(cx, fp.wrapping_add(33280), v185, v135, v197);
							v232 = v231;
							v233 = and_r(v185, v232);
							v234 = any(&v233);
							if v234 {
								v237 = i1f84e38db2387f46(cx, fp.wrapping_add(33280), v233, v81, v135, v138, v141, v144, v203, v147, v150, v121, v169, v171);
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
										v293 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v289.0[r], v247.0[r]) }]);
										v294 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v247, v81, v293);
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
															v349 = lda_u64(add64(v294, splat64(600u64 as u64)), v313);
															sta_u32(add64(v294, add64(v349, cat_w(mul_r(splat(4u32 as u32), v298), R([vdupq_n_u32(0); 1])))), v313, splat(v347 as u32));
															i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v313, v294, v298, splat(v347 as u32));
															v358 = bsl_r(v313, add_r(v298, splat(1u32 as u32)), v298);
															v318 = v358;
															break 'b44;
														}
													} else {
														v318 = v298;
														break 'b44;
													}
												}
												if v248 {
													v360 = v297.wrapping_add(1u32);
													if v248 {
														if ((v360 < 2u32)) {
															(v297, v298) = (v360, v318);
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
								v368 = ia1e6ee440639b656(cx, fp.wrapping_add(33280), v253, v135, v144, v147, v121, v169);
								v370 = cne_r(v368, splat(4294967295u32 as u32));
								v371 = and_r(v253, v370);
								v372 = any(&v371);
								if v372 {
									v375 = i754cf5eeac03c9b2(cx, fp.wrapping_add(33280), v371, splat64(v81 as u64), v135, splat64(v138 as u64), v141, v144, v203, v147, v150, v121, v169, v171);
									v377 = ceq_r(v375, splat(4294967295u32 as u32));
									v378 = and_r(v371, v377);
									v379 = orr_r(v251, v378);
									v380 = bic_r(v371, v379);
									v381 = any(&v380);
									if v381 {
										'b40: {
											v388 = mul_r(splat(4u32 as u32), v375);
											v391 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(2u32 as u32))));
											v394 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v391), 1);
											v395 = cat_w(v394, R([vdupq_n_u32(0); 1]));
											v398 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(1u32 as u32))));
											v401 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v398), 1);
											v404 = add64(v395, sx64(v401));
											v405 = cne_r(v252, splat(268435455u32 as u32));
											v408 = and_r(v405, cne_r(v252, splat(268435454u32 as u32)));
											v409 = and_r(v380, v408);
											v410 = any(&v409);
											if v410 {
												v413 = add_r(splat(5u32 as u32), v173);
												v417 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v413.0[r], v409.0[r]) }]);
												v418 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v409, v81, v417);
												v419 = v418;
												(v437, v438) = (v409, 0u32);
												'l39: loop {
													'b57: {
														v439 = any(&v437);
														if v439 {
															v447 = clt_r(splat(v438 as u32), v202);
															v448 = and_r(v437, v447);
															v449 = any(&v448);
															if v449 {
																v452 = v419;
																v453 = i76184161e21a69aa(cx, fp.wrapping_add(33280), v448, v81, v135, v138, v141, v144, v203, v147, v121, v197, v438);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v448, v452, v252, splat(v438 as u32), v453);
																v455 = bic_r(v448, v379);
																v456 = any(&v455);
																if v456 {
																	v459 = v438.wrapping_add(1u32);
																	(v437, v438) = (v455, v459);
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
														v441 = bic_r(v409, v379);
														v442 = v230;
														v443 = and_r(v441, v442);
														v444 = any(&v443);
														if v444 {
															v462 = v419;
															v463 = i280835c11c3a822e(cx, fp.wrapping_add(33280), v443, v81, v135, v144, v203, v147, v121);
															ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v443, v462, v252, v202, v463);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v467 = v419;
													v469 = eq64(v395, splat64((0i64 as i64) as u64));
													v470 = bic_r(v441, v469);
													v471 = bsl_r(v470, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v473 = lda_u64_o(add64(v467, splat64(600u64 as u64)), v441);
													sta_u32_o(add64(v467, add64(v473, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1])))), v441, v471);
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v441, v467, v252, v471);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(3u32 as u32))));
										v427 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v424), 1);
										v428 = eq64(v395, v404);
										v431 = orr_r(v428, ceq_r(v427, splat(268435455u32 as u32)));
										v432 = and_r(v380, v431);
										v433 = orr_r(v379, v432);
										v434 = bic_r(v380, v433);
										v435 = any(&v434);
										if v435 {
											'b71: {
												v482 = ia1e6ee440639b656(cx, fp.wrapping_add(35328), v434, v135, v144, v147, v121, v169);
												v486 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v482), splat(4u32 as u32))));
												v489 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v434, v486), 1);
												v491 = add_r(splat(5u32 as u32), and_r(v489, splat(7)));
												v495 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v491.0[r], v434.0[r]) }]);
												v496 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v434, v81, v495);
												v497 = v496;
												v499 = lt64s(splat64((0i64 as i64) as u64), v395);
												v500 = and_r(v434, v499);
												v501 = any(&v500);
												if v501 {
													(v512, v513) = (v500, 0u32);
													'l70: loop {
														'b91: {
															v514 = any(&v512);
															if v514 {
																v532 = clt_r(splat(v513 as u32), v202);
																v533 = and_r(v512, v532);
																v534 = any(&v533);
																if v534 {
																	v537 = v497;
																	v538 = i76184161e21a69aa(cx, fp.wrapping_add(33280), v533, v81, v135, v138, v141, v144, v203, v147, v121, v197, v513);
																	ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v533, v537, v427, splat(v513 as u32), v538);
																	v540 = bic_r(v533, v433);
																	v541 = any(&v540);
																	if v541 {
																		v544 = v513.wrapping_add(1u32);
																		(v512, v513) = (v540, v544);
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
														v516 = bic_r(v500, v433);
														v517 = v497;
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v516, v517, v427, v202, v395);
														v520 = lda_u64_o(add64(v517, splat64(600u64 as u64)), v516);
														sta_u32_o(add64(v517, add64(v520, cat_w(mul_r(splat(4u32 as u32), v427), R([vdupq_n_u32(0); 1])))), v516, splat((-1i64 as i32) as u32));
														i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v516, v517, v427, splat((-1i64 as i32) as u32));
														v529 = bsl_r(v516, add_r(v427, splat(1u32 as u32)), v427);
														v506 = v529;
														break 'b71;
													}
												} else {
													v506 = v427;
													break 'b71;
												}
											}
											'b93: {
												v508 = lt64s(splat64((0i64 as i64) as u64), v404);
												v509 = and_r(v434, v508);
												v510 = any(&v509);
												if v510 {
													(v551, v552) = (v509, 0u32);
													'l92: loop {
														'b106: {
															v553 = any(&v551);
															if v553 {
																v569 = clt_r(splat(v552 as u32), v202);
																v570 = and_r(v551, v569);
																v571 = any(&v570);
																if v571 {
																	v574 = v497;
																	v575 = i76184161e21a69aa(cx, fp.wrapping_add(33280), v570, v81, v135, v138, v141, v144, v203, v147, v121, v197, v552);
																	ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v570, v574, v506, splat(v552 as u32), v575);
																	v577 = bic_r(v570, v433);
																	v578 = any(&v577);
																	if v578 {
																		v581 = v552.wrapping_add(1u32);
																		(v551, v552) = (v577, v581);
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
														v555 = bic_r(v509, v433);
														v556 = v497;
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v555, v556, v506, v202, v404);
														v559 = lda_u64_o(add64(v556, splat64(600u64 as u64)), v555);
														sta_u32_o(add64(v556, add64(v559, cat_w(mul_r(splat(4u32 as u32), v506), R([vdupq_n_u32(0); 1])))), v555, splat((1i64 as i32) as u32));
														i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v555, v556, v506, splat((1i64 as i32) as u32));
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v549 = orr_r(v433, v434);
											v384 = v549;
											break 'b31;
										} else {
											v384 = v433;
											break 'b31;
										}
									} else {
										v384 = v379;
										break 'b31;
									}
								} else {
									v384 = v251;
									break 'b31;
								}
							}
							v385 = bic_r(v253, v384);
							v386 = any(&v385);
							if v386 {
								v585 = ceq_r(v252, splat(268435455u32 as u32));
								v586 = and_r(v385, v585);
								v587 = orr_r(v384, v586);
								v588 = bic_r(v385, v587);
								v589 = any(&v588);
								if v589 {
									'b60: {
										v592 = (((v151 as u64)) as *const u32).read_unaligned();
										v596 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v592 as u32), v121), splat(2u32 as u32))));
										v599 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v588, v596), 1);
										v601 = v599;
										v602 = id98fbcf7d2f57d9c(cx, fp.wrapping_add(33280), v588, splat64(v135 as u64), v144, v147, v121, v169, v171);
										v603 = i1bb203ffba78d795(cx, fp.wrapping_add(33280), v588, splat64(v81 as u64), v135, v138, v141, v144, v203, v147, v150, v121, v197, v602, v169, v171);
										v605 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
										v606 = v605;
										v607 = and_r(v588, v606);
										v608 = any(&v607);
										if v608 {
											v611 = fla((fp as u64).wrapping_add(28160), 128);
											v612 = ie9f542ca176916f8(cx, fp.wrapping_add(33280), v607, splat64(v81 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v147 as u64), v121, v197, v611);
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v615 = v601;
										v617 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v615.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
										v618 = and_r(v588, v617);
										v619 = any(&v618);
										if v619 {
											'b94: {
												v621 = (((v204 as u64)) as *const u32).read_unaligned();
												v622 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v618, v81, v621);
												v623 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v81 as u64) as *const u8, (v623 as u64) as *mut u8, 176);
												v625 = mul_r(splat(8u32 as u32), v172);
												v628 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v625, splat(2u32 as u32))));
												v630 = add64(splat64(v144 as u64), cat_w(v628, R([vdupq_n_u32(0); 1])));
												v631 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v618, v628), 1);
												v632 = i1de6af6e3c9f011a(cx, fp.wrapping_add(40960), v618, v623, v150, v603, v202, v631);
												v633 = mul_r(splat(8u32 as u32), v252);
												v636 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v636, 1, v618, v172);
												v642 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v642, 1, v618, v632);
												v648 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v648, 1, v618, splat(0u32 as u32));
												v654 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v654, 1, v618, splat(268435455u32 as u32));
												v660 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(4u32 as u32))));
												v662 = add64(splat64(v622 as u64), cat_w(v660, R([vdupq_n_u32(0); 1])));
												v663 = and_r(v618, v606);
												v664 = bic_r(v618, v606);
												v665 = any(&v663);
												if v665 {
													v672 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v663, v628), 1);
													v675 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v625, splat(1u32 as u32))));
													v678 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v663, v675), 1);
													v680 = i3ca7b91c874004f0(cx, fp.wrapping_add(33280), v663, v81, v672, v632, sub_r(v678, splat(1u32 as u32)));
													v681 = lo::<1, 2>(v680);
													v684 = v681;
													break 'b94;
												} else {
													v684 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v660, 1, v618, bsl_r(v664, splat(0u32 as u32), v684));
												v689 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(5u32 as u32))));
												v691 = add64(splat64(v622 as u64), cat_w(v689, R([vdupq_n_u32(0); 1])));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v689, 1, v618, bsl_r(v664, splat(0u32 as u32), splat(1u32 as u32)));
												v696 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v696, 1, v618, splat(0u32 as u32));
												v702 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v702, 1, v618, splat(0u32 as u32));
												if v665 {
													v707 = (((v207 as u64)) as *const u32).read_unaligned();
													v708 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v663, v81, v707);
													v709 = fla((fp as u64).wrapping_add(28160), 128);
													v711 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
													i37951ec4a1c42869(cx, fp.wrapping_add(33280), v663, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v708 as u64), v173, v709, v202, splat(if false { u32::MAX } else { 0 }), orr_r(v711, add_r(v252, splat(1u32 as u32))));
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v717 = orr_r(v587, v618);
											v668 = v717;
											break 'b87;
										} else {
											v668 = v587;
											break 'b87;
										}
									}
									v669 = bic_r(v588, v668);
									v670 = any(&v669);
									if v670 {
										v719 = add_r(splat(5u32 as u32), v173);
										v723 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v95 as u64))) as *const u32, v719.0[r], v669.0[r]) }]);
										v724 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v669, v81, v723);
										(v727, v728) = (v669, 0u32);
										'l103: loop {
											'b114: {
												v729 = any(&v727);
												if v729 {
													v736 = clt_r(splat(v728 as u32), v202);
													v737 = and_r(v727, v736);
													v738 = any(&v737);
													if v738 {
														v741 = i76184161e21a69aa(cx, fp.wrapping_add(33280), v737, v81, v135, v138, v141, v144, v203, v147, v121, v197, v728);
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v737, v724, v252, splat(v728 as u32), v741);
														v743 = bic_r(v737, v668);
														v744 = any(&v743);
														if v744 {
															v747 = v728.wrapping_add(1u32);
															(v727, v728) = (v743, v747);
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
												v731 = v230;
												v732 = and_r(v669, v731);
												v733 = any(&v732);
												if v733 {
													v753 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v603), splat(2u32 as u32))));
													v756 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v732, v753), 1);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v732, v724, v252, v202, cat_w(sub_r(splat(4294967295u32 as u32), v756), R([vdupq_n_u32(0); 1])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v763 = lda_u64_o(add64(v724, splat64(600u64 as u64)), v669);
												sta_u32_o(add64(v724, add64(v763, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 1])))), v669, v615);
												i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v669, v724, v252, v615);
												v771 = and_r(v669, v606);
												v772 = any(&v771);
												if v772 {
													v774 = (((v207 as u64)) as *const u32).read_unaligned();
													v775 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v771, v81, v774);
													v776 = fla((fp as u64).wrapping_add(28160), 128);
													v777 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v81 as u64) as *const u8, (v777 as u64) as *mut u8, 176);
													v782 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
													v785 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v771, v782), 1);
													v786 = i1de6af6e3c9f011a(cx, fp.wrapping_add(40960), v771, v777, v150, v603, v202, v785);
													v787 = cne_r(v786, splat(4294967295u32 as u32));
													v788 = R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
													i37951ec4a1c42869(cx, fp.wrapping_add(33280), v771, splat64(v81 as u64), splat64(v144 as u64), splat64(v203 as u64), splat64(v775 as u64), v173, v776, v202, v787, orr_r(v788, add_r(v252, splat(1u32 as u32))));
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v796 = and_r(v605, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v615.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v797 = and_r(v669, v796);
											v798 = any(&v797);
											if v798 {
												v800 = (((v207 as u64)) as *const u32).read_unaligned();
												v801 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v797, v81, v800);
												v802 = (((v204 as u64)) as *const u32).read_unaligned();
												v803 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v797, v81, v802);
												v805 = (((v803.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												i8426fd598ab6b13c(cx, fp.wrapping_add(33280), v797, splat64(v801 as u64), splat(v805 as u32), v173, v724, v252);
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

/// `ch_in_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc7aafb05013c720(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	'b5: {
		v4 = k;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v18 = i0eca05bfa1363549(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 2u32);
		v19 = i0eca05bfa1363549(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 3u32);
		v21 = ceq_r(a2, splat(0u32 as u32));
		v22 = and_r(v4, v21);
		v23 = lt64s(v19, splat64((0i64 as i64) as u64));
		v24 = bic_r(v4, v22);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v28 = ceq_r(a2, splat(1u32 as u32));
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = and_r(v23, ge64s(v18, splat64((0i64 as i64) as u64)));
						v38 = and_r(v36, lt64s(v18, splat64((64i64 as i64) as u64)));
						v39 = v38;
						v40 = and_r(v29, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add_r(a3, splat(24u32 as u32));
							v52 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v40, v49), 1);
							v57 = bsl_r(v40, ne64(and_r(shrv64(v52, and_r(lo::<1, 2>(v18), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v38);
							v60 = v57;
							break 'b9;
						} else {
							v60 = v38;
							break 'b9;
						}
					}
					v61 = bsl_r(v29, v60, v23);
					v62 = orr_r(v22, v29);
					(v44, v45) = (v62, v61);
					break 'b8;
				} else {
					(v44, v45) = (v22, v23);
					break 'b8;
				}
			}
			v46 = bic_r(v24, v44);
			v47 = any(&v46);
			if v47 {
				'b14: {
					v64 = ge64s(v19, splat64((0i64 as i64) as u64));
					v65 = v64;
					v66 = and_r(v46, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(a3, splat(0u32 as u32));
						v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v66, v70), 1);
						v77 = bsl_r(v66, eq64(v18, sx64(v73)), v64);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v64;
						break 'b14;
					}
				}
				v81 = bsl_r(v46, v80, v45);
				v33 = v81;
				break 'b5;
			} else {
				v33 = v45;
				break 'b5;
			}
		} else {
			v33 = v23;
			break 'b5;
		}
	}
	return v33;
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcb19b43eacf5387(cx: Cx) {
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
	i2a81eecbbe9c19f3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcb8009f023cd8db(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v23 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v21)));
	v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v35)));
	v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	id8ea2ff8939861fd(cx, fp.wrapping_add(31232), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 176);
	cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((fp as u64).wrapping_add(6400), 176);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcdb5e8f450790cc(cx: Cx) {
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
	i46b2287a59c76373(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd1a5609068e98df(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1232u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 1])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 83u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i631f9663d1579c41(cx, fp.wrapping_add(0), v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `po_waits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd1b1f598dc5d135(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v36: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v81: bool;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v120: u32;
	let mut v91: R<1>;
	let mut v92: u64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u32;
	'b4: {
		v4 = k;
		v16 = lda_u64(a1, v4);
		v17 = add64(a1, splat64(72u64 as u64));
		v18 = ic4e2afcd610b2320(cx, fp.wrapping_add(13824), v4, a0, v16, v17, a2);
		v19 = lda_u64(a1, v4);
		v20 = i8e8b1ab77b21bc35(cx, fp.wrapping_add(13824), v4, a0, v19, v17, v18);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(a1, v24);
			v28 = i1baea0bcdcf0f9ca(cx, fp.wrapping_add(13824), v24, a0, v27, v17, v18);
			v29 = lda_u64(a1, v24);
			v33 = lda_u32_o(add64(v29, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
			(v38, v39, v40, v41) = (v24, 0u32, v23, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v33);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							'b13: {
								v55 = lda_u64(a1, v51);
								v56 = add_r(v28, splat(40u32 as u32));
								v61 = lda_u64(add64(v55, cat_w(add_r(v56, splat(8u32.wrapping_mul(v39) as u32)), R([vdupq_n_u32(0); 1]))), v51);
								v62 = i95819a6490a784bb(cx, fp.wrapping_add(13824), v51, a0, a1, v61, a3);
								v63 = v62;
								v64 = and_r(v51, v63);
								v65 = bic_r(v51, v64);
								v66 = bic_r(v65, v40);
								v67 = any(&v66);
								if v67 {
									(v77, v78, v79, v80) = (v66, 0u32, v41, v40);
									'l12: loop {
										v81 = any(&v77);
										if v81 {
											v84 = lda_u32(add64(a1, splat64(52u64 as u64)), v77);
											v86 = clt_r(splat(v78 as u32), v84);
											v87 = and_r(v77, v86);
											v88 = any(&v87);
											if v88 {
												'b22: {
													v91 = cne_r(splat(v78 as u32), a2);
													v92 = (v78 as u64);
													v96 = and_r(v91, eq64(and_r(shr64(a3, (v92 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v97 = v96;
													v98 = and_r(v87, v97);
													v99 = any(&v98);
													if v99 {
														v102 = lda_u64(a1, v98);
														v103 = lda_u64(a1, v98);
														v104 = ic4e2afcd610b2320(cx, fp.wrapping_add(13824), v98, a0, v103, v17, splat(v78 as u32));
														v105 = i4a263df2daf31452(cx, fp.wrapping_add(13824), v98, a0, v102, v17, v104, v61);
														v106 = bsl_r(v98, v105, v96);
														v109 = v106;
														break 'b22;
													} else {
														v109 = v96;
														break 'b22;
													}
												}
												v110 = v109;
												v111 = and_r(v87, v110);
												v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v79);
												v113 = orr_r(v80, v111);
												v114 = bic_r(v87, v113);
												v115 = any(&v114);
												if v115 {
													v117 = v78.wrapping_add(1u32);
													(v77, v78, v79, v80) = (v114, v117, v112, v113);
													continue 'l12;
												} else {
													(v72, v73) = (v113, v112);
													break 'b13;
												}
											} else {
												(v72, v73) = (v80, v79);
												break 'b13;
											}
										} else {
											(v72, v73) = (v80, v79);
											break 'b13;
										}
									}
								} else {
									(v72, v73) = (v40, v41);
									break 'b13;
								}
							}
							v74 = bic_r(v51, v72);
							v75 = any(&v74);
							if v75 {
								v120 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v74, v120, v72, v73);
								continue 'l3;
							} else {
								(v44, v45) = (v72, v73);
								break 'b9;
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v24, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v36;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd25853bdc49a619(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd2aca0048e8baea(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((fp as u64).wrapping_add(1536), 4);
	{ let v: R<2> = v21; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v: R<2> = v23; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd35ef84bb74dba1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: bool;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<1>;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(27136), v11);
	v65 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(27136), v11, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(27136), v11, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v11, v109);
			v111 = bic_r(v11, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v111, v62, v115);
				v118 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v111, v62, v118);
				v121 = (((v119.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v125 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v121 as u32), v102), splat(3u32 as u32))));
				v128 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v111, v125), 1);
				v129 = (((v79 as u64)) as *const u32).read_unaligned();
				v132 = cne_r(R([{ let r = 0usize; vshlq_u32(v128.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v133 = and_r(v111, v132);
				v134 = orr_r(v110, v133);
				v135 = bic_r(v111, v134);
				v136 = any(&v135);
				if v136 {
					v139 = v76.wrapping_add(20u64);
					v140 = (((v139 as u64)) as *const u32).read_unaligned();
					v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v135, v62, v140);
					v142 = v79.wrapping_add(8u64);
					v143 = (((v142 as u64)) as *const u32).read_unaligned();
					v144 = ie7be094458a4c316(cx, fp.wrapping_add(27136), v135, v116, v141, v119, v102, v129, 3u32, v143);
					v146 = ceq_r(v144, splat(4294967295u32 as u32));
					v147 = and_r(v135, v146);
					v148 = orr_r(v134, v147);
					v149 = bic_r(v135, v148);
					v150 = any(&v149);
					if v150 {
						'b16: {
							v153 = (fp as u64).wrapping_add(21248);
							v154 = v76.wrapping_add(24u64);
							v155 = (((v154 as u64)) as *const u32).read_unaligned();
							v156 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v155);
							v158 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v159 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v158);
							v161 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v162 = (((v142 as u64)) as *const u32).read_unaligned();
							v164 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v164);
							v166 = (fp as u64).wrapping_add(23040);
							i22c34b18c1947f56(cx, fp.wrapping_add(27136), v149, v76, v156, v159, 8u32, v161, v162, v165);
							v168 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v168 as u64) as *const u8, (v166 as u64) as *mut u8, 56);
							core::ptr::copy((v166 as u64) as *const u8, (v153 as u64) as *mut u8, 56);
							v171 = i4201a5980450700d(cx, fp.wrapping_add(27136), v149, splat64(v116 as u64), v119, v102, v129);
							v172 = v171;
							v173 = and_r(v149, v172);
							v174 = bic_r(v149, v172);
							v175 = any(&v173);
							if v175 {
								v179 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v180 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v173, v62, v179);
								v183 = v180;
								break 'b16;
							} else {
								v183 = v55;
								break 'b16;
							}
						}
						'b19: {
							v184 = any(&v174);
							if v184 {
								v187 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v188 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v174, v62, v187);
								v189 = bsl_w(v174, splat64(v188 as u64), splat64(v183 as u64));
								v192 = v189;
								break 'b19;
							} else {
								v192 = splat64(v183 as u64);
								break 'b19;
							}
						}
						v193 = and_r(v128, splat(268435455u32 as u32));
						v194 = v76.wrapping_add(8u64);
						v195 = (((v194 as u64)) as *const u32).read_unaligned();
						v196 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v195);
						v197 = v76.wrapping_add(12u64);
						v198 = (((v197 as u64)) as *const u32).read_unaligned();
						v199 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v198);
						v200 = (((v139 as u64)) as *const u32).read_unaligned();
						v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v200);
						v202 = (((v154 as u64)) as *const u32).read_unaligned();
						v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v202);
						v204 = i09d5b27c5637c143(cx, fp.wrapping_add(27136), v149, v62, v116, v196, v199, v201, v203, v153, v119, v102, v144, 3u32);
						v205 = (((v194 as u64)) as *const u32).read_unaligned();
						v206 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v205);
						v207 = (((v197 as u64)) as *const u32).read_unaligned();
						v208 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v207);
						v209 = (((v139 as u64)) as *const u32).read_unaligned();
						v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v209);
						v211 = (((v154 as u64)) as *const u32).read_unaligned();
						v212 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v149, v62, v211);
						v213 = i55ee0976de8dfb02(cx, fp.wrapping_add(27136), v149, splat64(v62 as u64), splat64(v116 as u64), splat64(v206 as u64), splat64(v208 as u64), splat64(v210 as u64), splat64(v212 as u64), splat64(v153 as u64), splat64(v119 as u64), v102, v144, 3u32, v192, v193);
						v214 = add_r(v193, v213);
						(v216, v217) = (v149, v214);
						'l20: loop {
							v218 = any(&v216);
							if v218 {
								v222 = clt_r(v217, add_r(v193, v204));
								v223 = and_r(v216, v222);
								v224 = any(&v223);
								if v224 {
									ieb74ee9806bb2b81(cx, fp.wrapping_add(27136), v223, v192, v217);
									v228 = bic_r(v223, v148);
									v229 = any(&v228);
									if v229 {
										v232 = add_r(v217, splat(1u32 as u32));
										(v216, v217) = (v228, v232);
										continue 'l20;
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
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd52cc9a55fe5092(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = ie58125d4bce748b2(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 15] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i7be600293075a3b6(cx, fp.wrapping_add(9728), v14, a0, v11);
						v30 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i026a0bc39dc77f50(cx, fp.wrapping_add(9728), v14, v22, v11);
						v34 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i199a53f7b199bd7c(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i12291ef67cc0d5f4(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd6921495385ea70(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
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
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i0116569496edc7f7(cx, fp.wrapping_add(2048), v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v63 = ic9a7e615e60473cf(cx, fp.wrapping_add(2048), v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i5a5df0f91a40b973(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7678f0f97fd3a6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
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
				v65 = i4ca9a56bff0e03e8(cx, fp.wrapping_add(33280), v25, v32);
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
									v85 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(3u32 as u32));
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
										v104 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v100, a0, v103, v68, splat(4u32 as u32));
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
										v115 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v111, a0, v114, v68, splat(5u32 as u32));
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
									v126 = i4ca9a56bff0e03e8(cx, fp.wrapping_add(33280), v123, v32);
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
			v28 = i1e7bf98372a45e42(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd76fcdc950e1153(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v34: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: bool;
	let mut v47: bool;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v15 = i19f7717ab5a26b32(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v16 = a2.wrapping_add(324u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i5c6de5ab27931bf4(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v34 = (((v16 as u64)) as *const u32).read_unaligned();
			v41 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v34.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v42 = i4445c39fcefbe17c(cx, fp.wrapping_add(2560), v1, a0, v41, a4);
			v43 = i657c796f325f6613(cx, fp.wrapping_add(2560), v1, a0, v42);
			v44 = (!v43);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v51 = 2147483648u32;
			break 'b9;
		} else {
			v51 = 0u32;
			break 'b9;
		}
	}
	return ((v15 | v51));
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd99af2a8716deb8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<1>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 1])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = idc2b57642b31b8a0(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words1(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}


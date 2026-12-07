//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97c6702adfb07faf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v99: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v224: u32;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v258: u32;
	let mut v260: u32;
	let mut v262: u32;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v385: R<1>;
	let mut v309: R<2>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v414: R<1>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v438: R<1>;
	let mut v439: u32;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v321: R<1>;
	let mut v322: u32;
	let mut v319: R<1>;
	let mut v440: bool;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v593: u32;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v323: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v483: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v361: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v507: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v333: u32;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v460: u32;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v515: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v622: u32;
	let mut v623: u64;
	let mut v624: u64;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v637: R<1>;
	let mut v643: R<1>;
	let mut v649: R<1>;
	let mut v655: R<1>;
	let mut v661: R<1>;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v669: R<1>;
	let mut v343: u32;
	let mut v348: i32;
	let mut v468: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v474: R<2>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v350: R<2>;
	let mut v359: R<1>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v517: R<1>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v530: R<1>;
	let mut v554: bool;
	let mut v550: R<1>;
	let mut v690: R<1>;
	let mut v692: R<2>;
	let mut v697: R<1>;
	let mut v703: R<1>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v728: R<1>;
	let mut v729: u32;
	let mut v545: u32;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v708: u32;
	let mut v709: u64;
	let mut v710: R<2>;
	let mut v712: R<1>;
	let mut v730: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v556: R<1>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v718: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v582: u32;
	let mut v742: R<2>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v748: u32;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v764: R<2>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v775: u32;
	let mut v776: u64;
	let mut v777: R<2>;
	let mut v778: u64;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v801: u32;
	let mut v802: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v806: u32;
	v16 = k;
	v59 = 0u32;
	v78 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v81 = (((a3 as u64)) as *const u32).read_unaligned();
	v82 = (fp as u64).wrapping_add(7936);
	v83 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(33280), v16);
	v85 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 176);
	core::ptr::copy((v83 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	v88 = i1589d6829c219f01(cx, fp.wrapping_add(33280), v16, a27);
	if ((v88 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v92 = i31c96e1c255d59d3(cx, fp.wrapping_add(33280), v16, v88);
			v96 = a1.wrapping_add((((v88.wrapping_mul(v78) as u64)).wrapping_mul(4u64)));
			v99 = a2.wrapping_add(((v88.wrapping_mul(v80) as u64)));
			v105 = ((v88.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v106 = a4.wrapping_add(v105);
			v107 = a5.wrapping_add(v105);
			v109 = (((v107.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v110 = (v109 != 0u32);
			if v110 {
				v117 = v110;
				break 'b5;
			} else {
				v114 = (((v107.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v115 = (v114 != 0u32);
				v117 = v115;
				break 'b5;
			}
		}
		if v117 {
			return ;
		} else {
			v122 = add_r(splat(a27.wrapping_sub(v92).wrapping_mul(8u32) as u32), a28);
			v127 = (((v106.wrapping_add((((0u32.wrapping_add(v81) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v122, splat(v127 as u32));
			v130 = and_r(v16, v129);
			v131 = bic_r(v16, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (((v96.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v135);
				v138 = (((v96.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v138);
				v141 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v141);
				v144 = (((v96.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v144);
				v147 = (((v96.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v148 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v147);
				v150 = (((v96.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v151 = i3da52405010071fc(cx, fp.wrapping_add(33280), v131, v82, v150);
				v152 = v148.wrapping_add(324u64);
				v153 = (((v152 as u64)) as *const u32).read_unaligned();
				v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v122), splat(3u32 as u32))));
				v160 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v131, v157), 1);
				v163 = cne_r(R([{ let r = 0usize; vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v164 = and_r(v131, v163);
				v165 = orr_r(v130, v164);
				v166 = bic_r(v131, v165);
				v167 = any(&v166);
				if v167 {
					v170 = (((v99 as u64)) as *const u32).read_unaligned();
					v172 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i92cb75a459ad4faa(cx, fp.wrapping_add(33280), v166, v136, v145, v148, v122, v170);
					v174 = i2865bb1cc8eb60c2(cx, fp.wrapping_add(33280), v166, v136, v145, v148, v122, v170, v172);
					v175 = cne_r(v174, splat(4294967295u32 as u32));
					v177 = and_r(v175, cne_r(v174, splat(4294967294u32 as u32)));
					v179 = and_r(v177, cne_r(v174, splat(4294967293u32 as u32)));
					v183 = ceq_r(and_r(v179, cne_r(v174, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v184 = and_r(v166, v183);
					v185 = orr_r(v165, v184);
					v186 = bic_r(v166, v185);
					v187 = any(&v186);
					if v187 {
						'b18: {
							v190 = (((v152 as u64)) as *const u32).read_unaligned();
							v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v190 as u32), v122), splat(0u32 as u32))));
							v197 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v186, v194), 1);
							v198 = i628f59762b6af472(cx, fp.wrapping_add(33280), v186, v136, v197, v170);
							v199 = and_r(v160, splat(268435455u32 as u32));
							v200 = add_r(v198, splat(8u32 as u32));
							v203 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v186, v200), 1);
							v204 = (fp as u64).wrapping_add(23552);
							v205 = v96.wrapping_add(56u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = i3da52405010071fc(cx, fp.wrapping_add(33280), v186, v82, v206);
							v208 = v96.wrapping_add(60u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = i3da52405010071fc(cx, fp.wrapping_add(33280), v186, v82, v209);
							v212 = (((v96.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v213 = i3da52405010071fc(cx, fp.wrapping_add(33280), v186, v82, v212);
							v214 = (fp as u64).wrapping_add(25344);
							i6ae44a80434143d0(cx, fp.wrapping_add(33280), v186, v96, v207, v210, 5u32, v172, 2u32, v213);
							v216 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 56);
							core::ptr::copy((v214 as u64) as *const u8, (v204 as u64) as *mut u8, 56);
							v220 = (((v214.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v222 = add_r(splat(v172.wrapping_mul(8u32) as u32), v174);
							v224 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
							v230 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v186, v227), 1);
							v231 = cne_r(v230, splat(0u32 as u32));
							v232 = i73febd2a303ef46e(cx, fp.wrapping_add(33280), v186, v136, v198);
							v233 = v232;
							v234 = and_r(v186, v233);
							v235 = any(&v234);
							if v235 {
								v238 = ice04cbdfc88a9042(cx, fp.wrapping_add(33280), v234, v82, v136, v139, v142, v145, v204, v148, v151, v122, v170, v172);
								v239 = sub_r(v203, splat(1u32 as u32));
								v240 = ceq_r(v238, splat(4294967295u32 as u32));
								v242 = orr_r(v240, ceq_r(v199, splat(268435455u32 as u32)));
								v245 = orr_r(v242, ceq_r(v199, splat(268435454u32 as u32)));
								v246 = and_r(v234, v245);
								v247 = orr_r(v185, v246);
								v248 = bic_r(v234, v247);
								v249 = any(&v248);
								if v249 {
									'b24: {
										v258 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v260 = 384u32.wrapping_add(16u32.wrapping_mul(v258));
										v262 = (((v151.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v263 = 8u32.wrapping_mul(v262);
										v265 = add_r(splat(v260 as u32), mul_r(splat(v263 as u32), v238));
										v267 = add_r(v265, mul_r(splat(8u32 as u32), v239));
										v270 = ldg_u64_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v267), 1);
										v271 = mul_r(splat(4u32 as u32), v238);
										v274 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
										v277 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v274), 1);
										v278 = cat_w(v277, R([vdupq_n_u32(0); 1]));
										v281 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
										v284 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v281), 1);
										v289 = add64(v270, orr_r(v278, shl64(cat_w(v284, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
										v290 = add_r(splat(5u32 as u32), v174);
										v294 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v290.0[r], v248.0[r]) }]);
										v295 = i6c2029adf23c09f0(cx, fp.wrapping_add(33280), v248, v82, v294);
										if v249 {
											(v298, v299) = (0u32, v199);
											'l23: loop {
												'b32: {
													v300 = (v298 == 0u32);
													if v300 {
														v309 = v270;
														break 'b32;
													} else {
														v309 = v289;
														break 'b32;
													}
												}
												'b44: {
													v311 = eq64(v309, splat64((0i64 as i64) as u64));
													v312 = and_r(v248, v311);
													v313 = bic_r(v248, v312);
													v314 = bic_r(v313, v247);
													v315 = any(&v314);
													if v315 {
														(v321, v322) = (v314, 0u32);
														'l43: loop {
															'b63: {
																v323 = any(&v321);
																if v323 {
																	v328 = clt_r(splat(v322 as u32), v239);
																	v329 = and_r(v321, v328);
																	v330 = any(&v329);
																	if v330 {
																		v333 = 8u32.wrapping_mul(v322);
																		v334 = add_r(v265, splat(v333 as u32));
																		v337 = ld_u64((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v329, v334), 1);
																		id27ae349c07e5457(cx, fp.wrapping_add(33280), v329, v295, v299, splat(v322 as u32), v337);
																		v339 = bic_r(v329, v247);
																		v340 = any(&v339);
																		if v340 {
																			v343 = v322.wrapping_add(1u32);
																			(v321, v322) = (v339, v343);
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
																id27ae349c07e5457(cx, fp.wrapping_add(33280), v314, v295, v299, v239, v309);
																if v300 {
																	v348 = (-1i64 as i32);
																	break 'b88;
																} else {
																	v348 = (1i64 as i32);
																	break 'b88;
																}
															}
															v350 = lda_u64(add64(v295, splat64(600u64 as u64)), v314);
															sta_u32(add64(v295, add64(v350, mul64(splat64(4u64 as u64), cat_w(v299, R([vdupq_n_u32(0); 1]))))), v314, splat(v348 as u32));
															i948b97ef9e5f788d(cx, fp.wrapping_add(34816), v314, v295, v299, splat(v348 as u32));
															v359 = bsl_r(v314, add_r(v299, splat(1u32 as u32)), v299);
															v319 = v359;
															break 'b44;
														}
													} else {
														v319 = v299;
														break 'b44;
													}
												}
												if v249 {
													v361 = v298.wrapping_add(1u32);
													if v249 {
														if ((v361 < 2u32)) {
															(v298, v299) = (v361, v319);
															continue 'l23;
														} else {
															v302 = v319;
															break 'b24;
														}
													} else {
														v302 = v319;
														break 'b24;
													}
												} else {
													v302 = v319;
													break 'b24;
												}
											}
										} else {
											v302 = v199;
											break 'b24;
										}
									}
									v303 = orr_r(v247, v248);
									(v252, v253) = (v303, v302);
									break 'b18;
								} else {
									(v252, v253) = (v247, v199);
									break 'b18;
								}
							} else {
								(v252, v253) = (v185, v199);
								break 'b18;
							}
						}
						v254 = bic_r(v186, v252);
						v255 = any(&v254);
						if v255 {
							'b31: {
								v369 = ie092b24b04dc261c(cx, fp.wrapping_add(33280), v254, splat64(v136 as u64), v145, splat64(v148 as u64), v122, v170);
								v371 = cne_r(v369, splat(4294967295u32 as u32));
								v372 = and_r(v254, v371);
								v373 = any(&v372);
								if v373 {
									v376 = i4c8e7baae6eab043(cx, fp.wrapping_add(33280), v372, splat64(v82 as u64), v136, v139, v142, v145, v204, v148, v151, v122, v170, v172);
									v378 = ceq_r(v376, splat(4294967295u32 as u32));
									v379 = and_r(v372, v378);
									v380 = orr_r(v252, v379);
									v381 = bic_r(v372, v380);
									v382 = any(&v381);
									if v382 {
										'b40: {
											v389 = mul_r(splat(4u32 as u32), v376);
											v392 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(2u32 as u32))));
											v395 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v392), 1);
											v396 = cat_w(v395, R([vdupq_n_u32(0); 1]));
											v399 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(1u32 as u32))));
											v402 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v399), 1);
											v405 = add64(v396, sx64(v402));
											v406 = cne_r(v253, splat(268435455u32 as u32));
											v409 = and_r(v406, cne_r(v253, splat(268435454u32 as u32)));
											v410 = and_r(v381, v409);
											v411 = any(&v410);
											if v411 {
												v414 = add_r(splat(5u32 as u32), v174);
												v418 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v414.0[r], v410.0[r]) }]);
												v419 = i6c2029adf23c09f0(cx, fp.wrapping_add(33280), v410, v82, v418);
												v420 = v419;
												(v438, v439) = (v410, 0u32);
												'l39: loop {
													'b57: {
														v440 = any(&v438);
														if v440 {
															v448 = clt_r(splat(v439 as u32), v203);
															v449 = and_r(v438, v448);
															v450 = any(&v449);
															if v450 {
																v453 = v420;
																v454 = i2523a19d0d84501e(cx, fp.wrapping_add(33280), v449, v82, v136, v139, v142, v145, v204, v148, v122, v198, v439);
																id27ae349c07e5457(cx, fp.wrapping_add(33280), v449, v453, v253, splat(v439 as u32), v454);
																v456 = bic_r(v449, v380);
																v457 = any(&v456);
																if v457 {
																	v460 = v439.wrapping_add(1u32);
																	(v438, v439) = (v456, v460);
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
														v442 = bic_r(v410, v380);
														v443 = v231;
														v444 = and_r(v442, v443);
														v445 = any(&v444);
														if v445 {
															v463 = v420;
															v464 = i8991ce3ddc2df8f9(cx, fp.wrapping_add(33280), v444, v82, v136, v145, v204, v148, v122);
															id27ae349c07e5457(cx, fp.wrapping_add(33280), v444, v463, v253, v203, v464);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v468 = v420;
													v470 = eq64(v396, splat64((0i64 as i64) as u64));
													v471 = bic_r(v442, v470);
													v472 = bsl_r(v471, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v474 = lda_u64_o(add64(v468, splat64(600u64 as u64)), v442);
													sta_u32_o(add64(v468, add64(v474, mul64(splat64(4u64 as u64), cat_w(v253, R([vdupq_n_u32(0); 1]))))), v442, v472);
													i948b97ef9e5f788d(cx, fp.wrapping_add(34816), v442, v468, v253, v472);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v425 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(3u32 as u32))));
										v428 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v425), 1);
										v429 = eq64(v396, v405);
										v432 = orr_r(v429, ceq_r(v428, splat(268435455u32 as u32)));
										v433 = and_r(v381, v432);
										v434 = orr_r(v380, v433);
										v435 = bic_r(v381, v434);
										v436 = any(&v435);
										if v436 {
											'b71: {
												v483 = ie092b24b04dc261c(cx, fp.wrapping_add(35328), v435, splat64(v136 as u64), v145, splat64(v148 as u64), v122, v170);
												v487 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v483), splat(4u32 as u32))));
												v490 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v435, v487), 1);
												v492 = add_r(splat(5u32 as u32), and_r(v490, splat(7)));
												v496 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v492.0[r], v435.0[r]) }]);
												v497 = i6c2029adf23c09f0(cx, fp.wrapping_add(33280), v435, v82, v496);
												v498 = v497;
												v500 = lt64s(splat64((0i64 as i64) as u64), v396);
												v501 = and_r(v435, v500);
												v502 = any(&v501);
												if v502 {
													(v513, v514) = (v501, 0u32);
													'l70: loop {
														'b91: {
															v515 = any(&v513);
															if v515 {
																v533 = clt_r(splat(v514 as u32), v203);
																v534 = and_r(v513, v533);
																v535 = any(&v534);
																if v535 {
																	v538 = v498;
																	v539 = i2523a19d0d84501e(cx, fp.wrapping_add(33280), v534, v82, v136, v139, v142, v145, v204, v148, v122, v198, v514);
																	id27ae349c07e5457(cx, fp.wrapping_add(33280), v534, v538, v428, splat(v514 as u32), v539);
																	v541 = bic_r(v534, v434);
																	v542 = any(&v541);
																	if v542 {
																		v545 = v514.wrapping_add(1u32);
																		(v513, v514) = (v541, v545);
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
														v517 = bic_r(v501, v434);
														v518 = v498;
														id27ae349c07e5457(cx, fp.wrapping_add(33280), v517, v518, v428, v203, v396);
														v521 = lda_u64_o(add64(v518, splat64(600u64 as u64)), v517);
														sta_u32_o(add64(v518, add64(v521, mul64(splat64(4u64 as u64), cat_w(v428, R([vdupq_n_u32(0); 1]))))), v517, splat((-1i64 as i32) as u32));
														i948b97ef9e5f788d(cx, fp.wrapping_add(34816), v517, v518, v428, splat((-1i64 as i32) as u32));
														v530 = bsl_r(v517, add_r(v428, splat(1u32 as u32)), v428);
														v507 = v530;
														break 'b71;
													}
												} else {
													v507 = v428;
													break 'b71;
												}
											}
											'b93: {
												v509 = lt64s(splat64((0i64 as i64) as u64), v405);
												v510 = and_r(v435, v509);
												v511 = any(&v510);
												if v511 {
													(v552, v553) = (v510, 0u32);
													'l92: loop {
														'b106: {
															v554 = any(&v552);
															if v554 {
																v570 = clt_r(splat(v553 as u32), v203);
																v571 = and_r(v552, v570);
																v572 = any(&v571);
																if v572 {
																	v575 = v498;
																	v576 = i2523a19d0d84501e(cx, fp.wrapping_add(33280), v571, v82, v136, v139, v142, v145, v204, v148, v122, v198, v553);
																	id27ae349c07e5457(cx, fp.wrapping_add(33280), v571, v575, v507, splat(v553 as u32), v576);
																	v578 = bic_r(v571, v434);
																	v579 = any(&v578);
																	if v579 {
																		v582 = v553.wrapping_add(1u32);
																		(v552, v553) = (v578, v582);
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
														v556 = bic_r(v510, v434);
														v557 = v498;
														id27ae349c07e5457(cx, fp.wrapping_add(33280), v556, v557, v507, v203, v405);
														v560 = lda_u64_o(add64(v557, splat64(600u64 as u64)), v556);
														sta_u32_o(add64(v557, add64(v560, mul64(splat64(4u64 as u64), cat_w(v507, R([vdupq_n_u32(0); 1]))))), v556, splat((1i64 as i32) as u32));
														i948b97ef9e5f788d(cx, fp.wrapping_add(34816), v556, v557, v507, splat((1i64 as i32) as u32));
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v550 = orr_r(v434, v435);
											v385 = v550;
											break 'b31;
										} else {
											v385 = v434;
											break 'b31;
										}
									} else {
										v385 = v380;
										break 'b31;
									}
								} else {
									v385 = v252;
									break 'b31;
								}
							}
							v386 = bic_r(v254, v385);
							v387 = any(&v386);
							if v387 {
								v586 = ceq_r(v253, splat(268435455u32 as u32));
								v587 = and_r(v386, v586);
								v588 = orr_r(v385, v587);
								v589 = bic_r(v386, v588);
								v590 = any(&v589);
								if v590 {
									'b60: {
										v593 = (((v152 as u64)) as *const u32).read_unaligned();
										v597 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v593 as u32), v122), splat(2u32 as u32))));
										v600 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v589, v597), 1);
										v602 = v600;
										v603 = ia4f8ead1515002e4(cx, fp.wrapping_add(33280), v589, v136, v145, v148, v122, v170, v172);
										v604 = i38a61ace11b43fe1(cx, fp.wrapping_add(33280), v589, v82, v136, v139, v142, v145, v204, v148, v151, v122, v198, v603, v170, v172);
										v606 = and_r(v231, splat(if ((v220 != 0u32)) { u32::MAX } else { 0 }));
										v607 = v606;
										v608 = and_r(v589, v607);
										v609 = any(&v608);
										if v609 {
											v612 = fla((fp as u64).wrapping_add(28160), 128);
											v613 = ia9f30eff93866158(cx, fp.wrapping_add(33280), v608, splat64(v82 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v148 as u64), v122, v198, v612);
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v616 = v602;
										v618 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v616.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
										v619 = and_r(v589, v618);
										v620 = any(&v619);
										if v620 {
											'b94: {
												v622 = (((v205 as u64)) as *const u32).read_unaligned();
												v623 = i3da52405010071fc(cx, fp.wrapping_add(33280), v619, v82, v622);
												v624 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v82 as u64) as *const u8, (v624 as u64) as *mut u8, 176);
												v626 = mul_r(splat(8u32 as u32), v173);
												v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v626, splat(2u32 as u32))));
												v631 = add64(splat64(v145 as u64), cat_w(v629, R([vdupq_n_u32(0); 1])));
												v632 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v619, v629), 1);
												v633 = i7215bd733863bf60(cx, fp.wrapping_add(40960), v619, v624, v151, v604, v203, v632);
												v634 = mul_r(splat(8u32 as u32), v253);
												v637 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v637, 1, v619, v173);
												v643 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v643, 1, v619, v633);
												v649 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v649, 1, v619, splat(0u32 as u32));
												v655 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v655, 1, v619, splat(268435455u32 as u32));
												v661 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(4u32 as u32))));
												v663 = add64(splat64(v623 as u64), cat_w(v661, R([vdupq_n_u32(0); 1])));
												v664 = and_r(v619, v607);
												v665 = bic_r(v619, v607);
												v666 = any(&v664);
												if v666 {
													v673 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v664, v629), 1);
													v676 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v626, splat(1u32 as u32))));
													v679 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v664, v676), 1);
													v681 = i961ab401b74f7098(cx, fp.wrapping_add(33280), v664, v82, v673, v633, sub_r(v679, splat(1u32 as u32)));
													v682 = lo::<1, 2>(v681);
													v685 = v682;
													break 'b94;
												} else {
													v685 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v661, 1, v619, bsl_r(v665, splat(0u32 as u32), v685));
												v690 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(5u32 as u32))));
												v692 = add64(splat64(v623 as u64), cat_w(v690, R([vdupq_n_u32(0); 1])));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v690, 1, v619, bsl_r(v665, splat(0u32 as u32), splat(1u32 as u32)));
												v697 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v697, 1, v619, splat(0u32 as u32));
												v703 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v703, 1, v619, splat(0u32 as u32));
												if v666 {
													v708 = (((v208 as u64)) as *const u32).read_unaligned();
													v709 = i3da52405010071fc(cx, fp.wrapping_add(33280), v664, v82, v708);
													v710 = fla((fp as u64).wrapping_add(28160), 128);
													v712 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
													i70020ebcac2888fe(cx, fp.wrapping_add(33280), v664, splat64(v82 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v709 as u64), v174, v710, v203, splat(if false { u32::MAX } else { 0 }), orr_r(v712, add_r(v253, splat(1u32 as u32))));
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v718 = orr_r(v588, v619);
											v669 = v718;
											break 'b87;
										} else {
											v669 = v588;
											break 'b87;
										}
									}
									v670 = bic_r(v589, v669);
									v671 = any(&v670);
									if v671 {
										v720 = add_r(splat(5u32 as u32), v174);
										v724 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v720.0[r], v670.0[r]) }]);
										v725 = i6c2029adf23c09f0(cx, fp.wrapping_add(33280), v670, v82, v724);
										(v728, v729) = (v670, 0u32);
										'l103: loop {
											'b114: {
												v730 = any(&v728);
												if v730 {
													v737 = clt_r(splat(v729 as u32), v203);
													v738 = and_r(v728, v737);
													v739 = any(&v738);
													if v739 {
														v742 = i2523a19d0d84501e(cx, fp.wrapping_add(33280), v738, v82, v136, v139, v142, v145, v204, v148, v122, v198, v729);
														id27ae349c07e5457(cx, fp.wrapping_add(33280), v738, v725, v253, splat(v729 as u32), v742);
														v744 = bic_r(v738, v669);
														v745 = any(&v744);
														if v745 {
															v748 = v729.wrapping_add(1u32);
															(v728, v729) = (v744, v748);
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
												v732 = v231;
												v733 = and_r(v670, v732);
												v734 = any(&v733);
												if v734 {
													v754 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v604), splat(2u32 as u32))));
													v757 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v733, v754), 1);
													id27ae349c07e5457(cx, fp.wrapping_add(33280), v733, v725, v253, v203, cat_w(sub_r(splat(4294967295u32 as u32), v757), R([vdupq_n_u32(0); 1])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v764 = lda_u64_o(add64(v725, splat64(600u64 as u64)), v670);
												sta_u32_o(add64(v725, add64(v764, mul64(splat64(4u64 as u64), cat_w(v253, R([vdupq_n_u32(0); 1]))))), v670, v616);
												i948b97ef9e5f788d(cx, fp.wrapping_add(34816), v670, v725, v253, v616);
												v772 = and_r(v670, v607);
												v773 = any(&v772);
												if v773 {
													v775 = (((v208 as u64)) as *const u32).read_unaligned();
													v776 = i3da52405010071fc(cx, fp.wrapping_add(33280), v772, v82, v775);
													v777 = fla((fp as u64).wrapping_add(28160), 128);
													v778 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v82 as u64) as *const u8, (v778 as u64) as *mut u8, 176);
													v783 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
													v786 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v772, v783), 1);
													v787 = i7215bd733863bf60(cx, fp.wrapping_add(40960), v772, v778, v151, v604, v203, v786);
													v788 = cne_r(v787, splat(4294967295u32 as u32));
													v789 = R([{ let r = 0usize; vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
													i70020ebcac2888fe(cx, fp.wrapping_add(33280), v772, splat64(v82 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v776 as u64), v174, v777, v203, v788, orr_r(v789, add_r(v253, splat(1u32 as u32))));
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v797 = and_r(v606, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v616.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v798 = and_r(v670, v797);
											v799 = any(&v798);
											if v799 {
												v801 = (((v208 as u64)) as *const u32).read_unaligned();
												v802 = i3da52405010071fc(cx, fp.wrapping_add(33280), v798, v82, v801);
												v803 = (((v205 as u64)) as *const u32).read_unaligned();
												v804 = i3da52405010071fc(cx, fp.wrapping_add(33280), v798, v82, v803);
												v806 = (((v804.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												id47d9061ca918a15(cx, fp.wrapping_add(33280), v798, splat64(v802 as u64), splat(v806 as u32), v174, v725, v253);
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

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d4c614987f5908(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: R<2>;
	let mut v295: u64;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v252: R<2>;
	let mut v296: u64;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v292: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v32 = i6ccf5c3da8ddbbf8(cx, fp.wrapping_add(4096), v1, a0, a2);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = ia5c404f99ffffcb7(cx, fp.wrapping_add(4096), v34, a0, a1, a2, a3);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v1, v40);
		v43 = any(&v42);
		if v43 {
			'b9: {
				v45 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v42, a0, a2);
				v48 = cne_r(and_r(v45, splat(65535u32 as u32)), splat(21u32 as u32));
				v49 = and_r(v42, v48);
				v50 = any(&v49);
				if v50 {
					sta_u32(a3, v49, a2);
					v56 = bsl_r(v49, splat(4u32 as u32), v41);
					v57 = orr_r(v40, v49);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v40, v41);
					break 'b9;
				}
			}
			v62 = bic_r(v42, v60);
			v63 = any(&v62);
			if v63 {
				v65 = add64(a0, splat64(8u64 as u64));
				v66 = lda_u64(v65, v62);
				v67 = add64(a0, splat64(40u64 as u64));
				v68 = lda_u64(v65, v62);
				v69 = i9e8849058cc88756(cx, fp.wrapping_add(5120), v62, v66, v67, v68, a2);
				(v72, v73, v74, v75) = (v62, v69, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v86 = cne_r(v73, splat(4294967295u32 as u32));
							v87 = and_r(v72, v86);
							v88 = any(&v87);
							if v88 {
								v91 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v87, a0, v73);
								v96 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v74, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v75, v73), v75);
								v104 = bsl_r(v97, add_r(v74, splat(1u32 as u32)), v74);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = ia8e22944567260cb(cx, fp.wrapping_add(4096), v105, a0, a2, v73);
									(v72, v73, v74, v75) = (v105, v109, v104, v102);
									continue 'l12;
								} else {
									(v78, v79) = (v104, v102);
									break 'b17;
								}
							} else {
								(v78, v79) = (v74, v75);
								break 'b17;
							}
						} else {
							(v78, v79) = (v74, v75);
							break 'b17;
						}
					}
					'b22: {
						v81 = cne_r(v78, splat(1u32 as u32));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(a3, v82, a2);
							v113 = bsl_r(v82, splat(5u32 as u32), v61);
							v114 = orr_r(v60, v82);
							(v117, v118) = (v114, v113);
							break 'b22;
						} else {
							(v117, v118) = (v60, v61);
							break 'b22;
						}
					}
					v119 = bic_r(v62, v117);
					v120 = any(&v119);
					if v120 {
						'b27: {
							v122 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(4096), v119, a0, v79, 29u32);
							v124 = cne_r(v122, splat(4294967295u32 as u32));
							v125 = and_r(v119, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, v79);
								v130 = bsl_r(v125, splat(6u32 as u32), v118);
								v131 = orr_r(v117, v125);
								(v134, v135) = (v131, v130);
								break 'b27;
							} else {
								(v134, v135) = (v117, v118);
								break 'b27;
							}
						}
						v136 = bic_r(v119, v134);
						v137 = any(&v136);
						if v137 {
							'b32: {
								v139 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(4096), v136, a0, a2, 28u32);
								v141 = cne_r(v139, splat(4294967295u32 as u32));
								v142 = and_r(v136, v141);
								v143 = any(&v142);
								if v143 {
									sta_u32(a3, v142, a2);
									v147 = bsl_r(v142, splat(7u32 as u32), v135);
									v148 = orr_r(v134, v142);
									(v151, v152) = (v148, v147);
									break 'b32;
								} else {
									(v151, v152) = (v134, v135);
									break 'b32;
								}
							}
							v153 = bic_r(v136, v151);
							v154 = any(&v153);
							if v154 {
								v156 = fla((fp as u64).wrapping_add(1792), 4);
								v295 = (fp as u64).wrapping_add(1792);
								v157 = i42baf40a18063d8e(cx, fp.wrapping_add(4096), v153, a0, v79, v295, a3);
								v159 = cne_r(v157, splat(4294967295u32 as u32));
								v160 = and_r(v153, v159);
								v161 = bsl_r(v160, v157, v152);
								v162 = orr_r(v151, v160);
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									'b39: {
										v168 = lda_u64(add64(a0, splat64(184u64 as u64)), v163);
										v169 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v170 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i3fbcf534a378aaee(cx, fp.wrapping_add(4096), v163, a1, 0u32, v168, v169, v170, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v172 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(4096), v163, a0, v79, 30u32);
										v174 = cne_r(v172, splat(4294967295u32 as u32));
										v175 = and_r(v163, v174);
										v176 = any(&v175);
										if v176 {
											v179 = if7f217382728dec6(cx, fp.wrapping_add(4096), v175, a0, a1, a2, splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v172, a3);
											v181 = cne_r(v179, splat(4294967295u32 as u32));
											v182 = and_r(v175, v181);
											v183 = bsl_r(v182, v179, v161);
											v184 = orr_r(v162, v182);
											(v187, v188) = (v184, v183);
											break 'b39;
										} else {
											(v187, v188) = (v162, v161);
											break 'b39;
										}
									}
									v189 = bic_r(v163, v187);
									v190 = any(&v189);
									if v190 {
										v192 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(4096), v189, a0, a2, 27u32);
										v194 = ceq_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v189, v194);
										v196 = bsl_r(v195, splat(4294967295u32 as u32), v188);
										v197 = orr_r(v187, v195);
										v198 = bic_r(v189, v197);
										v199 = any(&v198);
										if v199 {
											'b46: {
												v202 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v198, a0, v192);
												v205 = cne_r(and_r(v202, splat(65535u32 as u32)), splat(23u32 as u32));
												v206 = and_r(v198, v205);
												v207 = any(&v206);
												if v207 {
													sta_u32(a3, v206, v192);
													v211 = bsl_r(v206, splat(8u32 as u32), v196);
													v212 = orr_r(v197, v206);
													(v215, v216) = (v212, v211);
													break 'b46;
												} else {
													(v215, v216) = (v197, v196);
													break 'b46;
												}
											}
											v217 = bic_r(v198, v215);
											v218 = any(&v217);
											if v218 {
												v220 = lda_u64(v65, v217);
												v221 = lda_u64(v65, v217);
												v222 = i9e8849058cc88756(cx, fp.wrapping_add(5120), v217, v220, v67, v221, v192);
												(v225, v226, v227, v228, v229) = (v217, v222, v215, splat((0i64 as i32) as u32), v216);
												'l49: loop {
													'b54: {
														v230 = any(&v225);
														if v230 {
															v238 = cne_r(v226, splat(4294967295u32 as u32));
															v239 = and_r(v225, v238);
															v240 = any(&v239);
															if v240 {
																'b59: {
																	v243 = i612a28acdb7d7cab(cx, fp.wrapping_add(4096), v239, a0, v226);
																	v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
																	v246 = and_r(v239, v245);
																	v247 = bic_r(v239, v246);
																	v248 = bic_r(v247, v227);
																	v249 = any(&v248);
																	if v249 {
																		v252 = fla((fp as u64).wrapping_add(3072), 4);
																		v296 = (fp as u64).wrapping_add(3072);
																		v253 = i84fe0dcbbe7cae56(cx, fp.wrapping_add(4096), v248, a0, a1, a2, v228, splat((-1i64 as i32) as u32), v226, v296, a3);
																		v255 = cne_r(v253, splat(4294967295u32 as u32));
																		v256 = and_r(v248, v255);
																		v257 = bsl_r(v256, v253, v229);
																		v258 = orr_r(v227, v256);
																		v259 = bic_r(v248, v258);
																		v260 = any(&v259);
																		if v260 {
																			'b64: {
																				v269 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																				v271 = cne_r(v269, splat(4294967295u32 as u32));
																				v272 = and_r(v259, v271);
																				v273 = any(&v272);
																				if v273 {
																					v276 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																					v277 = i2db654ad8f9d3dcf(cx, fp.wrapping_add(4096), v272, a0, a1, a2, v228, v276, a3);
																					v279 = cne_r(v277, splat(4294967295u32 as u32));
																					v280 = and_r(v272, v279);
																					v281 = bsl_r(v280, v277, v257);
																					v282 = orr_r(v258, v280);
																					(v285, v286) = (v282, v281);
																					break 'b64;
																				} else {
																					(v285, v286) = (v258, v257);
																					break 'b64;
																				}
																			}
																			v287 = bic_r(v259, v246);
																			v288 = bic_r(v287, v285);
																			v290 = bsl_r(v288, add_r(v228, splat((1i64 as i32) as u32)), v228);
																			(v263, v264, v265) = (v285, v290, v286);
																			break 'b59;
																		} else {
																			(v263, v264, v265) = (v258, v228, v257);
																			break 'b59;
																		}
																	} else {
																		(v263, v264, v265) = (v227, v228, v229);
																		break 'b59;
																	}
																}
																v266 = bic_r(v239, v263);
																v267 = any(&v266);
																if v267 {
																	v292 = ia8e22944567260cb(cx, fp.wrapping_add(4096), v266, a0, v192, v226);
																	(v225, v226, v227, v228, v229) = (v266, v292, v263, v264, v265);
																	continue 'l49;
																} else {
																	(v232, v233) = (v263, v265);
																	break 'b54;
																}
															} else {
																(v232, v233) = (v227, v229);
																break 'b54;
															}
														} else {
															(v232, v233) = (v227, v229);
															break 'b54;
														}
													}
													v234 = bic_r(v217, v232);
													v235 = bsl_r(v234, splat(4294967295u32 as u32), v233);
													v53 = v235;
													break 'b8;
												}
											} else {
												v53 = v216;
												break 'b8;
											}
										} else {
											v53 = v196;
											break 'b8;
										}
									} else {
										v53 = v188;
										break 'b8;
									}
								} else {
									v53 = v161;
									break 'b8;
								}
							} else {
								v53 = v152;
								break 'b8;
							}
						} else {
							v53 = v135;
							break 'b8;
						}
					} else {
						v53 = v118;
						break 'b8;
					}
				}
			} else {
				v53 = v61;
				break 'b8;
			}
		} else {
			v53 = v41;
			break 'b8;
		}
	}
	return v53;
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97deb0b2daf68b5d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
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
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v17);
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
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v35);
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

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97edfed9e4ded1ff(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i15b604dd42a5bc1a(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i4779da3d6f952a06(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i53622cd836708393(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i2aa807e9e9caceba(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97f59914c799b9c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v34: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v57: R<1>;
	let mut v62: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v66: R<1>;
	v0 = k;
	v94 = fla((fp as u64).wrapping_add(0), 4);
	v95 = (fp as u64).wrapping_add(0);
	v97 = add64(v94, splat64(a0.wrapping_sub(v95) as u64));
	v10 = mul_r(a4, splat(16u32 as u32));
	v12 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v10); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v10);
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), a4);
	v19 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v21 = add_r(v12, sub_r(a5, v14));
	v24 = clt_r(sub_r(a3, v12), v10);
	v25 = bic_r(v0, v24);
	v27 = bsl_r(v25, add_r(v12, v10), a3);
	(v29, v30, v31) = (v0, v12, v21);
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v37 = clt_r(v30, v27);
				v38 = and_r(v29, v37);
				v39 = any(&v38);
				if v39 {
					'b10: {
						v43 = ceq_r(v30, v14);
						v44 = and_r(v38, v43);
						v45 = bic_r(v38, v44);
						v46 = any(&v45);
						if v46 {
							v51 = clt_r(sub_r(v27, v30), a4);
							v52 = bic_r(v45, v51);
							v54 = bsl_r(v52, add_r(v30, a4), v27);
							(v59, v60, v61) = (v45, v30, v54);
							'l9: loop {
								'b17: {
									v62 = any(&v59);
									if v62 {
										v69 = clt_r(v60, v61);
										v70 = and_r(v59, v69);
										v71 = any(&v70);
										if v71 {
											v76 = add_r(v60, R([{ let r = 0usize; vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v70);
											v82 = i828db363b0504e77(cx, fp.wrapping_add(5120), v70, a0, v81, v19);
											v83 = v82;
											v84 = and_r(v70, v83);
											v85 = bic_r(v70, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v60);
											v88 = bsl_r(v85, v76, v61);
											(v59, v60, v61) = (v70, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v66 = bsl_r(v45, add_r(v31, sub_r(v60, v30)), v31);
								v57 = v66;
								break 'b10;
							}
						} else {
							v57 = v31;
							break 'b10;
						}
					}
					if v39 {
						v91 = add_r(v30, a4);
						(v29, v30, v31) = (v38, v91, v57);
						continue 'l1;
					} else {
						v34 = v57;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		return v34;
	}
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i985f3ab309e5e128(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(34816);
								ief93e876a038bd56(cx, fp.wrapping_add(46592), v114, v145, v141, v144, true);
								v149 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 216);
								v152 = (((v147.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v114, splat(v152 as u32), v84);
								v154 = fla((fp as u64).wrapping_add(41728), 64);
								v155 = v141.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = i3da52405010071fc(cx, fp.wrapping_add(46592), v114, v145, v156);
								v158 = v152;
								v159 = (fp as u64).wrapping_add(43776);
								i2aad52c6f8475174(cx, fp.wrapping_add(46592), v114, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								cpy(at((fp as u64).wrapping_add(41728), iota(0), 64), [(v159 as u64); 8], &v114, 64);
								v164 = (((v155 as u64)) as *const u32).read_unaligned();
								v165 = i3da52405010071fc(cx, fp.wrapping_add(46592), v114, v145, v164);
								(v168, v169) = (v158, v153);
								break 'b25;
							} else {
								(v168, v169) = (v45, v84);
								break 'b25;
							}
						}
						v171 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v168 as u32)))[first(&v62) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v62, v91, v171);
						if v63 {
							v174 = v83.wrapping_add(1u32);
							if v63 {
								if ((v174 < v48)) {
									(v83, v84) = (v174, v169);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `sk_page_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9871bcde0b7d44e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v70: R<1>;
	'b5: {
		v5 = k;
		v16 = a0.wrapping_add(24u64);
		v17 = (((v16 as u64)) as *const i64).read_unaligned();
		v19 = lt64s(a1, splat64(v17 as u64));
		v20 = and_r(v5, v19);
		v21 = bic_r(v5, v20);
		v22 = a1;
		v23 = (((base_on(&v21, (v16 as u64)) as u64)) as *const i64).read_unaligned();
		v25 = sub64(v22, splat64(((v23 as u64)) as u64));
		v27 = lt64(v25, splat64(4096u64 as u64));
		v28 = bic_r(v21, v27);
		v31 = bsl_r(v21, bsl_r(v28, splat(4294967295u32 as u32), (lo::<1, 2>(v25))), splat(4294967295u32 as u32));
		v33 = ceq_r(v31, splat(4294967295u32 as u32));
		v34 = and_r(v5, v33);
		v35 = bic_r(v5, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = a0.wrapping_add(2384u64);
				v41 = add64(splat64(v38 as u64), mul64(cat_w(v31, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v42 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v31.0[r], v35.0[r]) }]);
				v43 = cat_w(v42, R([vdupq_n_u32(0); 1]));
				v45 = eq64(v43, splat64(0u64 as u64));
				v46 = and_r(v35, v45);
				v47 = any(&v46);
				if v47 {
					v52 = a0.wrapping_add(32u64);
					v53 = (((v52 as u64)) as *const u64).read_unaligned();
					(((v52 as u64)) as *mut u64).write_unaligned(v53.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v58 = a0.wrapping_add(40u64);
			v60 = mul64(mul64(splat64(2u64 as u64), v43), splat64(a2 as u64));
			v62 = add64(v60, splat64(a2.wrapping_mul(a2) as u64));
			v63 = (((v58 as u64)) as *const u64).read_unaligned();
			(((v58 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v63 as u64), v62))[last(&v35)] as u64));
			v66 = (a2 as u32);
			v67 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v31.0[r], v35.0[r]) }]);
			{ let i = words1(v31); stj_u32(v35, add_r(v67, splat(v66 as u32)), |j| ((0u64.wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v70 = bsl_r(v35, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v50 = v70;
			break 'b5;
		} else {
			v50 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v50;
}

/// `po_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9874ed59ed572735(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	v0 = k;
	v5 = lda_u64(a1, v0);
	v6 = add64(a1, splat64(72u64 as u64));
	v7 = lda_u64(a1, v0);
	v8 = i99bb09bf86fb25f8(cx, fp.wrapping_add(11776), v0, a0, v7, v6, a2);
	v9 = ibb2f50613f149b10(cx, fp.wrapping_add(11776), v0, a0, v5, v6, v8);
	return v9;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i987c56b034ed972e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v34: u32;
	'b3: {
		v1 = k;
		v11 = id4e17697a9b298c6(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = (v11.wrapping_shr(32u64 as u32) as u32);
		v14 = (v11 as u32);
		if ((v14 == 4294967295u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v18 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(3072), v1, a0, v13, 0u32, 4u32);
			v19 = (v18 as u32);
			if ((1u32 <= v14)) {
				(v24, v25) = (1u32, v19);
				'l6: loop {
					v28 = idbb54622762ab9c5(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v13, v24, 1u32, 2u32, a3.wrapping_sub(v14).wrapping_add(v24));
					v29 = v25.wrapping_add(v28);
					v30 = any(&v1);
					if v30 {
						v34 = v24.wrapping_add(1u32);
						if v30 {
							if ((v34 <= v14)) {
								(v24, v25) = (v34, v29);
								continue 'l6;
							} else {
								v22 = v29;
								break 'b3;
							}
						} else {
							v22 = v29;
							break 'b3;
						}
					} else {
						v22 = v29;
						break 'b3;
					}
				}
			} else {
				v22 = v19;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9883fcf562fb583c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v36: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: i64;
	let mut v155: i64;
	let mut v156: i64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v238: u64;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v273: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v32 = id5a1d757f0163a7e(cx, fp.wrapping_add(4096), v1, a0, a2);
		if v32 {
			v34 = i038c23bb1c1d1333(cx, fp.wrapping_add(4096), v1, a0, a1, a2, a3);
			v40 = v34;
			break 'b3;
		} else {
			'b6: {
				v36 = i42d1de24a180e8d0(cx, fp.wrapping_add(5120), v1, a0, a2);
				if ((((v36 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v45, v46, v47) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v45, v46, v47) = (v1, v6, v15);
					break 'b6;
				}
			}
			v48 = any(&v45);
			if v48 {
				v50 = a0.wrapping_add(8u64);
				v51 = (((v50 as u64)) as *const u64).read_unaligned();
				v52 = a0.wrapping_add(40u64);
				v53 = (((v50 as u64)) as *const u64).read_unaligned();
				v54 = i049f69f88a8cec57(cx, fp.wrapping_add(5120), v45, v51, v52, v53, splat(a2 as u32));
				(v57, v58, v59, v60) = (v45, v54, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v61 = any(&v57);
						if v61 {
							v72 = cne_r(v58, splat(4294967295u32 as u32));
							v73 = and_r(v57, v72);
							v74 = any(&v73);
							if v74 {
								v77 = i590516cbf26cc25d(cx, fp.wrapping_add(5120), v73, a0, v58);
								v82 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v77, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v83 = and_r(v73, v82);
								v85 = ceq_r(v59, splat(0u32 as u32));
								v86 = bic_r(v83, v85);
								v88 = bsl_r(v83, bsl_r(v86, v60, v58), v60);
								v90 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
								v91 = bic_r(v73, v46);
								v92 = any(&v91);
								if v92 {
									v95 = i7e94f090802cf059(cx, fp.wrapping_add(4096), v91, a0, a2, v58);
									(v57, v58, v59, v60) = (v91, v95, v90, v88);
									continue 'l9;
								} else {
									(v63, v64) = (v90, v88);
									break 'b14;
								}
							} else {
								(v63, v64) = (v59, v60);
								break 'b14;
							}
						} else {
							(v63, v64) = (v59, v60);
							break 'b14;
						}
					}
					'b19: {
						v65 = bic_r(v45, v46);
						v67 = cne_r(v63, splat(1u32 as u32));
						v68 = and_r(v65, v67);
						v69 = any(&v68);
						if v69 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v99 = bsl_r(v68, splat(5u32 as u32), splat(v47 as u32));
							v100 = orr_r(v46, v68);
							(v103, v104) = (v100, v99);
							break 'b19;
						} else {
							(v103, v104) = (v46, splat(v47 as u32));
							break 'b19;
						}
					}
					v105 = bic_r(v65, v103);
					v106 = any(&v105);
					if v106 {
						'b24: {
							v108 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(4096), v105, a0, v64, 29u32);
							v110 = cne_r(v108, splat(4294967295u32 as u32));
							v111 = and_r(v105, v110);
							v112 = any(&v111);
							if v112 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v64)[last(&v111)] as u32));
								v116 = bsl_r(v111, splat(6u32 as u32), v104);
								v117 = orr_r(v103, v111);
								(v120, v121) = (v117, v116);
								break 'b24;
							} else {
								(v120, v121) = (v103, v104);
								break 'b24;
							}
						}
						v122 = bic_r(v105, v120);
						v123 = any(&v122);
						if v123 {
							'b29: {
								v125 = id31f725f6446e72c(cx, fp.wrapping_add(4096), v122, a0, a2, 28u32);
								v127 = cne_r(v125, splat(4294967295u32 as u32));
								v128 = and_r(v122, v127);
								v129 = any(&v128);
								if v129 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v133 = bsl_r(v128, splat(7u32 as u32), v121);
									v134 = orr_r(v120, v128);
									(v137, v138) = (v134, v133);
									break 'b29;
								} else {
									(v137, v138) = (v120, v121);
									break 'b29;
								}
							}
							v139 = bic_r(v122, v137);
							v140 = any(&v139);
							if v140 {
								v142 = (fp as u64).wrapping_add(1792);
								v143 = if0ab070cb6b9239b(cx, fp.wrapping_add(4096), v139, splat64(a0 as u64), v64, v142, splat64(a3 as u64));
								v145 = cne_r(v143, splat(4294967295u32 as u32));
								v146 = and_r(v139, v145);
								v147 = bsl_r(v146, v143, v138);
								v148 = orr_r(v137, v146);
								v149 = bic_r(v139, v148);
								v150 = any(&v149);
								if v150 {
									'b36: {
										v154 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
										v155 = (a2 as i64);
										v156 = (((v142 as u64)) as *const i64).read_unaligned();
										ia4a4b2b205cd6cd7(cx, fp.wrapping_add(4096), v149, a1, 0u32, splat64(v154 as u64), splat64(v155 as u64), splat64(v156 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v158 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(4096), v149, a0, v64, 30u32);
										v160 = cne_r(v158, splat(4294967295u32 as u32));
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = i8b4d73f419f55771(cx, fp.wrapping_add(4096), v161, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v158, a3);
											v167 = cne_r(v165, splat(4294967295u32 as u32));
											v168 = and_r(v161, v167);
											v169 = bsl_r(v168, v165, v147);
											v170 = orr_r(v148, v168);
											(v173, v174) = (v170, v169);
											break 'b36;
										} else {
											(v173, v174) = (v148, v147);
											break 'b36;
										}
									}
									v175 = bic_r(v149, v173);
									v176 = any(&v175);
									if v176 {
										v178 = id31f725f6446e72c(cx, fp.wrapping_add(4096), v175, a0, a2, 27u32);
										v180 = ceq_r(v178, splat(4294967295u32 as u32));
										v181 = and_r(v175, v180);
										v182 = bsl_r(v181, splat(4294967295u32 as u32), v174);
										v183 = orr_r(v173, v181);
										v184 = bic_r(v175, v183);
										v185 = any(&v184);
										if v185 {
											'b43: {
												v188 = i590516cbf26cc25d(cx, fp.wrapping_add(5120), v184, a0, v178);
												v191 = cne_r(and_r(v188, splat(65535u32 as u32)), splat(23u32 as u32));
												v192 = and_r(v184, v191);
												v193 = any(&v192);
												if v193 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v178)[last(&v192)] as u32));
													v197 = bsl_r(v192, splat(8u32 as u32), v182);
													v198 = orr_r(v183, v192);
													(v201, v202) = (v198, v197);
													break 'b43;
												} else {
													(v201, v202) = (v183, v182);
													break 'b43;
												}
											}
											v203 = bic_r(v184, v201);
											v204 = any(&v203);
											if v204 {
												v206 = (((v50 as u64)) as *const u64).read_unaligned();
												v207 = (((v50 as u64)) as *const u64).read_unaligned();
												v208 = i049f69f88a8cec57(cx, fp.wrapping_add(5120), v203, v206, v52, v207, v178);
												(v211, v212, v213, v214, v215) = (v203, v208, v201, splat((0i64 as i32) as u32), v202);
												'l46: loop {
													'b51: {
														v216 = any(&v211);
														if v216 {
															v224 = cne_r(v212, splat(4294967295u32 as u32));
															v225 = and_r(v211, v224);
															v226 = any(&v225);
															if v226 {
																'b56: {
																	v229 = i7b17fcc36d78b324(cx, fp.wrapping_add(4096), v225, a0, v212);
																	v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
																	v232 = and_r(v225, v231);
																	v233 = bic_r(v225, v232);
																	v234 = bic_r(v233, v213);
																	v235 = any(&v234);
																	if v235 {
																		v238 = (fp as u64).wrapping_add(3072);
																		v239 = iab5a8832b20861a0(cx, fp.wrapping_add(4096), v234, a0, a1, splat(a2 as u32), v214, splat((-1i64 as i32) as u32), v212, v238, a3);
																		v241 = cne_r(v239, splat(4294967295u32 as u32));
																		v242 = and_r(v234, v241);
																		v243 = bsl_r(v242, v239, v215);
																		v244 = orr_r(v213, v242);
																		v245 = bic_r(v234, v244);
																		v246 = any(&v245);
																		if v246 {
																			'b61: {
																				v255 = (((v238 as u64)) as *const u32).read_unaligned();
																				if ((v255 != 4294967295u32)) {
																					v259 = (((v238 as u64)) as *const u32).read_unaligned();
																					v260 = i4e3a964f67a4f5ed(cx, fp.wrapping_add(4096), v245, a0, a1, splat(a2 as u32), v214, splat(v259 as u32), a3);
																					v262 = cne_r(v260, splat(4294967295u32 as u32));
																					v263 = and_r(v245, v262);
																					v264 = bsl_r(v263, v260, v243);
																					v265 = orr_r(v244, v263);
																					v266 = bic_r(v245, v265);
																					(v269, v270, v271) = (v266, v265, v264);
																					break 'b61;
																				} else {
																					(v269, v270, v271) = (v245, v244, v243);
																					break 'b61;
																				}
																			}
																			v273 = bsl_r(v269, add_r(v214, splat((1i64 as i32) as u32)), v214);
																			(v249, v250, v251) = (v270, v273, v271);
																			break 'b56;
																		} else {
																			(v249, v250, v251) = (v244, v214, v243);
																			break 'b56;
																		}
																	} else {
																		(v249, v250, v251) = (v213, v214, v215);
																		break 'b56;
																	}
																}
																v252 = bic_r(v225, v249);
																v253 = any(&v252);
																if v253 {
																	v275 = ic19e40956e685d46(cx, fp.wrapping_add(4096), v252, a0, v178, v212);
																	(v211, v212, v213, v214, v215) = (v252, v275, v249, v250, v251);
																	continue 'l46;
																} else {
																	(v218, v219) = (v249, v251);
																	break 'b51;
																}
															} else {
																(v218, v219) = (v213, v215);
																break 'b51;
															}
														} else {
															(v218, v219) = (v213, v215);
															break 'b51;
														}
													}
													v220 = bic_r(v203, v218);
													v221 = bsl_r(v220, splat(4294967295u32 as u32), v219);
													v40 = v221;
													break 'b3;
												}
											} else {
												v40 = v202;
												break 'b3;
											}
										} else {
											v40 = v182;
											break 'b3;
										}
									} else {
										v40 = v174;
										break 'b3;
									}
								} else {
									v40 = v147;
									break 'b3;
								}
							} else {
								v40 = v138;
								break 'b3;
							}
						} else {
							v40 = v121;
							break 'b3;
						}
					} else {
						v40 = v104;
						break 'b3;
					}
				}
			} else {
				v40 = splat(v47 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989b229ce01fa065(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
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
	let mut v48: R<1>;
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
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9956ea2efa0fd20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(v13)[first(&v36) & 7] as u32);
			v39 = (words1(a2)[first(&v36) & 7] as u32);
			v40 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `po_range`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99899e0aa09f29cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v315: u64;
	let mut v316: R<2>;
	let mut v13: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v317: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v318: u64;
	let mut v59: R<2>;
	let mut v319: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v160: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v310: u32;
	let mut v171: R<2>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v187: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v196: R<1>;
	let mut v198: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v244: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v251: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v285: R<1>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v292: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	'b3: {
		v5 = k;
		v313 = fla((fp as u64).wrapping_add(0), 4);
		v314 = (fp as u64).wrapping_add(0);
		v315 = a4.wrapping_sub(v314);
		v316 = add64(v313, splat64(v315 as u64));
		v13 = 0u32;
		v23 = lda_u64(a1, v5);
		v24 = add64(a1, splat64(72u64 as u64));
		v25 = lda_u64(a1, v5);
		v26 = i99bb09bf86fb25f8(cx, fp.wrapping_add(15360), v5, a0, v25, v24, a2);
		v27 = ia7e5954ddc70b626(cx, fp.wrapping_add(15360), v5, a0, v23, v24, v26);
		v28 = v27;
		v29 = and_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i8c335ac4d36875c3(cx, fp.wrapping_add(15360), v29, a0, a1, a2, a3);
			v34 = bsl_r(v29, ceq_r(v32, splat(1u32 as u32)), v27);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v27;
			break 'b3;
		}
	}
	'b6: {
		v38 = id505a6f24ad46ee3(cx, fp.wrapping_add(15360), v5, a0, a1, a2);
		v40 = orr_r(ceq_r(v38, R([vdupq_n_u32(0); 1])), v37);
		v41 = v40;
		v42 = bic_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			v45 = fla((fp as u64).wrapping_add(11776), 4);
			v317 = (fp as u64).wrapping_add(11776);
			v46 = i1a65e28d36943e70(cx, fp.wrapping_add(15360), v42, a0, a1, a2, a3, v317);
			v47 = R([{ let r = 0usize; vpopcntq_u32(v46.0[r]) }]);
			v49 = bsl_r(v42, cgt_r(v47, splat(2u32 as u32)), v40);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v40;
			break 'b6;
		}
	}
	'b11: {
		v53 = v52;
		v54 = and_r(v5, v53);
		v55 = bic_r(v5, v54);
		v56 = any(&v55);
		if v56 {
			'b12: {
				v58 = fla((fp as u64).wrapping_add(12032), 4);
				v318 = (fp as u64).wrapping_add(12032);
				v59 = fla((fp as u64).wrapping_add(12288), 4);
				v319 = (fp as u64).wrapping_add(12288);
				v60 = i619b279d80c73ed9(cx, fp.wrapping_add(15360), v55, a0, a1, a2, v318, v319);
				v61 = ceq_r(v60, splat(4294967295u32 as u32));
				v62 = v61;
				v63 = bic_r(v55, v62);
				v64 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v65 = ceq_r(v64, splat(4294967295u32 as u32));
				v66 = v65;
				v67 = and_r(v63, v66);
				v68 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v71 = orr_r(v61, and_r(v65, ceq_r(v68, splat(4294967295u32 as u32))));
				v72 = v71;
				v73 = bic_r(v55, v72);
				v74 = any(&v73);
				if v74 {
					v79 = i44536233ca7d6751(cx, fp.wrapping_add(15360), v73, a0, a1, a2);
					v80 = bsl_r(v73, v79, v71);
					v83 = v80;
					break 'b12;
				} else {
					v83 = v71;
					break 'b12;
				}
			}
			v84 = v83;
			v85 = and_r(v55, v84);
			v86 = orr_r(v54, v85);
			v87 = bic_r(v55, v86);
			v88 = any(&v87);
			if v88 {
				(v92, v93, v94, v95) = (v87, 0u32, v86, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v96 = any(&v92);
						if v96 {
							v104 = lda_u32(add64(a1, splat64(52u64 as u64)), v92);
							v106 = clt_r(splat(v93 as u32), v104);
							v107 = and_r(v92, v106);
							v108 = any(&v107);
							if v108 {
								'b23: {
									v111 = (v93 as u64);
									v114 = ne64(and_r(shr64(a3, (v111 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v115 = v114;
									v116 = bic_r(v107, v115);
									v117 = any(&v116);
									if v117 {
										v120 = i9874ed59ed572735(cx, fp.wrapping_add(15360), v116, a0, a1, splat(v93 as u32));
										v121 = lda_u64(a1, v116);
										v123 = lda_u32(add64(v121, splat64(424u64 as u64)), v116);
										v126 = bsl_r(v116, ne64(v120, cat_w(v123, R([vdupq_n_u32(0); 1]))), v114);
										v129 = v126;
										break 'b23;
									} else {
										v129 = v114;
										break 'b23;
									}
								}
								'b26: {
									v130 = v129;
									v131 = bic_r(v107, v130);
									v132 = any(&v131);
									if v132 {
										v134 = i8a45066202339e2b(cx, fp.wrapping_add(15360), v131, a0, a1, splat(v93 as u32));
										v136 = bsl_r(v131, cne_r(v134, splat(2u32 as u32)), v129);
										v139 = v136;
										break 'b26;
									} else {
										v139 = v129;
										break 'b26;
									}
								}
								'b31: {
									v140 = v139;
									v141 = and_r(v107, v140);
									v142 = bic_r(v107, v141);
									v143 = bic_r(v142, v94);
									v144 = any(&v143);
									if v144 {
										'b33: {
											v146 = i02b9c78cb59251f5(cx, fp.wrapping_add(15360), v143, a0, a1, splat(v93 as u32));
											if v144 {
												(v154, v155) = (splat(if false { u32::MAX } else { 0 }), 2u32);
												'l32: loop {
													'b42: {
														v156 = v154;
														v157 = bic_r(v143, v156);
														v158 = any(&v157);
														if v158 {
															'b45: {
																v171 = lda_u64(a1, v157);
																v175 = (320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v155))) as u64);
																v177 = lda_u32(add64(v171, splat64(v175 as u64)), v157);
																v179 = ne64(cat_w(v177, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																v180 = v179;
																v181 = and_r(v157, v180);
																v182 = any(&v181);
																if v182 {
																	v187 = lda_u64(a1, v181);
																	v189 = lda_u32(add64(v187, splat64(v175 as u64)), v181);
																	v192 = bsl_r(v181, eq64(cat_w(v189, R([vdupq_n_u32(0); 1])), v146), v179);
																	v195 = v192;
																	break 'b45;
																} else {
																	v195 = v179;
																	break 'b45;
																}
															}
															v196 = bsl_r(v157, v195, v154);
															v185 = v196;
															break 'b42;
														} else {
															v185 = v154;
															break 'b42;
														}
													}
													if v144 {
														v198 = v155.wrapping_add(1u32);
														if v144 {
															if ((v198 < 6u32)) {
																(v154, v155) = (v185, v198);
																continue 'l32;
															} else {
																v160 = v185;
																break 'b33;
															}
														} else {
															v160 = v185;
															break 'b33;
														}
													} else {
														v160 = v185;
														break 'b33;
													}
												}
											} else {
												v160 = splat(if false { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v162 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
										v163 = and_r(v143, v162);
										v164 = orr_r(v141, v163);
										v165 = bic_r(v143, v164);
										v166 = bic_r(v165, v94);
										v167 = any(&v166);
										if v167 {
											'b50: {
												v206 = fla((fp as u64).wrapping_add(13568), 8);
												v207 = lda_u64(a1, v166);
												v208 = lda_u64(a1, v166);
												v209 = i99bb09bf86fb25f8(cx, fp.wrapping_add(27648), v166, a0, v208, v24, splat(v93 as u32));
												v210 = i1bbab52e60e51dd6(cx, fp.wrapping_add(27648), v166, a0, v207, v24, v209, splat(0u32 as u32), v206);
												v211 = fla((fp as u64).wrapping_add(13824), 8);
												v212 = lda_u64(a1, v166);
												v213 = lda_u64(a1, v166);
												v214 = i99bb09bf86fb25f8(cx, fp.wrapping_add(27648), v166, a0, v213, v24, splat(v93 as u32));
												v215 = i1bbab52e60e51dd6(cx, fp.wrapping_add(27648), v166, a0, v212, v24, v214, splat(1u32 as u32), v211);
												v216 = ceq_r(v210, splat(1u32 as u32));
												v217 = v216;
												v218 = and_r(v166, v217);
												v219 = any(&v218);
												if v219 {
													'b55: {
														v222 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v223 = ceq_r(v215, splat(4u32 as u32));
														v225 = orr_r(v223, ceq_r(v215, splat(5u32 as u32)));
														v226 = v225;
														v227 = bic_r(v218, v226);
														v228 = any(&v227);
														if v228 {
															'b60: {
																v237 = ceq_r(v215, splat(1u32 as u32));
																v238 = v237;
																v239 = and_r(v227, v238);
																v240 = any(&v239);
																if v240 {
																	v246 = i36990fd5ff1c9535(cx, fp.wrapping_add(27648), v239, a0, a1, v222, a3);
																	v247 = bsl_r(v239, v246, v237);
																	v250 = v247;
																	break 'b60;
																} else {
																	v250 = v237;
																	break 'b60;
																}
															}
															v251 = bsl_r(v227, v250, v225);
															v243 = v251;
															break 'b55;
														} else {
															v243 = v225;
															break 'b55;
														}
													}
													v244 = bsl_r(v218, v243, v216);
													v231 = v244;
													break 'b50;
												} else {
													v231 = v216;
													break 'b50;
												}
											}
											'b61: {
												v232 = v231;
												v233 = and_r(v166, v232);
												v234 = bic_r(v166, v232);
												v235 = any(&v233);
												if v235 {
													v253 = ld64n((fp as u64).wrapping_add(13568) as u64);
													v254 = ibe00b700a6e42d84(cx, fp.wrapping_add(15360), v233, a0, a1, a2, v253, a3);
													v257 = v254;
													break 'b61;
												} else {
													v257 = splat(v13 as u32);
													break 'b61;
												}
											}
											'b66: {
												v258 = bsl_r(v234, splat(4294967295u32 as u32), v257);
												v259 = ceq_r(v258, splat(4294967295u32 as u32));
												v261 = and_r(v259, ceq_r(v215, splat(1u32 as u32)));
												v262 = v261;
												v263 = and_r(v166, v262);
												v264 = any(&v263);
												if v264 {
													'b69: {
														v266 = ld64n((fp as u64).wrapping_add(13568) as u64);
														v267 = ceq_r(v210, splat(4u32 as u32));
														v269 = orr_r(v267, ceq_r(v210, splat(5u32 as u32)));
														v270 = v269;
														v271 = bic_r(v263, v270);
														v272 = any(&v271);
														if v272 {
															'b72: {
																v280 = and_r(v271, v217);
																v281 = any(&v280);
																if v281 {
																	v287 = i36990fd5ff1c9535(cx, fp.wrapping_add(27648), v280, a0, a1, v266, a3);
																	v288 = bsl_r(v280, v287, v216);
																	v291 = v288;
																	break 'b72;
																} else {
																	v291 = v216;
																	break 'b72;
																}
															}
															v292 = bsl_r(v271, v291, v269);
															v284 = v292;
															break 'b69;
														} else {
															v284 = v269;
															break 'b69;
														}
													}
													v285 = bsl_r(v263, v284, v261);
													v275 = v285;
													break 'b66;
												} else {
													v275 = v261;
													break 'b66;
												}
											}
											'b73: {
												v276 = v275;
												v277 = and_r(v166, v276);
												v278 = any(&v277);
												if v278 {
													v294 = ld64n((fp as u64).wrapping_add(13824) as u64);
													v295 = ibe00b700a6e42d84(cx, fp.wrapping_add(15360), v277, a0, a1, a2, v294, a3);
													v296 = bsl_r(v277, v295, v258);
													v299 = v296;
													break 'b73;
												} else {
													v299 = v258;
													break 'b73;
												}
											}
											v301 = cne_r(v299, splat(4294967295u32 as u32));
											v302 = and_r(v166, v301);
											v303 = any(&v302);
											if v303 {
												{ let v = v299; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v315 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v302, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v315 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v306 = bsl_r(v302, splat(v93 as u32), v95);
												v307 = orr_r(v94, v302);
												(v149, v150) = (v307, v306);
												break 'b31;
											} else {
												(v149, v150) = (v94, v95);
												break 'b31;
											}
										} else {
											(v149, v150) = (v94, v95);
											break 'b31;
										}
									} else {
										(v149, v150) = (v94, v95);
										break 'b31;
									}
								}
								v151 = bic_r(v107, v149);
								v152 = any(&v151);
								if v152 {
									v310 = v93.wrapping_add(1u32);
									(v92, v93, v94, v95) = (v151, v310, v149, v150);
									continue 'l15;
								} else {
									(v98, v99) = (v149, v150);
									break 'b20;
								}
							} else {
								(v98, v99) = (v94, v95);
								break 'b20;
							}
						} else {
							(v98, v99) = (v94, v95);
							break 'b20;
						}
					}
					v100 = bic_r(v87, v98);
					v101 = bsl_r(v100, splat(4294967295u32 as u32), v99);
					v77 = v101;
					break 'b11;
				}
			} else {
				v77 = splat(4294967295u32 as u32);
				break 'b11;
			}
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v77;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i999130e7c7846080(cx: Cx) {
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
	i00a5611dd7dd8b82(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}


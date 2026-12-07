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
pub(super) unsafe fn ia1c93ff0e14bc4cd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(33280), v16);
	v85 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 176);
	core::ptr::copy((v83 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	v88 = if762121b01fc084b(cx, fp.wrapping_add(33280), v16, a27);
	if ((v88 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v92 = id2ad57e00e046617(cx, fp.wrapping_add(33280), v16, v88);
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
			v122 = add_r(splat(a27.wrapping_sub(v92).wrapping_mul(16u32) as u32), a28);
			v127 = (((v106.wrapping_add((((0u32.wrapping_add(v81) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v122, splat(v127 as u32));
			v130 = and_r(v16, v129);
			v131 = bic_r(v16, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (((v96.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v135);
				v138 = (((v96.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v138);
				v141 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v141);
				v144 = (((v96.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v144);
				v147 = (((v96.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v147);
				v150 = (((v96.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v151 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v131, v82, v150);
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
					v173 = i5a5df0f91a40b973(cx, fp.wrapping_add(33280), v166, v136, v145, v148, v122, v170);
					v174 = ib71b8697315bf3a1(cx, fp.wrapping_add(33280), v166, v136, v145, v148, v122, v170, v172);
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
							v198 = i5bac8f01e32aaaa0(cx, fp.wrapping_add(33280), v186, v136, v197, v170);
							v199 = and_r(v160, splat(268435455u32 as u32));
							v200 = add_r(v198, splat(8u32 as u32));
							v203 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v186, v200), 1);
							v204 = (fp as u64).wrapping_add(23552);
							v205 = v96.wrapping_add(56u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v186, v82, v206);
							v208 = v96.wrapping_add(60u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v186, v82, v209);
							v212 = (((v96.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v213 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v186, v82, v212);
							v214 = (fp as u64).wrapping_add(25344);
							i22c34b18c1947f56(cx, fp.wrapping_add(33280), v186, v96, v207, v210, 5u32, v172, 2u32, v213);
							v216 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 56);
							core::ptr::copy((v214 as u64) as *const u8, (v204 as u64) as *mut u8, 56);
							v220 = (((v214.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v222 = add_r(splat(v172.wrapping_mul(8u32) as u32), v174);
							v224 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
							v230 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v186, v227), 1);
							v231 = cne_r(v230, splat(0u32 as u32));
							v232 = idb665a28b3657148(cx, fp.wrapping_add(33280), v186, v136, v198);
							v233 = v232;
							v234 = and_r(v186, v233);
							v235 = any(&v234);
							if v235 {
								v238 = i518e89a64a2100d4(cx, fp.wrapping_add(33280), v234, v82, v136, v139, v142, v145, v204, v148, v151, v122, v170, v172);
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
										v295 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v248, v82, v294);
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
																		i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v329, v295, v299, splat(v322 as u32), v337);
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
																i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v314, v295, v299, v239, v309);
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
															i5b5a36dbe2a85073(cx, fp.wrapping_add(34816), v314, v295, v299, splat(v348 as u32));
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
								v369 = i61cecf82193afa45(cx, fp.wrapping_add(33280), v254, splat64(v136 as u64), v145, splat64(v148 as u64), v122, v170);
								v371 = cne_r(v369, splat(4294967295u32 as u32));
								v372 = and_r(v254, v371);
								v373 = any(&v372);
								if v373 {
									v376 = i957033c7960eee18(cx, fp.wrapping_add(33280), v372, splat64(v82 as u64), v136, v139, v142, v145, v204, v148, v151, v122, v170, v172);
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
												v419 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v410, v82, v418);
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
																v454 = i99ee3d54874f40c0(cx, fp.wrapping_add(33280), v449, v82, v136, v139, v142, v145, v204, v148, v122, v198, v439);
																i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v449, v453, v253, splat(v439 as u32), v454);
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
															v464 = i7583cab7844be084(cx, fp.wrapping_add(33280), v444, v82, v136, v145, v204, v148, v122);
															i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v444, v463, v253, v203, v464);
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
													i5b5a36dbe2a85073(cx, fp.wrapping_add(34816), v442, v468, v253, v472);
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
												v483 = i61cecf82193afa45(cx, fp.wrapping_add(35328), v435, splat64(v136 as u64), v145, splat64(v148 as u64), v122, v170);
												v487 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v483), splat(4u32 as u32))));
												v490 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v435, v487), 1);
												v492 = add_r(splat(5u32 as u32), and_r(v490, splat(7)));
												v496 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v492.0[r], v435.0[r]) }]);
												v497 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v435, v82, v496);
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
																	v539 = i99ee3d54874f40c0(cx, fp.wrapping_add(33280), v534, v82, v136, v139, v142, v145, v204, v148, v122, v198, v514);
																	i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v534, v538, v428, splat(v514 as u32), v539);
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
														i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v517, v518, v428, v203, v396);
														v521 = lda_u64_o(add64(v518, splat64(600u64 as u64)), v517);
														sta_u32_o(add64(v518, add64(v521, mul64(splat64(4u64 as u64), cat_w(v428, R([vdupq_n_u32(0); 1]))))), v517, splat((-1i64 as i32) as u32));
														i5b5a36dbe2a85073(cx, fp.wrapping_add(34816), v517, v518, v428, splat((-1i64 as i32) as u32));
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
																	v576 = i99ee3d54874f40c0(cx, fp.wrapping_add(33280), v571, v82, v136, v139, v142, v145, v204, v148, v122, v198, v553);
																	i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v571, v575, v507, splat(v553 as u32), v576);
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
														i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v556, v557, v507, v203, v405);
														v560 = lda_u64_o(add64(v557, splat64(600u64 as u64)), v556);
														sta_u32_o(add64(v557, add64(v560, mul64(splat64(4u64 as u64), cat_w(v507, R([vdupq_n_u32(0); 1]))))), v556, splat((1i64 as i32) as u32));
														i5b5a36dbe2a85073(cx, fp.wrapping_add(34816), v556, v557, v507, splat((1i64 as i32) as u32));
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
										v603 = i232dda94f0145e7e(cx, fp.wrapping_add(33280), v589, v136, v145, v148, v122, v170, v172);
										v604 = ib71d9688f7c8faf2(cx, fp.wrapping_add(33280), v589, v82, v136, v139, v142, v145, v204, v148, v151, v122, v198, v603, v170, v172);
										v606 = and_r(v231, splat(if ((v220 != 0u32)) { u32::MAX } else { 0 }));
										v607 = v606;
										v608 = and_r(v589, v607);
										v609 = any(&v608);
										if v609 {
											v612 = fla((fp as u64).wrapping_add(28160), 128);
											v613 = i33a5ac05a9bf24bc(cx, fp.wrapping_add(33280), v608, splat64(v82 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v148 as u64), v122, v198, v612);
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
												v623 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v619, v82, v622);
												v624 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v82 as u64) as *const u8, (v624 as u64) as *mut u8, 176);
												v626 = mul_r(splat(8u32 as u32), v173);
												v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v626, splat(2u32 as u32))));
												v631 = add64(splat64(v145 as u64), cat_w(v629, R([vdupq_n_u32(0); 1])));
												v632 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v619, v629), 1);
												v633 = i6040ed2454826a4f(cx, fp.wrapping_add(40960), v619, v624, v151, v604, v203, v632);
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
													v681 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(33280), v664, v82, v673, v633, sub_r(v679, splat(1u32 as u32)));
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
													v709 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v664, v82, v708);
													v710 = fla((fp as u64).wrapping_add(28160), 128);
													v712 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
													i9b9a1ab1ecf84aaa(cx, fp.wrapping_add(33280), v664, splat64(v82 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v709 as u64), v174, v710, v203, splat(if false { u32::MAX } else { 0 }), orr_r(v712, add_r(v253, splat(1u32 as u32))));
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
										v725 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v670, v82, v724);
										(v728, v729) = (v670, 0u32);
										'l103: loop {
											'b114: {
												v730 = any(&v728);
												if v730 {
													v737 = clt_r(splat(v729 as u32), v203);
													v738 = and_r(v728, v737);
													v739 = any(&v738);
													if v739 {
														v742 = i99ee3d54874f40c0(cx, fp.wrapping_add(33280), v738, v82, v136, v139, v142, v145, v204, v148, v122, v198, v729);
														i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v738, v725, v253, splat(v729 as u32), v742);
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
													i99480e3df9c2d8c6(cx, fp.wrapping_add(33280), v733, v725, v253, v203, cat_w(sub_r(splat(4294967295u32 as u32), v757), R([vdupq_n_u32(0); 1])));
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v764 = lda_u64_o(add64(v725, splat64(600u64 as u64)), v670);
												sta_u32_o(add64(v725, add64(v764, mul64(splat64(4u64 as u64), cat_w(v253, R([vdupq_n_u32(0); 1]))))), v670, v616);
												i5b5a36dbe2a85073(cx, fp.wrapping_add(34816), v670, v725, v253, v616);
												v772 = and_r(v670, v607);
												v773 = any(&v772);
												if v773 {
													v775 = (((v208 as u64)) as *const u32).read_unaligned();
													v776 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v772, v82, v775);
													v777 = fla((fp as u64).wrapping_add(28160), 128);
													v778 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v82 as u64) as *const u8, (v778 as u64) as *mut u8, 176);
													v783 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
													v786 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v772, v783), 1);
													v787 = i6040ed2454826a4f(cx, fp.wrapping_add(40960), v772, v778, v151, v604, v203, v786);
													v788 = cne_r(v787, splat(4294967295u32 as u32));
													v789 = R([{ let r = 0usize; vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
													i9b9a1ab1ecf84aaa(cx, fp.wrapping_add(33280), v772, splat64(v82 as u64), splat64(v145 as u64), splat64(v204 as u64), splat64(v776 as u64), v174, v777, v203, v788, orr_r(v789, add_r(v253, splat(1u32 as u32))));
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
												v802 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v798, v82, v801);
												v803 = (((v205 as u64)) as *const u32).read_unaligned();
												v804 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v798, v82, v803);
												v806 = (((v804.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												ic4d4fb2a72b6296a(cx, fp.wrapping_add(33280), v798, splat64(v802 as u64), splat(v806 as u32), v174, v725, v253);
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

/// `wv_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c95f16d4c87a63(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = ifd6921495385ea70(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v18);
			v30 = i0116569496edc7f7(cx, fp.wrapping_add(2048), v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1d865931b4c5f90(cx: Cx) {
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
	iac5fb0852673922f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1f870d5079f55db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v46: R<1>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v215: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = ice2b761eb3b99cef(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = lo::<1, 2>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i4fdc8cc99afaa2de(cx, fp.wrapping_add(3072), v9, a0, v35, v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				i31d9d9e5f2497c22(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					i2dfeed464aab528f(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = i1c284dc9d63b9f64(cx, fp.wrapping_add(3072), v9, a0, a1, v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = i0a21ec77b25a2f12(cx, fp.wrapping_add(4096), v142, 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v98 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v102.0[r]) }]);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), v93, v9); for r in 0..1 { scatter_u32((0u64.wrapping_add((v94 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v108 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = i5fc0750981051c3a(cx, fp.wrapping_add(3072), v120, a0, v37);
							{ let i = words1(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22c1fe3bc81bb05(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia27cf6d1a8dd9a9b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<1>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<1>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v408: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: i64;
	let mut v418: i64;
	let mut v416: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v420: u64;
	let mut v422: R<1>;
	let mut v425: u64;
	let mut v428: u64;
	let mut v226: u32;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v227: R<2>;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v303: u32;
	let mut v245: u32;
	let mut v253: u32;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v255: u64;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v271: u32;
	let mut v279: u32;
	let mut v314: u32;
	let mut v315: u32;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v386: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v293: u32;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v400: u32;
	v14 = k;
	v59 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(8704);
	v73 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(27648), v14);
	v75 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = if762121b01fc084b(cx, fp.wrapping_add(27648), v14, a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = id2ad57e00e046617(cx, fp.wrapping_add(27648), v14, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words1(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 15] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v14, v72, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v14, v72, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v191 = lda_u32(add64(splat64(v145 as u64), add64(splat64(v185 as u64), mul64(splat64(4u64 as u64), cat_w(v166, R([vdupq_n_u32(0); 1]))))), v169);
								v193 = bsl_r(v169, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v226 = 0u32;
										'l34: loop {
											v227 = fla((fp as u64).wrapping_add(34560), 32);
											v229 = ((v226 as u64)).wrapping_mul(8u64);
											v230 = add64(v227, splat64(v229 as u64));
											v232 = ib96793636c3f5e9a(cx, fp.wrapping_add(36352), v198, v145, v166, v202.wrapping_add(v226));
											stj_u64(v198, v232, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v229 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v245 = v226.wrapping_add(1u32);
												if v199 {
													if ((v245 < 4u32)) {
														v226 = v245;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v235 = fla((fp as u64).wrapping_add(34560), 32);
									v236 = i3df86095f885829d(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v235, v203);
									v237 = bsl_r(v198, v236, splat(if false { u32::MAX } else { 0 }));
									v238 = (fp as u64).wrapping_add(21008);
									v239 = (((v238 as u64)) as *const u32).read_unaligned();
									v240 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v253 = 0u32;
										'l45: loop {
											v255 = ((v253 as u64)).wrapping_mul(8u64);
											v256 = add64(v235, splat64(v255 as u64));
											v258 = ib96793636c3f5e9a(cx, fp.wrapping_add(36352), v198, v145, v166, v239.wrapping_add(v253));
											stj_u64(v198, v258, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v255 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v271 = v253.wrapping_add(1u32);
												if v199 {
													if ((v271 < 4u32)) {
														v253 = v271;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v261 = i3df86095f885829d(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v235, v240);
									v263 = bsl_r(v198, and_r(v261, v237), splat(if false { u32::MAX } else { 0 }));
									v264 = (fp as u64).wrapping_add(21012);
									v265 = (((v264 as u64)) as *const u32).read_unaligned();
									v266 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v279 = 0u32;
										'l58: loop {
											v281 = ((v279 as u64)).wrapping_mul(8u64);
											v282 = add64(v235, splat64(v281 as u64));
											v284 = ib96793636c3f5e9a(cx, fp.wrapping_add(36352), v198, v145, v166, v265.wrapping_add(v279));
											stj_u64(v198, v284, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v281 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v293 = v279.wrapping_add(1u32);
												if v199 {
													if ((v293 < 4u32)) {
														v279 = v293;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v287 = i3df86095f885829d(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v235, v266);
								v289 = bsl_r(v198, and_r(v287, v263), splat(if false { u32::MAX } else { 0 }));
								v208 = v289;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = fla((fp as u64).wrapping_add(26112), 8);
							v210 = v208;
							v211 = bic_r(v14, v210);
							v212 = bsl_r(v211, splat(0u32 as u32), splat(1u32 as u32));
							v213 = fla((fp as u64).wrapping_add(26368), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(27648), v14, v212, a30, a31, a27);
							v215 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v220 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 1])));
							v221 = bic_r(v14, v220);
							v223 = i4374342fc72ace2b(cx, fp.wrapping_add(27648), v14, bsl_r(v221, splat(4294967295u32 as u32), v166), a30, a31, a27);
							if ((v223 < v163)) {
								v303 = v223;
								break 'b42;
							} else {
								v303 = v163;
								break 'b42;
							}
						}
						'b55: {
							v304 = and_r(v14, v210);
							v305 = any(&v304);
							if v305 {
								v307 = fla((fp as u64).wrapping_add(25096), 12);
								v308 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v309 = R([{ let r = 0usize; vshlq_u32(v308.0[r], vdupq_n_s32(-3)) }]);
								v312 = v309;
								break 'b55;
							} else {
								v312 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v314 = i761eaf2154378788(cx, fp.wrapping_add(27648), v14, bsl_r(v211, splat(0u32 as u32), v312), a30, a31, a27);
							v315 = v164.wrapping_add(v314);
							if v305 {
								v317 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v319 = mul_r(splat(8u32 as u32), add_r(v165, v317));
								v322 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(0u32 as u32))));
								v324 = add64(splat64(v148 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
								v325 = (fp as u64).wrapping_add(21000);
								v326 = (((v325 as u64)) as *const u32).read_unaligned();
								v327 = ib96793636c3f5e9a(cx, fp.wrapping_add(27648), v304, v145, v166, v326);
								{ let i = words1(v322); stj_u64(v304, v327, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v332 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(1u32 as u32))));
								v334 = add64(splat64(v148 as u64), cat_w(v332, R([vdupq_n_u32(0); 1])));
								v335 = fla((fp as u64).wrapping_add(24064), 12);
								v336 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v332); stj_u64(v304, cat_w(v336, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v341 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(2u32 as u32))));
								v343 = add64(splat64(v148 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
								v344 = fla((fp as u64).wrapping_add(24576), 12);
								v345 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v341); stj_u64(v304, cat_w(v345, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v350 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(3u32 as u32))));
								v352 = add64(splat64(v148 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
								v353 = fla((fp as u64).wrapping_add(25088), 12);
								v354 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v350); stj_u64(v304, cat_w(v354, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v359 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(4u32 as u32))));
								v361 = add64(splat64(v148 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
								v362 = fla((fp as u64).wrapping_add(24068), 12);
								v363 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v359); stj_u64(v304, cat_w(v363, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v368 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(5u32 as u32))));
								v370 = add64(splat64(v148 as u64), cat_w(v368, R([vdupq_n_u32(0); 1])));
								v371 = fla((fp as u64).wrapping_add(24072), 12);
								v372 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v368); stj_u64(v304, cat_w(v372, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(6u32 as u32))));
								v379 = add64(splat64(v148 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
								v380 = fla((fp as u64).wrapping_add(24580), 12);
								v381 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v377); stj_u64(v304, cat_w(v381, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v386 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(7u32 as u32))));
								v388 = add64(splat64(v148 as u64), cat_w(v386, R([vdupq_n_u32(0); 1])));
								v389 = fla((fp as u64).wrapping_add(24584), 12);
								v390 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v386); stj_u64(v304, cat_w(v390, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v395 = fla((fp as u64).wrapping_add(26116), 8);
						v396 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v397 = add_r(v165, v396);
						v398 = any(&v14);
						if v398 {
							v400 = v162.wrapping_add(a31);
							if v398 {
								if ((v400 < v159)) {
									(v162, v163, v164, v165) = (v400, v303, v315, v397);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v303, v397, v315);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v303, v397, v315);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v303, v397, v315);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v408 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v412 = (fp as u64).wrapping_add(21000);
						v413 = (((v412 as u64)) as *const u32).read_unaligned();
						v414 = iad8840f6f7a1fbb2(cx, fp.wrapping_add(27648), v179, v145, v172, v413);
						v418 = v414;
						break 'b30;
					} else {
						v416 = (9223372036854775808u64 as i64);
						v418 = v416;
						break 'b30;
					}
				}
				(((v408 as u64)) as *mut i64).write_unaligned(v418);
				v420 = v148.wrapping_add(320u64);
				v422 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v420 as u64)) as *mut u64).write_unaligned((l64(cat_w(v422, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v425 = v148.wrapping_add(328u64);
				(((v425 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v428 = v148.wrapping_add(344u64);
				(((v428 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2c4d63af500d0f3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30cf41c64380ab4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = ie68c4c765a5a1558(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 2u32);
		v17 = ie68c4c765a5a1558(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 3u32);
		v18 = add_r(a5, splat(1u32 as u32));
		v19 = i389f2149db423ff5(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v16, v17);
		v20 = ceq_r(v18, v19);
		v21 = v20;
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ie68c4c765a5a1558(cx, fp.wrapping_add(9728), v22, a0, v15, a4, 4u32);
			v27 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v30 = bsl_r(v22, eq64(v25, splat64(((v27 as i64)) as u64)), v20);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v20;
			break 'b3;
		}
	}
	v34 = v33;
	v35 = bic_r(v1, v34);
	v36 = ((-1i64 as i32) as i64);
	v39 = i1d3264d7d90db70e(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v16, v17, bsl_w(v35, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v36 as u64)));
	return v39;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36bd51a904162b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v23 = orr_r(v21, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v24 = R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v26 = orr_r(v24, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
			v36 = eor_r(v32, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
			v38 = eor_r(v34, R([{ let r = 0usize; vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v40 = eor_r(v36, R([{ let r = 0usize; vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = id3c63ca5a0079aac(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36fff3afeb93f01(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i46620d527b2531ff(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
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
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3d42ef5861e1d9b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i1b4da6d6897898f1(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}


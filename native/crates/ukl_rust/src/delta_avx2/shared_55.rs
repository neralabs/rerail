//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa9cdd2721f1e324(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v58: bool;
	let mut v59: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<1>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v219: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v226: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v233: u32;
	let mut v236: u32;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v146: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: u64;
	let mut v263: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v653: u64;
	let mut v654: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: u32;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v347: R<1>;
	let mut v364: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v409: R<1>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v442: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v469: i64;
	let mut v470: u64;
	let mut v473: i32;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v505: bool;
	let mut v491: R<1>;
	let mut v493: u32;
	let mut v494: R<2>;
	let mut v496: u32;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v401: u32;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v507: R<1>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v572: R<1>;
	let mut v573: u32;
	let mut v574: R<1>;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v513: i64;
	let mut v514: u64;
	let mut v517: i32;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v534: u32;
	let mut v535: u32;
	let mut v537: i64;
	let mut v538: u64;
	let mut v541: i32;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v575: bool;
	let mut v609: R<2>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v619: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v622: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v638: R<1>;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v587: R<1>;
	let mut v588: u32;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v646: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v594: u32;
	v14 = k;
	v58 = false;
	v59 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(47104), v14);
	v83 = (fp as u64).wrapping_add(64000);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i1589d6829c219f01(cx, fp.wrapping_add(47104), v14, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i31c96e1c255d59d3(cx, fp.wrapping_add(47104), v14, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v14, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words1(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((fp as u64).wrapping_add(20992), 184);
			v150 = fla((fp as u64).wrapping_add(26880), 184);
			i3c42b00deecc673b(cx, fp.wrapping_add(47104), v14, v80, v94, v97);
			v152 = fla((fp as u64).wrapping_add(60416), 184);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(60416), &v14, 184);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26880), &v14, 184);
			v155 = (fp as u64).wrapping_add(32768);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = i3da52405010071fc(cx, fp.wrapping_add(47104), v14, v80, v157);
			v159 = (fp as u64).wrapping_add(47360);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (fp as u64).wrapping_add(47368);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(48128);
			core::ptr::copy((v159 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
			v168 = (fp as u64).wrapping_add(33280);
			core::ptr::copy((v166 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v168 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = i3da52405010071fc(cx, fp.wrapping_add(47104), v14, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = i3da52405010071fc(cx, fp.wrapping_add(47104), v14, v80, v177);
			v179 = fla((fp as u64).wrapping_add(21016), 184);
			v180 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v182 = lda_u32_o(add64(v180, splat64(332u64 as u64)), v14);
			v185 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 184);
			v186 = fla((fp as u64).wrapping_add(34816), 24);
			v187 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((fp as u64).wrapping_add(35584), 24);
			v190 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 184)) as *const u64).read_unaligned();
			i33c69f8ef30b607c(cx, fp.wrapping_add(47104), v14, v190, v188);
			v192 = fla((fp as u64).wrapping_add(49664), 24);
			cpyb((fp as u64).wrapping_add(35584), (fp as u64).wrapping_add(49664), &v14, 24);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35584), &v14, 24);
			v195 = i45b862f88b0c766e(cx, fp.wrapping_add(47104), v14, v186);
			v196 = i4e5b1416df59fcc4(cx, fp.wrapping_add(47104), v14, splat64(v155 as u64), v186, v195);
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v14, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = (fp as u64).wrapping_add(47104);
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v206 = (((v204 as u64)) as *const u64).read_unaligned();
			v207 = (fp as u64).wrapping_add(47112);
			v208 = (((v207 as u64)) as *const u32).read_unaligned();
			v212 = (((v206.wrapping_add(((v208.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v214 = (((v204 as u64)) as *const u64).read_unaligned();
			v215 = (((v207 as u64)) as *const u32).read_unaligned();
			v219 = (((v214.wrapping_add(((v215.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v221 = (((v204 as u64)) as *const u64).read_unaligned();
			v222 = (((v207 as u64)) as *const u32).read_unaligned();
			v226 = (((v221.wrapping_add(((v222.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v228 = (((v204 as u64)) as *const u64).read_unaligned();
			v229 = (((v207 as u64)) as *const u32).read_unaligned();
			v233 = (((v228.wrapping_add(((v229.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v236 = v233.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251) = (v14, 0u32, splat(if v58 { u32::MAX } else { 0 }), splat(if v58 { u32::MAX } else { 0 }), splat(v59 as u32), splat(v59 as u32));
			'l14: loop {
				'b19: {
					v252 = any(&v246);
					if v252 {
						v256 = clt_r(splat(v247 as u32), v203);
						v257 = and_r(v246, v256);
						v258 = any(&v257);
						if v258 {
							'b24: {
								v261 = i27b975d8e2dffc69(cx, fp.wrapping_add(47104), v257, v149, v175, v200, v203, v247, v244, a30, a31, a27);
								v263 = (v261.wrapping_shr(32u64 as u32) as u32);
								v266 = clt_r(a30, splat(((v261 as u32)) as u32));
								v267 = and_r(v257, v266);
								v268 = bic_r(v257, v266);
								v270 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v272 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v244 as u64))) as *const u32, a30.0[r], v267.0[r]) }]);
								v273 = bsl_r(v268, splat(4294967295u32 as u32), v272);
								v274 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v248);
								v275 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v249);
								v276 = bsl_r(v257, splat(4294967295u32 as u32), v250);
								v278 = cne_r(v273, splat(4294967295u32 as u32));
								v279 = and_r(v257, v278);
								v280 = any(&v279);
								if v280 {
									v283 = fla((fp as u64).wrapping_add(39168), 32);
									v284 = fla((fp as u64).wrapping_add(40192), 32);
									i3411a059aed1f095(cx, fp.wrapping_add(47104), v279, v149, v175, v178, v200, v273);
									v286 = fla((fp as u64).wrapping_add(54784), 32);
									cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(54784), &v279, 32);
									v288 = add64(v283, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(40192).wrapping_add(0u64), iota(0), 32), &v279, 24);
									v292 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v294 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v296 = ld_u32(((fp as u64).wrapping_add(40192).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v297 = bsl_r(v279, v292, v274);
									v298 = bsl_r(v279, v294, v275);
									v299 = bsl_r(v279, v296, v276);
									(v302, v303, v304) = (v297, v298, v299);
									break 'b24;
								} else {
									(v302, v303, v304) = (v274, v275, v276);
									break 'b24;
								}
							}
							'b27: {
								v305 = v302;
								v306 = and_r(v257, v305);
								v307 = bic_r(v257, v305);
								v308 = any(&v306);
								if v308 {
									v310 = fla((fp as u64).wrapping_add(39168), 32);
									v311 = i45b862f88b0c766e(cx, fp.wrapping_add(47104), v306, v310);
									v314 = v311;
									break 'b27;
								} else {
									v314 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v315 = bsl_w(v307, splat64(0u64 as u64), v314);
								if v308 {
									v317 = fla((fp as u64).wrapping_add(39168), 32);
									v318 = i4e5b1416df59fcc4(cx, fp.wrapping_add(47104), v306, splat64(v155 as u64), v317, v315);
									v321 = v318;
									break 'b30;
								} else {
									v321 = splat(v59 as u32);
									break 'b30;
								}
							}
							v322 = bsl_r(v307, splat(4294967295u32 as u32), v321);
							v323 = and_r(v302, v303);
							v324 = ceq_r(v322, splat(4294967295u32 as u32));
							v325 = and_r(v323, v324);
							v326 = mul_r(splat(2u32 as u32), a30);
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = v325;
							v331 = bic_r(v257, v330);
							{ let i = words1(v326); stj_u32(v257, bsl_r(v331, splat(4294967295u32 as u32), v273), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v334 = add_r(v326, splat(1u32 as u32));
							v337 = add64(splat64(a28 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v338 = lo::<1, 2>(v315);
							{ let i = words1(v334); stj_u32(v257, v338, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v342, v343, v344) = (v257, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v345 = any(&v342);
									if v345 {
										v356 = and_r(v325, clt_r(splat(v343 as u32), a30));
										v359 = and_r(v356, ceq_r(v344, splat(4294967295u32 as u32)));
										v360 = and_r(v342, v359);
										v361 = any(&v360);
										if v361 {
											'b41: {
												v364 = 2u32.wrapping_mul(v343);
												v367 = a28.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
												v368 = (((v367 as u64)) as *const u32).read_unaligned();
												v369 = (v368 != 4294967295u32);
												if v369 {
													v376 = (((a28.wrapping_add((((v364.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v378 = bsl_r(v360, ceq_r(splat(v376 as u32), v338), splat(if v369 { u32::MAX } else { 0 }));
													v381 = v378;
													break 'b41;
												} else {
													v381 = splat(if v369 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v382 = v381;
												v383 = and_r(v360, v382);
												v384 = any(&v383);
												if v384 {
													v386 = (((v367 as u64)) as *const u32).read_unaligned();
													v387 = fla((fp as u64).wrapping_add(42496), 32);
													i3411a059aed1f095(cx, fp.wrapping_add(47104), v383, v149, v175, v178, v200, splat(v386 as u32));
													v389 = fla((fp as u64).wrapping_add(54784), 32);
													cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(54784), &v383, 32);
													v391 = fla((fp as u64).wrapping_add(39168), 32);
													v392 = i4bed96d0ba6957f4(cx, fp.wrapping_add(47104), v383, v387, v391);
													v393 = bsl_r(v383, v392, v381);
													v396 = v393;
													break 'b47;
												} else {
													v396 = v381;
													break 'b47;
												}
											}
											v397 = v396;
											v398 = and_r(v360, v397);
											v399 = bsl_r(v398, splat(v343 as u32), v344);
											if v361 {
												v401 = v343.wrapping_add(1u32);
												(v342, v343, v344) = (v360, v401, v399);
												continue 'l31;
											} else {
												v347 = v399;
												break 'b36;
											}
										} else {
											v347 = v344;
											break 'b36;
										}
									} else {
										v347 = v344;
										break 'b36;
									}
								}
								'b42: {
									v349 = and_r(v325, ceq_r(v347, splat(4294967295u32 as u32)));
									v350 = v349;
									v351 = and_r(v257, v350);
									v352 = bic_r(v257, v350);
									v353 = any(&v351);
									if v353 {
										v404 = fla((fp as u64).wrapping_add(39168), 32);
										v405 = iaaec857570bce492(cx, fp.wrapping_add(47104), v351, v404);
										v408 = v405;
										break 'b42;
									} else {
										v408 = splat(v59 as u32);
										break 'b42;
									}
								}
								'b49: {
									v409 = bsl_r(v352, splat(0u32 as u32), v408);
									v410 = fla((fp as u64).wrapping_add(42752), 8);
									v411 = bsl_r(v352, splat(0u32 as u32), splat(1u32 as u32));
									v412 = fla((fp as u64).wrapping_add(43008), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(47104), v257, v411, a30, a31, a27);
									v414 = fla((fp as u64).wrapping_add(50176), 8);
									cpyb((fp as u64).wrapping_add(43008), (fp as u64).wrapping_add(50176), &v257, 8);
									cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(43008), &v257, 8);
									v417 = fla((fp as u64).wrapping_add(43264), 8);
									v418 = fla((fp as u64).wrapping_add(43520), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(47104), v257, v409, a30, a31, a27);
									cpyb((fp as u64).wrapping_add(43520), (fp as u64).wrapping_add(50176), &v257, 8);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(43520), &v257, 8);
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v423 = (((v204 as u64)) as *const u64).read_unaligned();
									v424 = (((v207 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v430 = (((v204 as u64)) as *const u64).read_unaligned();
									v431 = (((v207 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v437 = (((v204 as u64)) as *const u64).read_unaligned();
									v438 = (((v207 as u64)) as *const u32).read_unaligned();
									v442 = (((v437.wrapping_add(((v438.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v443 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v446 = and_r(v349, clt_r(add_r(splat(v428 as u32), v443), splat(v219 as u32)));
									v447 = v446;
									v448 = and_r(v257, v447);
									v449 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
									v453 = and_r(v446, cle_r(add_r(add_r(splat(v435 as u32), v449), v409), splat(v226 as u32)));
									v454 = v453;
									v455 = and_r(v257, v454);
									v456 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v460 = and_r(v453, clt_r(add_r(splat(v442 as u32), v456), splat(v236 as u32)));
									v461 = and_r(v257, v460);
									v462 = any(&v461);
									if v462 {
										core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
										v465 = (((v207 as u64)) as *const u32).read_unaligned();
										v466 = v465.wrapping_add(88u32);
										v469 = (((v466 & ((!0u32)))) as i64);
										v470 = (((v204 as u64)) as *const u64).read_unaligned();
										v473 = (((v470.wrapping_add(((v466 as u64))) as u64)) as *const i32).read_unaligned();
										v478 = ((v469.wrapping_add((((v473 as i64)).wrapping_mul((1i64 as i64)))) as u32)).wrapping_add(v435);
										v479 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
										v480 = add_r(splat(v478 as u32), v479);
										v481 = fla((fp as u64).wrapping_add(45312), 4);
										v482 = fla((fp as u64).wrapping_add(39176), 32);
										v483 = ld_u32(((fp as u64).wrapping_add(39176)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<1> = v483; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v461.0[r], v.0[r], o)); } }
										(v502, v503, v504) = (v461, v251, v480);
										'l48: loop {
											'b58: {
												v505 = any(&v502);
												if v505 {
													v558 = fla((fp as u64).wrapping_add(39168), 32);
													v559 = fla((fp as u64).wrapping_add(45568), 4);
													v560 = i1cfc50a6d9beb0ce(cx, fp.wrapping_add(47104), v502, v558, v481, v559);
													v561 = bsl_r(v502, v560, v503);
													v562 = cne_r(v560, splat(0u32 as u32));
													v565 = and_r(v562, cne_r(v561, splat(4294967295u32 as u32)));
													v566 = and_r(v502, v565);
													v567 = any(&v566);
													if v567 {
														(v572, v573, v574) = (v566, 0u32, v504);
														'l60: loop {
															v575 = any(&v572);
															if v575 {
																v578 = clt_r(splat(v573 as u32), v561);
																v579 = and_r(v572, v578);
																v580 = any(&v579);
																if v580 {
																	v584 = bsl_r(v579, add_r(v574, splat(1u32 as u32)), v574);
																	v586 = add64(splat64(v172 as u64), cat_w(v574, R([vdupq_n_u32(0); 1])));
																	v587 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(8 * r)) }]);
																	v588 = 8u32.wrapping_mul(v573);
																	{ let i = words1(v574); stj_u8(v579, and_r(R([{ let r = 0usize; vshlq_u32(v587.0[r], vdupq_n_s32(-(((v588 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v580 {
																		v594 = v573.wrapping_add(1u32);
																		(v572, v573, v574) = (v579, v594, v584);
																		continue 'l60;
																	} else {
																		(v502, v503, v504) = (v566, v561, v584);
																		continue 'l48;
																	}
																} else {
																	(v502, v503, v504) = (v566, v561, v574);
																	continue 'l48;
																}
															} else {
																(v502, v503, v504) = (v566, v561, v574);
																continue 'l48;
															}
														}
													} else {
														v507 = v561;
														break 'b58;
													}
												} else {
													v507 = v503;
													break 'b58;
												}
											}
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v509 = (((v207 as u64)) as *const u32).read_unaligned();
											v510 = v509.wrapping_add(64u32);
											v511 = (!7u32);
											v513 = (((v510 & v511)) as i64);
											v514 = (((v204 as u64)) as *const u64).read_unaligned();
											v517 = (((v514.wrapping_add(((v510 as u64))) as u64)) as *const i32).read_unaligned();
											v521 = (v513.wrapping_add((((v517 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v522 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v525 = add_r(splat(v521 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v522)));
											v527 = add64(splat64(v172 as u64), cat_w(v525, R([vdupq_n_u32(0); 1])));
											v528 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
											{ let i = words1(v525); stj_u64(v461, cat_w(add_r(add_r(splat(v435 as u32), v528), v409), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v534 = (((v207 as u64)) as *const u32).read_unaligned();
											v535 = v534.wrapping_add(72u32);
											v537 = (((v535 & v511)) as i64);
											v538 = (((v204 as u64)) as *const u64).read_unaligned();
											v541 = (((v538.wrapping_add(((v535 as u64))) as u64)) as *const i32).read_unaligned();
											v545 = (v537.wrapping_add((((v541 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v546 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v549 = add_r(splat(v545 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v546)));
											{ let i = words1(v549); stj_u64(v461, v315, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v553 = v212.wrapping_add(v428);
											v554 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v556 = bsl_r(v461, add_r(splat(v553 as u32), v554), splat(4294967295u32 as u32));
											(v487, v488) = (v556, v507);
											break 'b49;
										}
									} else {
										(v487, v488) = (splat(4294967295u32 as u32), v251);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v257, v487, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v491 = bic_r(v257, v460);
									v493 = i8e40625a592b06d0(cx, fp.wrapping_add(47104), v257, bsl_r(v491, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v494 = fla((fp as u64).wrapping_add(45312), 4);
									v496 = i8e40625a592b06d0(cx, fp.wrapping_add(47104), v257, bsl_r(v491, splat(0u32 as u32), v409), a30, a31, a27);
									{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<1> = splat(v496 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v257.0[r], v.0[r], o)); } }
									v499 = and_r(v257, v108);
									v500 = any(&v499);
									if v500 {
										v597 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45312)) as *const u32).add(8 * r)) }]);
										v598 = (((fp as u64).wrapping_add(45312).wrapping_add(first(&v499) as u64 * 4)) as *const u32).read_unaligned();
										i8523161935b7b3b1(cx, fp.wrapping_add(47104), v499, v155, v212, v428, v493, v442, v435, v598);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v605 = and_r(v302, cne_r(v304, splat(4294967295u32 as u32)));
									v606 = and_r(v257, v605);
									v607 = any(&v606);
									if v607 {
										'b70: {
											v609 = fla((fp as u64).wrapping_add(45568), 4);
											{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<1> = v322; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v606.0[r], v.0[r], o)); } }
											v613 = and_r(ceq_r(v303, R([vdupq_n_u32(0); 1])), v324);
											v614 = and_r(v606, v613);
											v615 = bic_r(v606, v613);
											v616 = any(&v614);
											if v616 {
												v622 = fla((fp as u64).wrapping_add(39168), 32);
												v623 = i4e5b1416df59fcc4(cx, fp.wrapping_add(47104), v614, splat64(v155 as u64), v622, v315);
												v624 = cne_r(v623, splat(4294967295u32 as u32));
												v625 = v624;
												v626 = and_r(v614, v625);
												v627 = v212.wrapping_add(v428);
												v628 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
												v632 = and_r(v624, clt_r(v623, add_r(splat(v627 as u32), v628)));
												v633 = bic_r(v614, v632);
												{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<1> = bsl_r(v633, splat(0u32 as u32), v623); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v614.0[r], v.0[r], o)); } }
												v638 = v623;
												break 'b70;
											} else {
												v638 = v488;
												break 'b70;
											}
										}
										v639 = and_r(v615, v350);
										v640 = bic_r(v615, v350);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<1> = v487; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v639.0[r], v.0[r], o)); } }
										v642 = and_r(v640, v330);
										v646 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v240 as u64))) as *const u32, v347.0[r], v642.0[r]) }]);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<1> = v646; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v642.0[r], v.0[r], o)); } }
										v649 = add64(splat64(v175 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
										v650 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(8 * r)) }]);
										{ let i = words1(v304); stj_u32(v606, v650, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v619 = v638;
										break 'b67;
									} else {
										v619 = v488;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251) = (v257, v263, v302, v303, v304, v619);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v653 = v105.wrapping_add(380u64);
					v654 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 184)) as *const u32).read_unaligned();
					(((v653 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v654)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa9ce19ddc0dcbc8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i8b77583a537568f0(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaae54562543d8415(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `text_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaec857570bce492(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	v0 = k;
	v5 = 0u32;
	v6 = fla((fp as u64).wrapping_add(768), 4);
	v8 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v0);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<1> = v8; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v0.0[r], v.0[r], o)); } }
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla((fp as u64).wrapping_add(1024), 4);
			v17 = i1cfc50a6d9beb0ce(cx, fp.wrapping_add(2560), v11, a0, v6, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `wv_ezero`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab4a75da19c7d9c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v8 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v1);
		v12 = lda_u32_o(add64(v8, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v13 = sub_r(v12, splat(1u32 as u32));
		v14 = i4589f7e1c92b9bdb(cx, fp.wrapping_add(10240), v1, a0, a1, v13);
		v15 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
		v16 = v15;
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i181a4c692f9731d1(cx, fp.wrapping_add(10240), v17, a0, a1, v13);
			v22 = bsl_r(v17, eq64(v20, splat64((0i64 as i64) as u64)), v15);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v15;
			break 'b3;
		}
	}
	return v25;
}

/// `k0_lit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5a8832b20861a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: u64, a7: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: i64;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v110: i64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v183: i64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v221: R<2>;
	let mut v223: i64;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v401: u64;
	let mut v402: i64;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: i64;
	let mut v408: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v267: bool;
	let mut v427: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v280: i64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: i64;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v389: i64;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: i64;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v325: u64;
	let mut v326: i64;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: i64;
	let mut v332: R<2>;
	let mut v443: i64;
	let mut v444: i64;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: i64;
	let mut v364: i64;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v43 = i590516cbf26cc25d(cx, fp.wrapping_add(6656), v0, a0, a5);
		v44 = and_r(v43, splat(65535u32 as u32));
		(((a6 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
			v53 = i6ccb3911012b85ed(cx, fp.wrapping_add(5632), v48, a0, a1, a2, a3, a4, splat64(v52 as u64), a5, a7);
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v63, a0, a5, 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							(((a7 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v72)] as u32));
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = i590516cbf26cc25d(cx, fp.wrapping_add(6656), v88, a0, v69);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								(((a7 as u64)) as *mut u32).write_unaligned((words1(v69)[last(&v95)] as u32));
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
							v111 = i6ccb3911012b85ed(cx, fp.wrapping_add(5632), v106, a0, a1, a2, a3, a4, splat64(v110 as u64), v69, a7);
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v118)] as u32));
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v129, a0, a5, 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							(((a7 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v135)] as u32));
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v146, a0, a5, 34u32);
							v150 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v146, a0, a5, 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = i590516cbf26cc25d(cx, fp.wrapping_add(6656), v153, a0, v150);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = i590516cbf26cc25d(cx, fp.wrapping_add(6656), v165, a0, v149);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = i03d050f25f351ef7(cx, fp.wrapping_add(5632), v178, a0, v132);
									v183 = (((a0.wrapping_add(224u64) as u64)) as *const i64).read_unaligned();
									v185 = ne64(v181, splat64(v183 as u64));
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										(((a7 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v196, v149, v150))[last(&v186)] as u32));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									(((a6 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v205)] as u32));
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = i03d050f25f351ef7(cx, fp.wrapping_add(5632), v217, a0, v132);
									v223 = (((a0.wrapping_add(224u64) as u64)) as *const i64).read_unaligned();
									v225 = bsl_r(v217, eq64(v221, splat64(v223 as u64)), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											(((a7 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v233)] as u32));
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v253, a0, v150, 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														(((a7 as u64)) as *mut u32).write_unaligned((words1(v150)[last(&v261)] as u32));
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
													v281 = cat_w(a2, R([vdupq_n_u32(0); 1]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
													v286 = i03d050f25f351ef7(cx, fp.wrapping_add(5632), v276, a0, v258);
													ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v276, a1, 1u32, splat64(v280 as u64), v281, v282, v283, splat64(v285 as u64), v286);
													v288 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v276, a0, v150, 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = i8b4d73f419f55771(cx, fp.wrapping_add(5632), v291, a0, a1, a2, a3, a4, v288, a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v254, a0, v150, 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														(((a7 as u64)) as *mut u32).write_unaligned((words1(v150)[last(&v306)] as u32));
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = a0.wrapping_add(184u64);
													v326 = (((v325 as u64)) as *const i64).read_unaligned();
													v327 = cat_w(a2, R([vdupq_n_u32(0); 1]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
													v332 = i03d050f25f351ef7(cx, fp.wrapping_add(5632), v322, a0, v303);
													ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v322, a1, 1u32, splat64(v326 as u64), v327, v328, v329, splat64(v331 as u64), v332);
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = ib0cd53d1ec2339ea(cx, fp.wrapping_add(5632), v336, a0, v150, v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	(((a7 as u64)) as *mut u32).write_unaligned((words1(v150)[last(&v350)] as u32));
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = (((v325 as u64)) as *const i64).read_unaligned();
																	v364 = (v337 as i64);
																	ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v360, a1, 2u32, splat64(v363 as u64), v327, v328, v329, splat64(v364 as u64), cat_w(v347, R([vdupq_n_u32(0); 1])));
																	v367 = i9d8ac4ca19a6f5c4(cx, fp.wrapping_add(5632), v360, a0, a1, v347, a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
											v390 = cat_w(a2, R([vdupq_n_u32(0); 1]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v312, a1, 2u32, splat64(v389 as u64), v390, v391, v392, splat64(v393 as u64), cat_w(v149, R([vdupq_n_u32(0); 1])));
											v396 = i9d8ac4ca19a6f5c4(cx, fp.wrapping_add(5632), v312, a0, a1, v149, a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = a0.wrapping_add(184u64);
									v402 = (((v401 as u64)) as *const i64).read_unaligned();
									v403 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
									v408 = i03d050f25f351ef7(cx, fp.wrapping_add(5632), v239, a0, v132);
									ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v239, a1, 1u32, splat64(v402 as u64), v403, v404, v405, splat64(v407 as u64), v408);
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													(((a7 as u64)) as *mut u32).write_unaligned((words1(a5)[last(&v430)] as u32));
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = (((v401 as u64)) as *const i64).read_unaligned();
													v444 = (v413 as i64);
													ia4a4b2b205cd6cd7(cx, fp.wrapping_add(5632), v440, a1, 2u32, splat64(v443 as u64), v403, v404, v405, splat64(v444 as u64), cat_w(v427, R([vdupq_n_u32(0); 1])));
													v447 = i9d8ac4ca19a6f5c4(cx, fp.wrapping_add(5632), v440, a0, a1, v427, a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabb076abd85ec00a(cx: Cx) {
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
	i7b0f7d38c5c88456(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf9e608153bb589(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<1>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<1>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<1>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v14);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v125 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(20u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v162 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(24u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v199 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v236 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(32u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v273 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(36u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v310 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(40u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v347 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(44u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v384 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				v396 = clt_r(v104, splat(v394 as u32));
				v397 = and_r(v113, v396);
				v398 = any(&v397);
				if v398 {
					v400 = v78.wrapping_add(48u64);
					v401 = (((v400 as u64)) as *const u32).read_unaligned();
					v402 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v401);
					v403 = (((v400 as u64)) as *const u32).read_unaligned();
					v404 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v403);
					v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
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

/// `state_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0efb9bd50b2c6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v31: R<1>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v101: u64;
	let mut v75: R<2>;
	let mut v102: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0u64;
	v16 = 0u32;
	v17 = false;
	(v19, v20, v21, v22, v23, v24, v25, v26) = (v1, a1, 0u32, splat64(v15 as u64), splat(v16 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v27 = any(&v19);
			if v27 {
				v34 = cne_r(v20, splat(4294967295u32 as u32));
				v37 = and_r(v34, splat(if ((v21 < 65u32)) { u32::MAX } else { 0 }));
				v38 = and_r(v19, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = fla((fp as u64).wrapping_add(7168), 80);
						v43 = fla((fp as u64).wrapping_add(9728), 80);
						v44 = (l64(a0)[first(&v38) & 7] as u64);
						v46 = eq64(a0, splat64(v44 as u64));
						v47 = bic_r(v38, v46);
						v48 = any(&v47);
						if v48 {
							i67f34db48a07113d(cx, fp.wrapping_add(13312), v38, a0, v20);
							v52 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v38, 80);
							break 'b9;
						} else {
							i2323ea177c2f3b7b(cx, fp.wrapping_add(13312), v38, v44, v20);
							v56 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(22016), &v38, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v38, 80);
						v61 = ld_u64(((fp as u64).wrapping_add(9728).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v63 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v65 = cne_r(ld_u8(((fp as u64).wrapping_add(9728).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v66 = bsl_w(v38, v61, v22);
						v67 = bsl_r(v38, v63, v23);
						v68 = bsl_r(v38, v65, v24);
						v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
						v71 = and_r(v38, v70);
						v72 = any(&v71);
						if v72 {
							'b15: {
								v74 = fla((fp as u64).wrapping_add(12288), 4);
								v101 = (fp as u64).wrapping_add(12288);
								v75 = fla((fp as u64).wrapping_add(12544), 4);
								v102 = (fp as u64).wrapping_add(12544);
								v76 = i2c5cf71bc0325c8f(cx, fp.wrapping_add(13312), v71, v42, a2, v101, v102);
								v77 = v76;
								v78 = and_r(v71, v77);
								v79 = any(&v78);
								if v79 {
									v88 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v89 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v90 = icb9069445a4048fc(cx, fp.wrapping_add(13312), v78, v66, v88, v89, a3, a4);
									v91 = bsl_r(v78, v90, v76);
									v94 = v91;
									break 'b15;
								} else {
									v94 = v76;
									break 'b15;
								}
							}
							v95 = bsl_r(v71, v94, v25);
							v96 = orr_r(v26, v71);
							(v82, v83) = (v96, v95);
							break 'b14;
						} else {
							(v82, v83) = (v26, v25);
							break 'b14;
						}
					}
					v84 = bic_r(v38, v82);
					v85 = bsl_r(v84, v67, v20);
					v86 = any(&v84);
					if v86 {
						v98 = v21.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25, v26) = (v84, v85, v98, v66, v67, v68, v83, v82);
						continue 'l1;
					} else {
						(v29, v30) = (v82, v83);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v1, v29);
		return bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac2ab0988a7b32f2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v18: i32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v25: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v55: u32;
	let mut v63: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v67: R<1>;
	let mut v97: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v100: bool;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v102: R<1>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v126: u32;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	v5 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = 0i32;
	(v20, v21, v22) = (v5, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v42 = lda_u32(add64(a1, splat64(56u64 as u64)), v20);
				v44 = clt_r(splat(v21 as u32), v42);
				v45 = and_r(v20, v44);
				v46 = any(&v45);
				if v46 {
					v49 = iaeac84f1e04a0895(cx, fp.wrapping_add(8192), v45, a1, a2, splat(v21 as u32));
					v51 = i6d9471bc24792f2c(cx, fp.wrapping_add(8192), v45, 0u64, 0u32, v22, v49);
					v52 = bsl_w(v45, v51, v22);
					if v46 {
						v55 = v21.wrapping_add(1u32);
						(v20, v21, v22) = (v45, v55, v52);
						continue 'l1;
					} else {
						v25 = v52;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v26 = i86097075667e1903(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v25, 24301u64);
		v27 = lda_u64(a0, v5);
		v29 = lda_u64_o(add64(v27, splat64(616u64 as u64)), v5);
		v31 = add64(v27, v29);
		v32 = lda_u64(a0, v5);
		v34 = lda_u32_o(add64(v32, splat64(632u64 as u64)), v5);
		v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
		v36 = add64(v35, splat64(1u64 as u64));
		v39 = cat_w(and_r((lo::<1, 2>(v26)), v34), R([vdupq_n_u32(0); 1]));
		(v58, v59, v60, v61, v62) = (v5, 0u64, v39, splat(v18 as u32), v11);
		'l9: loop {
			'b14: {
				v63 = any(&v58);
				if v63 {
					v71 = lt64(splat64(v59 as u64), v36);
					v72 = and_r(v58, v71);
					v73 = any(&v72);
					if v73 {
						'b18: {
							v76 = lo::<1, 2>(v60);
							v80 = { let mut b = bits(&v72); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v31, mul64(cat_w(v76, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v82 = ceq_r(v80, splat(0u32 as u32));
							v83 = and_r(v72, v82);
							v84 = bsl_r(v83, splat((0i64 as i32) as u32), v61);
							v85 = orr_r(v62, v83);
							v86 = bic_r(v72, v85);
							v87 = any(&v86);
							if v87 {
								(v97, v98, v99) = (v86, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l17: loop {
									'b25: {
										v100 = any(&v97);
										if v100 {
											v108 = lda_u32(add64(a1, splat64(56u64 as u64)), v97);
											v111 = and_r(clt_r(splat(v98 as u32), v108), v99);
											v112 = and_r(v97, v111);
											v113 = any(&v112);
											if v113 {
												v116 = lda_u64(a0, v112);
												v118 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(8192), v112, v116, sub_r(v80, splat(1u32 as u32)), splat(v98 as u32));
												v119 = iaeac84f1e04a0895(cx, fp.wrapping_add(8192), v112, a1, a2, splat(v98 as u32));
												v121 = bsl_r(v112, eq64(v118, v119), v99);
												v122 = bic_r(v112, v85);
												v123 = any(&v122);
												if v123 {
													v126 = v98.wrapping_add(1u32);
													(v97, v98, v99) = (v122, v126, v121);
													continue 'l17;
												} else {
													v102 = v121;
													break 'b25;
												}
											} else {
												v102 = v99;
												break 'b25;
											}
										} else {
											v102 = v99;
											break 'b25;
										}
									}
									v103 = v102;
									v104 = and_r(v86, v103);
									v105 = any(&v104);
									if v105 {
										v129 = lda_u64(a0, v104);
										v130 = i5b64bcb3e21158fa(cx, fp.wrapping_add(8192), v104, v129, v76);
										v131 = bsl_r(v104, v130, v84);
										v132 = orr_r(v85, v104);
										(v92, v93) = (v132, v131);
										break 'b18;
									} else {
										(v92, v93) = (v85, v84);
										break 'b18;
									}
								}
							} else {
								(v92, v93) = (v85, v84);
								break 'b18;
							}
						}
						v94 = bic_r(v72, v92);
						v95 = any(&v94);
						if v95 {
							v135 = v59.wrapping_add(1u64);
							v137 = and_r(add64(v60, splat64(1u64 as u64)), v35);
							(v58, v59, v60, v61, v62) = (v94, v135, v137, v93, v92);
							continue 'l9;
						} else {
							(v65, v66) = (v92, v93);
							break 'b14;
						}
					} else {
						(v65, v66) = (v62, v61);
						break 'b14;
					}
				} else {
					(v65, v66) = (v62, v61);
					break 'b14;
				}
			}
			v67 = bic_r(v5, v65);
			return bsl_r(v67, splat((0i64 as i32) as u32), v66);
		}
	}
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac4f400b67d98258(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v33: u64;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<1, 2>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i6e736ad61a2f86df(cx, fp.wrapping_add(9216), v28, a0, a3, v36);
					v38 = i6e736ad61a2f86df(cx, fp.wrapping_add(9216), v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}


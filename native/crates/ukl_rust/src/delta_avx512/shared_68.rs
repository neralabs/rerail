//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9b52a59165eaba3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v58: u32;
	let mut v65: u64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v234: u64;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v142: R<1>;
	let mut v243: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v655: u64;
	let mut v656: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v339: R<1>;
	let mut v356: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v392: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v464: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v495: bool;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v486: u32;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v497: R<1>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v498: u64;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v523: u64;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v565: bool;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v620: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v573: u64;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v586: R<1>;
	v14 = k;
	v58 = 0u32;
	v65 = 0u64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v14, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 15] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v145 = fla((cx.fp as u64).wrapping_add(20992), 176);
			v146 = fla((cx.fp as u64).wrapping_add(26624), 176);
			iabd32472a7aca492(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v90, v93);
			v148 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v14, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v14, 176);
			v151 = (cx.fp as u64).wrapping_add(32256);
			v153 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v153);
			v155 = (cx.fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v155 as u64) as *mut u8, 0, 16);
			(((v155 as u64)) as *mut u64).write_unaligned(v154);
			v158 = (cx.fp as u64).wrapping_add(46856);
			v160 = (((v154.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v158 as u64)) as *mut u32).write_unaligned(v160);
			v162 = (cx.fp as u64).wrapping_add(47616);
			core::ptr::copy((v155 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			v164 = (cx.fp as u64).wrapping_add(32768);
			core::ptr::copy((v162 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
			core::ptr::copy((v164 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
			v168 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v168);
			v171 = (((v90.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v171);
			v173 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v174 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v176 = lda_u32(add64(v174, splat64(332u64 as u64)), v14);
			v179 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v180 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = sub_r(v176, splat(1u32 as u32));
			v183 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v184 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 176)) as *const u64).read_unaligned();
			iaf02a7dbb201c995(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v184, v182);
			v186 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v14, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v14, 24);
			v189 = i02a5fc903ad05638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v180);
			v190 = i1682f75190108d32(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, splat64(v151 as u64), v180, v189);
			v192 = ceq_r(v190, splat(4294967295u32 as u32));
			v193 = bic_r(v14, v192);
			v194 = bsl_r(v193, splat(0u32 as u32), v176);
			v195 = add_r(v194, splat(2u32 as u32));
			v197 = add_r(v195, mul_r(splat(2u32 as u32), v179));
			v198 = fla((cx.fp as u64).wrapping_add(46592), 16);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v14, 16);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v201 = fla((cx.fp as u64).wrapping_add(46600), 16);
			v202 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v206 = lda_u32(add64(v200, cat_w(add_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v14, 16);
			v208 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v208, cat_w(add_r(v209, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v14, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v14, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			v230 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v227, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v234 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v238 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v240, v241, v242) = (v14, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v243 = any(&v240);
					if v243 {
						v247 = clt_r(v241, v197);
						v248 = and_r(v240, v247);
						v249 = any(&v248);
						if v249 {
							'b24: {
								v252 = (words1(v241)[first(&v248) & 15] as u32);
								v253 = i6688be842e0ce4c6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v145, v169, v194, v197, v252, v238, a30, a31, a27);
								v256 = bsl_r(v248, splat(((v253.wrapping_shr(32u64 as u32) as u32)) as u32), v241);
								v259 = clt_r(a30, splat(((v253 as u32)) as u32));
								v260 = and_r(v248, v259);
								v261 = bic_r(v248, v259);
								v263 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v265 = ld_u32(base_on(&v260, 0u64.wrapping_add((v238 as u64))), ix_on(v260, a30), 4);
								v266 = bsl_r(v261, splat(4294967295u32 as u32), v265);
								v267 = fla((cx.fp as u64).wrapping_add(38680), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38680)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v269 = fla((cx.fp as u64).wrapping_add(38681), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38681)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v271 = fla((cx.fp as u64).wrapping_add(38684), 32);
								{ let i = words1(iota(0)); stj_u32(v248, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38684)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v274 = cne_r(v266, splat(4294967295u32 as u32));
								v275 = and_r(v248, v274);
								v276 = any(&v275);
								if v276 {
									v279 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v280 = fla((cx.fp as u64).wrapping_add(39680), 32);
									ic7117adfb0f06854(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v275, v145, v169, v172, v194, v266);
									v282 = fla((cx.fp as u64).wrapping_add(54272), 32);
									cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(54272), &v275, 32);
									cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(39680), &v275, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v287 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v288 = v287;
								v289 = and_r(v248, v288);
								v290 = bic_r(v248, v288);
								v291 = any(&v289);
								if v291 {
									v293 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v294 = i02a5fc903ad05638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v289, v293);
									v297 = v294;
									break 'b27;
								} else {
									v297 = splat64(v65 as u64);
									break 'b27;
								}
							}
							'b30: {
								v298 = bsl_w(v290, splat64(0u64 as u64), v297);
								v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v300 = v299;
								v301 = and_r(v248, v300);
								v302 = bic_r(v248, v300);
								v303 = any(&v301);
								if v303 {
									v305 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v306 = i1682f75190108d32(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v301, splat64(v151 as u64), v305, v298);
									v309 = v306;
									break 'b30;
								} else {
									v309 = splat(v58 as u32);
									break 'b30;
								}
							}
							v310 = bsl_r(v302, splat(4294967295u32 as u32), v309);
							v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v312 = v311;
							v313 = and_r(v248, v312);
							v314 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v315 = and_r(v311, v314);
							v316 = ceq_r(v310, splat(4294967295u32 as u32));
							v317 = and_r(v315, v316);
							v318 = mul_r(splat(2u32 as u32), a30);
							v321 = add64(splat64(a28 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v322 = v317;
							v323 = bic_r(v248, v322);
							{ let i = words1(v318); stj_u32(v248, bsl_r(v323, splat(4294967295u32 as u32), v266), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v326 = add_r(v318, splat(1u32 as u32));
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = lo::<1, 2>(v298);
							{ let i = words1(v326); stj_u32(v248, v330, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v334, v335, v336) = (v248, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v337 = any(&v334);
									if v337 {
										v348 = and_r(v317, clt_r(v335, a30));
										v351 = and_r(v348, ceq_r(v336, splat(4294967295u32 as u32)));
										v352 = and_r(v334, v351);
										v353 = any(&v352);
										if v353 {
											'b41: {
												v356 = mul_r(splat(2u32 as u32), v335);
												v359 = add64(splat64(a28 as u64), mul64(cat_w(v356, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v360 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v352, v356), 4);
												v361 = cne_r(v360, splat(4294967295u32 as u32));
												v362 = v361;
												v363 = and_r(v352, v362);
												v364 = add_r(v356, splat(1u32 as u32));
												v368 = ld_u32(base_on(&v363, 0u64.wrapping_add((a28 as u64))), ix_on(v363, v364), 4);
												v370 = and_r(v361, ceq_r(v368, v330));
												v371 = v370;
												v372 = and_r(v352, v371);
												v373 = any(&v372);
												if v373 {
													v376 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v372, v356), 4);
													v377 = fla((cx.fp as u64).wrapping_add(41984), 32);
													ic7117adfb0f06854(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v145, v169, v172, v194, v376);
													v379 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v372, 32);
													v381 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v382 = i41d684ff7d22411c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v377, v381);
													v383 = bsl_r(v372, v382, v370);
													v386 = v383;
													break 'b41;
												} else {
													v386 = v370;
													break 'b41;
												}
											}
											v387 = v386;
											v388 = and_r(v352, v387);
											v389 = bsl_r(v388, v335, v336);
											if v353 {
												v392 = bsl_r(v352, add_r(v335, splat(1u32 as u32)), v335);
												(v334, v335, v336) = (v352, v392, v389);
												continue 'l31;
											} else {
												v339 = v389;
												break 'b36;
											}
										} else {
											v339 = v336;
											break 'b36;
										}
									} else {
										v339 = v336;
										break 'b36;
									}
								}
								'b42: {
									v341 = and_r(v317, ceq_r(v339, splat(4294967295u32 as u32)));
									v342 = v341;
									v343 = and_r(v248, v342);
									v344 = bic_r(v248, v342);
									v345 = any(&v343);
									if v345 {
										v395 = fla((cx.fp as u64).wrapping_add(38656), 32);
										v396 = i96102b45c8388603(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v343, v395);
										v399 = v396;
										break 'b42;
									} else {
										v399 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b48: {
									v400 = bsl_r(v344, splat(0u32 as u32), v399);
									v401 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v402 = bsl_r(v344, splat(0u32 as u32), splat(1u32 as u32));
									v403 = fla((cx.fp as u64).wrapping_add(42496), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v402, a30, a31, a27);
									v405 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v248, 8);
									v408 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v409 = fla((cx.fp as u64).wrapping_add(43008), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v400, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(43008), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(43008), &v248, 8);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v248, 16);
									v414 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v415 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v419 = lda_u32(add64(v414, cat_w(add_r(v415, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v248, 16);
									v421 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v422 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v426 = lda_u32(add64(v421, cat_w(add_r(v422, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v248, 16);
									v428 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v429 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v433 = lda_u32(add64(v428, cat_w(add_r(v429, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									v434 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v437 = and_r(v341, clt_r(add_r(v419, v434), v213));
									v438 = v437;
									v439 = and_r(v248, v438);
									v440 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v444 = and_r(v437, cle_r(add_r(add_r(v426, v440), v400), v220));
									v445 = v444;
									v446 = and_r(v248, v445);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v451 = and_r(v444, clt_r(add_r(v433, v447), v230));
									v452 = and_r(v248, v451);
									v453 = any(&v452);
									if v453 {
										cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v452, 16);
										v456 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
										v457 = add_r(v456, splat(88u32 as u32));
										v460 = and_r(v457, splat(((!0u32)) as u32));
										v461 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
										v464 = lda_u32(add64(v461, cat_w(v457, R([vdupq_n_u32(0); 1]))), v452);
										v468 = add_r(add_r(v460, mul_r(v464, splat((1i64 as i32) as u32))), v426);
										v469 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v470 = add_r(v468, v469);
										v471 = fla((cx.fp as u64).wrapping_add(44800), 4);
										v472 = fla((cx.fp as u64).wrapping_add(38664), 32);
										v473 = ld_u32(((cx.fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v452, v473, |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v492, v493, v494) = (v452, v242, v470);
										'l47: loop {
											'b55: {
												v495 = any(&v492);
												if v495 {
													v548 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v549 = fla((cx.fp as u64).wrapping_add(45056), 4);
													v550 = i950717e343e8db35(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v548, v471, v549);
													v551 = bsl_r(v492, v550, v493);
													v552 = cne_r(v550, splat(0u32 as u32));
													v555 = and_r(v552, cne_r(v551, splat(4294967295u32 as u32)));
													v556 = and_r(v492, v555);
													v557 = any(&v556);
													if v557 {
														(v562, v563, v564) = (v556, splat(0u32 as u32), v494);
														'l57: loop {
															v565 = any(&v562);
															if v565 {
																v568 = clt_r(v563, v551);
																v569 = and_r(v562, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = (((v151 as u64)) as *const u64).read_unaligned();
																	v575 = bsl_r(v569, add_r(v564, splat(1u32 as u32)), v564);
																	v577 = add64(splat64(v573 as u64), cat_w(v564, R([vdupq_n_u32(0); 1])));
																	v578 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(16 * r))));
																	{ let i = words1(v564); stj_u8(v569, and_r(R(core::array::from_fn(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v563).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v573 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v570 {
																		v586 = bsl_r(v569, add_r(v563, splat(1u32 as u32)), v563);
																		(v562, v563, v564) = (v569, v586, v575);
																		continue 'l57;
																	} else {
																		(v492, v493, v494) = (v556, v551, v575);
																		continue 'l47;
																	}
																} else {
																	(v492, v493, v494) = (v556, v551, v564);
																	continue 'l47;
																}
															} else {
																(v492, v493, v494) = (v556, v551, v564);
																continue 'l47;
															}
														}
													} else {
														v497 = v551;
														break 'b55;
													}
												} else {
													v497 = v493;
													break 'b55;
												}
											}
											v498 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v452, 16);
											v500 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v501 = add_r(v500, splat(64u32 as u32));
											v502 = (!7u32);
											v504 = and_r(v501, splat(v502 as u32));
											v505 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v508 = lda_u32(add64(v505, cat_w(v501, R([vdupq_n_u32(0); 1]))), v452);
											v511 = add_r(v504, mul_r(v508, splat((8i64 as i32) as u32)));
											v512 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v515 = add_r(v511, mul_r(splat(8u32 as u32), add_r(v419, v512)));
											v517 = add64(splat64(v498 as u64), cat_w(v515, R([vdupq_n_u32(0); 1])));
											v518 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v515); stj_u64(v452, cat_w(add_r(add_r(v426, v518), v400), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v498 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v523 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 16], &v452, 16);
											v525 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v526 = add_r(v525, splat(72u32 as u32));
											v528 = and_r(v526, splat(v502 as u32));
											v529 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v532 = lda_u32(add64(v529, cat_w(v526, R([vdupq_n_u32(0); 1]))), v452);
											v535 = add_r(v528, mul_r(v532, splat((8i64 as i32) as u32)));
											v536 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v539 = add_r(v535, mul_r(splat(8u32 as u32), add_r(v419, v536)));
											{ let i = words1(v539); stj_u64(v452, v298, |j| ((0u64.wrapping_add((v523 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v543 = add_r(v206, v419);
											v544 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v546 = bsl_r(v452, add_r(v543, v544), splat(4294967295u32 as u32));
											(v477, v478) = (v546, v497);
											break 'b48;
										}
									} else {
										(v477, v478) = (splat(4294967295u32 as u32), v242);
										break 'b48;
									}
								}
								'b56: {
									{ let i = words1(a30); stj_u32(v248, v477, |j| ((0u64.wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v481 = bic_r(v248, v451);
									v483 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v484 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v486 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), v400), a30, a31, a27);
									{ let i = words1(iota(0)); stj_u32(v248, splat(v486 as u32), |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v489 = and_r(v248, v104);
									v490 = any(&v489);
									if v490 {
										v589 = (words1(v206)[first(&v489) & 15] as u32);
										v590 = (words1(v419)[first(&v489) & 15] as u32);
										v591 = (words1(v433)[first(&v489) & 15] as u32);
										v592 = (words1(v426)[first(&v489) & 15] as u32);
										v593 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44800)) as *const u32).add(16 * r))));
										v594 = (((cx.fp as u64).wrapping_add(44800).wrapping_add(first(&v489) as u64 * 4)) as *const u32).read_unaligned();
										i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v489, v151, v589, v590, v483, v591, v592, v594);
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b64: {
									v599 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v600 = v599;
									v601 = and_r(v248, v600);
									v602 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
									v605 = and_r(v599, cne_r(v602, splat(4294967295u32 as u32)));
									v606 = and_r(v248, v605);
									v607 = any(&v606);
									if v607 {
										'b67: {
											v609 = fla((cx.fp as u64).wrapping_add(45056), 4);
											{ let i = words1(iota(0)); stj_u32(v606, v310, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v611 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v614 = and_r(ceq_r(v611, R([vdupq_n_u32(0); 1])), v316);
											v615 = and_r(v606, v614);
											v616 = bic_r(v606, v614);
											v617 = any(&v615);
											if v617 {
												v623 = fla((cx.fp as u64).wrapping_add(38656), 32);
												v624 = i1682f75190108d32(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v615, splat64(v151 as u64), v623, v298);
												v625 = cne_r(v624, splat(4294967295u32 as u32));
												v626 = v625;
												v627 = and_r(v615, v626);
												v628 = add_r(v206, v419);
												v629 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v633 = and_r(v625, clt_r(v624, add_r(v628, v629)));
												v634 = bic_r(v615, v633);
												{ let i = words1(iota(0)); stj_u32(v615, bsl_r(v634, splat(0u32 as u32), v624), |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v639 = v624;
												break 'b67;
											} else {
												v639 = v478;
												break 'b67;
											}
										}
										v640 = and_r(v616, v342);
										v641 = bic_r(v616, v342);
										{ let i = words1(iota(0)); stj_u32(v640, v477, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v643 = and_r(v641, v322);
										v647 = ld_u32(base_on(&v643, 0u64.wrapping_add((v234 as u64))), ix_on(v643, v339), 4);
										{ let i = words1(iota(0)); stj_u32(v643, v647, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v649 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
										v651 = add64(splat64(v169 as u64), cat_w(v649, R([vdupq_n_u32(0); 1])));
										v652 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(16 * r))));
										{ let i = words1(v649); stj_u32(v606, v652, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v620 = v639;
										break 'b64;
									} else {
										v620 = v478;
										break 'b64;
									}
								}
								(v240, v241, v242) = (v248, v256, v620);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v106 {
					v655 = v101.wrapping_add(380u64);
					v656 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v105) as u64 * 176)) as *const u32).read_unaligned();
					(((v655 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v656)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9c095c23920247a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i8d566679f380de6d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20) & 15] as u32);
					v27 = ic41500adf8cdab4a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9ead12a30d650da(cx: Cx) {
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
	iac01cc31f11d96b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2a17ac47d301c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4ca886a75823a6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v36: u32;
	let mut v49: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v95: u32;
	let mut v71: u32;
	let mut v76: u64;
	let mut v80: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v87: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v133: bool;
	let mut v149: u32;
	let mut v510: u32;
	let mut v520: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v531: u32;
	let mut v156: u32;
	let mut v220: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v541: u32;
	let mut v549: u32;
	let mut v201: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: u32;
	let mut v233: u32;
	let mut v173: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v234: bool;
	let mut v180: u32;
	let mut v231: u32;
	let mut v261: bool;
	let mut v258: bool;
	let mut v242: u32;
	let mut v264: bool;
	let mut v267: bool;
	let mut v251: u32;
	let mut v252: u32;
	let mut v253: bool;
	let mut v312: bool;
	let mut v306: u8;
	let mut v307: u32;
	let mut v309: bool;
	let mut v271: bool;
	let mut v272: u32;
	let mut v278: u8;
	let mut v280: bool;
	let mut v281: u32;
	let mut v326: bool;
	let mut v324: bool;
	let mut v330: bool;
	let mut v333: bool;
	let mut v283: u32;
	let mut v287: bool;
	let mut v314: u32;
	let mut v315: bool;
	let mut v290: bool;
	let mut v293: bool;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: bool;
	let mut v340: u32;
	let mut v342: bool;
	let mut v345: bool;
	let mut v433: bool;
	let mut v357: bool;
	let mut v354: bool;
	let mut v441: u32;
	let mut v449: u32;
	let mut v360: bool;
	let mut v363: bool;
	let mut v396: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v406: u8;
	let mut v407: u32;
	let mut v409: bool;
	let mut v412: u32;
	let mut v472: u32;
	let mut v499: u64;
	let mut v367: bool;
	let mut v368: u32;
	let mut v375: u8;
	let mut v377: bool;
	let mut v378: u32;
	let mut v415: bool;
	let mut v478: u64;
	let mut v481: u32;
	let mut v506: u32;
	let mut v419: bool;
	let mut v422: bool;
	let mut v484: u32;
	let mut v380: u32;
	let mut v384: bool;
	let mut v387: bool;
	let mut v390: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v26 = 0u32;
	'l1: loop {
		'b6: {
			v27 = (v26 as u64);
			v28 = a3.wrapping_add(v27);
			v30 = (((a0.wrapping_add(v27) as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v30);
			v32 = any(&v6);
			if v32 {
				v36 = v26.wrapping_add(4u32);
				if v32 {
					if ((v36 < 128u32)) {
						v26 = v36;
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
		'b11: {
			if ((a2 == 0u32)) {
				v49 = true;
				break 'b11;
			} else {
				'b15: {
					v46 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v46)) {
						(v51, v52) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v54 = 64u32.wrapping_add(v51.wrapping_mul(16u32));
								v57 = (((a0.wrapping_add(((v54 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v57 & 1u32)) != 0u32)) {
									v65 = v52;
									break 'b20;
								} else {
									if v32 {
										'b33: {
											if v32 {
												v71 = 0u32;
												'l32: loop {
													v76 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v71) as u64)));
													v80 = (((a0.wrapping_add(((v54.wrapping_add(v71) as u64))) as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v80);
													if v32 {
														v87 = v71.wrapping_add(4u32);
														if v32 {
															if ((v87 < 16u32)) {
																v71 = v87;
																continue 'l32;
															} else {
																break 'b33;
															}
														} else {
															break 'b33;
														}
													} else {
														break 'b33;
													}
												}
											} else {
												break 'b33;
											}
										}
										v83 = v52.wrapping_add(1u32);
										v65 = v83;
										break 'b20;
									} else {
										v65 = v52;
										break 'b20;
									}
								}
							}
							if v32 {
								v95 = v51.wrapping_add(1u32);
								if v32 {
									if ((v95 < v46)) {
										(v51, v52) = (v95, v65);
										continue 'l14;
									} else {
										v61 = v65;
										break 'b15;
									}
								} else {
									v61 = v65;
									break 'b15;
								}
							} else {
								v61 = v65;
								break 'b15;
							}
						}
					} else {
						v61 = 0u32;
						break 'b15;
					}
				}
				if v32 {
					'b29: {
						v104 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v108 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v110 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v110 != 0u32)) {
							v116 = 1u32;
							break 'b29;
						} else {
							v116 = 0u32;
							break 'b29;
						}
					}
					'b41: {
						if v32 {
							(v118, v119, v120) = (16u32, v61, true);
							'l40: loop {
								'b51: {
									if v32 {
										(v127, v128, v129, v130, v131, v132) = (v6, v12, 0u32, 0u32, v119, v120);
										'l50: loop {
											'b63: {
												v133 = any(&v127);
												if v133 {
													if ((0u32 < v106)) {
														(v140, v141) = (0u32, 4294967295u32);
														'l67: loop {
															'b81: {
																v143 = v104.wrapping_add(8u32.wrapping_mul(v140));
																v146 = (((a1.wrapping_add(((v143 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v146 != a2)) {
																	v156 = v141;
																	break 'b81;
																} else {
																	if v133 {
																		'b105: {
																			v163 = (((a1.wrapping_add(((v143.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v164 = v163.wrapping_shr(16u32 as u32);
																			if v133 {
																				(v169, v170) = (0u32, 0u32);
																				'l104: loop {
																					v173 = v170.wrapping_add(((v164.wrapping_shr(v169 as u32) & 1u32)));
																					if v133 {
																						v180 = v169.wrapping_add(1u32);
																						if v133 {
																							if ((v180 < 32u32)) {
																								(v169, v170) = (v180, v173);
																								continue 'l104;
																							} else {
																								v175 = v173;
																								break 'b105;
																							}
																						} else {
																							v175 = v173;
																							break 'b105;
																						}
																					} else {
																						v175 = v173;
																						break 'b105;
																					}
																				}
																			} else {
																				v175 = 0u32;
																				break 'b105;
																			}
																		}
																		if ((v175 == v118)) {
																			'b133: {
																				if ((v129 == 0u32)) {
																					break 'b133;
																				} else {
																					if ((v164 > v130)) {
																						break 'b133;
																					} else {
																						v156 = v141;
																						break 'b81;
																					}
																				}
																			}
																			if ((v141 == 4294967295u32)) {
																				v156 = v164;
																				break 'b81;
																			} else {
																				if ((v164 < v141)) {
																					v156 = v164;
																					break 'b81;
																				} else {
																					v156 = v141;
																					break 'b81;
																				}
																			}
																		} else {
																			v156 = v141;
																			break 'b81;
																		}
																	} else {
																		v156 = v141;
																		break 'b81;
																	}
																}
															}
															if v133 {
																v201 = v140.wrapping_add(1u32);
																if v133 {
																	if ((v201 < v106)) {
																		(v140, v141) = (v201, v156);
																		continue 'l67;
																	} else {
																		v149 = v156;
																		break 'b63;
																	}
																} else {
																	v149 = v156;
																	break 'b63;
																}
															} else {
																v149 = v156;
																break 'b63;
															}
														}
													} else {
														v149 = 4294967295u32;
														break 'b63;
													}
												} else {
													v149 = 4294967295u32;
													break 'b63;
												}
											}
											'b78: {
												if v133 {
													if ((v149 == 4294967295u32)) {
														v220 = orr_r(v128, v127);
														(v212, v213, v214, v215, v216) = (v220, v129, v130, v131, v132);
														break 'b78;
													} else {
														if v133 {
															'b108: {
																v223 = if any(&v127) { 1u32 } else { v129 };
																v224 = if any(&v127) { v149 } else { v130 };
																if v133 {
																	if ((0u32.wrapping_add(v116) < v108)) {
																		(v227, v228) = (0u32, v116);
																		'l119: loop {
																			v231 = v228.wrapping_add(((v149.wrapping_shr(v227 as u32) & 1u32)));
																			if v133 {
																				v242 = v227.wrapping_add(1u32);
																				if v133 {
																					if ((v242.wrapping_add(v116) < v108)) {
																						(v227, v228) = (v242, v231);
																						continue 'l119;
																					} else {
																						v233 = v231;
																						break 'b108;
																					}
																				} else {
																					v233 = v231;
																					break 'b108;
																				}
																			} else {
																				v233 = v231;
																				break 'b108;
																			}
																		}
																	} else {
																		v233 = v116;
																		break 'b108;
																	}
																} else {
																	v233 = v116;
																	break 'b108;
																}
															}
															'b130: {
																v234 = (v233 <= v108);
																if v133 {
																	'b138: {
																		v261 = (0u32.wrapping_add(v116) < v108);
																		if v261 {
																			v264 = if any(&v127) { v234 } else { v261 };
																			v267 = v264;
																			break 'b138;
																		} else {
																			v267 = v261;
																			break 'b138;
																		}
																	}
																	if v267 {
																		(v251, v252, v253) = (0u32, 0u32, v234);
																		'l151: loop {
																			'b159: {
																				if ((((v149.wrapping_shr(v251 as u32) & 1u32)) == 0u32)) {
																					(v271, v272) = (v253, v252);
																					break 'b159;
																				} else {
																					v278 = (((a3.wrapping_add(((48u32.wrapping_add(v252) as u64))) as u64)) as *const u8).read_unaligned();
																					v280 = (((v278 as u32)) == v251);
																					v281 = v252.wrapping_add(1u32);
																					(v271, v272) = (v280, v281);
																					break 'b159;
																				}
																			}
																			if v133 {
																				v283 = v251.wrapping_add(1u32);
																				if v133 {
																					'b179: {
																						v287 = (v283.wrapping_add(v116) < v108);
																						if v287 {
																							v290 = if any(&v127) { v271 } else { v287 };
																							v293 = v290;
																							break 'b179;
																						} else {
																							v293 = v287;
																							break 'b179;
																						}
																					}
																					if v293 {
																						(v251, v252, v253) = (v283, v272, v271);
																						continue 'l151;
																					} else {
																						v258 = v271;
																						break 'b130;
																					}
																				} else {
																					v258 = v271;
																					break 'b130;
																				}
																			} else {
																				v258 = v271;
																				break 'b130;
																			}
																		}
																	} else {
																		v258 = v234;
																		break 'b130;
																	}
																} else {
																	v258 = v234;
																	break 'b130;
																}
															}
															if v133 {
																'b154: {
																	if v258 {
																		if ((v116 != 0u32)) {
																			v306 = (((a3.wrapping_add(((48u32.wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v307 = (v306 as u32);
																			v309 = (v307 == v108.wrapping_sub(1u32));
																			v312 = v309;
																			break 'b154;
																		} else {
																			v312 = v258;
																			break 'b154;
																		}
																	} else {
																		v312 = v258;
																		break 'b154;
																	}
																}
																'b162: {
																	if v133 {
																		'b165: {
																			v326 = (0u32 < v131);
																			if v326 {
																				v330 = if any(&v127) { ((!v312)) } else { v326 };
																				v333 = v330;
																				break 'b165;
																			} else {
																				v333 = v326;
																				break 'b165;
																			}
																		}
																		if v333 {
																			(v314, v315) = (0u32, v312);
																			'l176: loop {
																				'b186: {
																					v317 = 64u32.wrapping_add(v314.wrapping_mul(16u32));
																					v320 = (((a3.wrapping_add(((v317 as u64))) as u64)) as *const u32).read_unaligned();
																					v322 = (((v320 & 1u32)) != 0u32);
																					if v322 {
																						v340 = (((a3.wrapping_add(((v317.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v342 = if any(&v127) { ((v340 >= v233)) } else { v322 };
																						v345 = v342;
																						break 'b186;
																					} else {
																						v345 = v322;
																						break 'b186;
																					}
																				}
																				'b196: {
																					if v133 {
																						'b199: {
																							v357 = (0u32.wrapping_add(v116) < v108);
																							if v357 {
																								v360 = if any(&v127) { v345 } else { v357 };
																								v363 = v360;
																								break 'b199;
																							} else {
																								v363 = v357;
																								break 'b199;
																							}
																						}
																						if v363 {
																							(v347, v348, v349) = (0u32, 0u32, v345);
																							'l213: loop {
																								'b230: {
																									if ((((v149.wrapping_shr(v347 as u32) & 1u32)) == 0u32)) {
																										(v367, v368) = (v349, v348);
																										break 'b230;
																									} else {
																										v375 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v348) as u64))) as u64)) as *const u8).read_unaligned();
																										v377 = (((v375 as u32)) == v347);
																										v378 = v348.wrapping_add(1u32);
																										(v367, v368) = (v377, v378);
																										break 'b230;
																									}
																								}
																								if v133 {
																									v380 = v347.wrapping_add(1u32);
																									if v133 {
																										'b248: {
																											v384 = (v380.wrapping_add(v116) < v108);
																											if v384 {
																												v387 = if any(&v127) { v367 } else { v384 };
																												v390 = v387;
																												break 'b248;
																											} else {
																												v390 = v384;
																												break 'b248;
																											}
																										}
																										if v390 {
																											(v347, v348, v349) = (v380, v368, v367);
																											continue 'l213;
																										} else {
																											v354 = v367;
																											break 'b196;
																										}
																									} else {
																										v354 = v367;
																										break 'b196;
																									}
																								} else {
																									v354 = v367;
																									break 'b196;
																								}
																							}
																						} else {
																							v354 = v345;
																							break 'b196;
																						}
																					} else {
																						v354 = v345;
																						break 'b196;
																					}
																				}
																				'b209: {
																					if v133 {
																						if v354 {
																							if ((v116 != 0u32)) {
																								v406 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v407 = (v406 as u32);
																								v409 = (v407 == v108.wrapping_sub(1u32));
																								v396 = v409;
																								break 'b209;
																							} else {
																								v396 = v354;
																								break 'b209;
																							}
																						} else {
																							v396 = v354;
																							break 'b209;
																						}
																					} else {
																						v396 = v315;
																						break 'b209;
																					}
																				}
																				if v133 {
																					v412 = v314.wrapping_add(1u32);
																					if v133 {
																						'b237: {
																							v415 = (v412 < v131);
																							if v415 {
																								v419 = if any(&v127) { ((!v396)) } else { v415 };
																								v422 = v419;
																								break 'b237;
																							} else {
																								v422 = v415;
																								break 'b237;
																							}
																						}
																						if v422 {
																							(v314, v315) = (v412, v396);
																							continue 'l176;
																						} else {
																							v324 = v396;
																							break 'b162;
																						}
																					} else {
																						v324 = v396;
																						break 'b162;
																					}
																				} else {
																					v324 = v396;
																					break 'b162;
																				}
																			}
																		} else {
																			v324 = v312;
																			break 'b162;
																		}
																	} else {
																		v324 = v312;
																		break 'b162;
																	}
																}
																if v133 {
																	if v324 {
																		(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																		break 'b78;
																	} else {
																		if v133 {
																			'b187: {
																				if ((v131 == 4u32)) {
																					break 'b187;
																				} else {
																					if ((v233 > 8u32)) {
																						break 'b187;
																					} else {
																						if v133 {
																							'b204: {
																								v441 = 64u32.wrapping_add(v131.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v441 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v441.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v233);
																								v449 = v441.wrapping_add(8u32);
																								(((a3.wrapping_add(((v449 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v441.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v133 {
																									if ((0u32.wrapping_add(v116) < v108)) {
																										(v459, v460) = (0u32, 0u32);
																										'l210: loop {
																											'b226: {
																												if ((((v149.wrapping_shr(v459 as u32) & 1u32)) == 0u32)) {
																													v472 = v460;
																													break 'b226;
																												} else {
																													if v133 {
																														v478 = a3.wrapping_add(((v449.wrapping_add(v460) as u64)));
																														(((v478 as u64)) as *mut u8).write_unaligned(((v459 as u8)));
																														v481 = v460.wrapping_add(1u32);
																														v472 = v481;
																														break 'b226;
																													} else {
																														v472 = v460;
																														break 'b226;
																													}
																												}
																											}
																											if v133 {
																												v484 = v459.wrapping_add(1u32);
																												if v133 {
																													if ((v484.wrapping_add(v116) < v108)) {
																														(v459, v460) = (v484, v472);
																														continue 'l210;
																													} else {
																														break 'b204;
																													}
																												} else {
																													break 'b204;
																												}
																											} else {
																												break 'b204;
																											}
																										}
																									} else {
																										break 'b204;
																									}
																								} else {
																									break 'b204;
																								}
																							}
																							if v133 {
																								'b229: {
																									if ((v116 != 0u32)) {
																										v499 = a3.wrapping_add(((v449.wrapping_add(v233).wrapping_sub(1u32) as u64)));
																										(((v499 as u64)) as *mut u8).write_unaligned(((v108.wrapping_sub(1u32) as u8)));
																										break 'b229;
																									} else {
																										break 'b229;
																									}
																								}
																								v506 = if any(&v127) { v131.wrapping_add(1u32) } else { v131 };
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v506, v132);
																								break 'b78;
																							} else {
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																								break 'b78;
																							}
																						} else {
																							(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																							break 'b78;
																						}
																					}
																				}
																			}
																			v433 = if any(&v127) { false } else { v132 };
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v433);
																			break 'b78;
																		} else {
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																			break 'b78;
																		}
																	}
																} else {
																	(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																	break 'b78;
																}
															} else {
																(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																break 'b78;
															}
														} else {
															(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
															break 'b78;
														}
													}
												} else {
													(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
													break 'b78;
												}
											}
											v217 = bic_r(v127, v212);
											v218 = any(&v217);
											if v218 {
												(v127, v128, v129, v130, v131, v132) = (v217, v212, v213, v214, v215, v216);
												continue 'l50;
											} else {
												(v135, v136) = (v215, v216);
												break 'b51;
											}
										}
									} else {
										(v135, v136) = (v119, v120);
										break 'b51;
									}
								}
								if v32 {
									v510 = v118.wrapping_sub(1u32);
									if v32 {
										if ((v510 >= 1u32)) {
											(v118, v119, v120) = (v510, v135, v136);
											continue 'l40;
										} else {
											(v122, v123) = (v135, v136);
											break 'b41;
										}
									} else {
										(v122, v123) = (v135, v136);
										break 'b41;
									}
								} else {
									(v122, v123) = (v135, v136);
									break 'b41;
								}
							}
						} else {
							(v122, v123) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b60: {
							if v32 {
								if ((v122 < 4u32)) {
									v520 = v122;
									'l66: loop {
										'b80: {
											if v32 {
												v531 = 0u32;
												'l79: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v520.wrapping_mul(16u32)).wrapping_add(v531) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v541 = v531.wrapping_add(4u32);
														if v32 {
															if ((v541 < 16u32)) {
																v531 = v541;
																continue 'l79;
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													} else {
														break 'b80;
													}
												}
											} else {
												break 'b80;
											}
										}
										if v32 {
											v549 = v520.wrapping_add(1u32);
											if v32 {
												if ((v549 < 4u32)) {
													v520 = v549;
													continue 'l66;
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
								} else {
									break 'b60;
								}
							} else {
								break 'b60;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v122);
						v49 = v123;
						break 'b11;
					} else {
						v49 = v23;
						break 'b11;
					}
				} else {
					v49 = v23;
					break 'b11;
				}
			}
		}
		return v49;
	}
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4d69cc1b9692c1(cx: Cx) {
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
	if02e82482e82e029(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida8437f989ea289f(cx: Cx) {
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
	i39747858936b9c20(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida913ecbb85238f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = iab1bed52c3253528(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i4a8c823c6dbb892b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, v23, v24, v25, v26, a4, v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = i872ff9940fed3d1a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, eq64(a4, splat64(v31 as u64)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i0184e40fe827cba9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf03c6295c54530(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i0106a54539b5c076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i0106a54539b5c076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = icc4a5fbeeda64121(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb0445ada178ccbf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v175: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: u64;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: u64;
	v12 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(43008);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v12, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v12, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v12, v110);
		v112 = bic_r(v12, v111);
		v113 = any(&v112);
		if v113 {
			'b13: {
				v125 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v112, v65, v125);
				v128 = (((v79.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v112, v65, v128);
				v131 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v112, v65, v131);
				v134 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v112, v65, v134);
				v137 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v82 as u64)) as *const u32).read_unaligned();
				v139 = ibede4b076f8735b5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v112, v132, v135, v126, v93, v138, v137);
				v140 = v126.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v93), splat(3u32 as u32))));
				v147 = add64(splat64(v126 as u64), cat_w(v145, R([vdupq_n_u32(0); 1])));
				v148 = cne_r(v139, splat(4294967295u32 as u32));
				v150 = and_r(v148, cne_r(v139, splat(4294967294u32 as u32)));
				v152 = and_r(v150, cne_r(v139, splat(4294967293u32 as u32)));
				v155 = and_r(v152, cne_r(v139, splat(4294967292u32 as u32)));
				v156 = bic_r(v112, v155);
				{ let i = words1(v145); stj_u32(v112, bsl_r(v156, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v160 = ceq_r(v139, splat(4294967294u32 as u32));
				v161 = and_r(v112, v160);
				v162 = bic_r(v112, v160);
				v163 = any(&v161);
				if v163 {
					v166 = fla((cx.fp as u64).wrapping_add(21504), 56);
					v168 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v161, v65, v168);
					v171 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v161, v65, v171);
					v173 = fla((cx.fp as u64).wrapping_add(23296), 56);
					i3380e7ddd8b5b813(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v161, v79, v129, v169, 5u32, v137, 2u32, v172);
					v175 = (cx.fp as u64).wrapping_add(29696);
					cpy(at((cx.fp as u64).wrapping_add(23296), iota(0), 56), [(v175 as u64); 16], &v161, 56);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23296), &v161, 56);
					v178 = v129.wrapping_add(480u64);
					v179 = (((v140 as u64)) as *const u32).read_unaligned();
					v183 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v179 as u32), v93), splat(1u32 as u32))));
					v186 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v161, v183), 1);
					v189 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v186), splat(2u32 as u32)));
					v191 = add64(splat64(v178 as u64), cat_w(v189, R([vdupq_n_u32(0); 1])));
					v192 = i7bd61252e14df8b9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v161, splat64(v65 as u64), splat64(v132 as u64), splat64(v135 as u64), v166, splat64(v126 as u64), v93);
					{ let a = at(0u64.wrapping_add((v178 as u64)), v189, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v192)))); let ys = [0; 16]; let b = bits(&v161); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v198 = any(&v162);
			if v198 {
				'b18: {
					v201 = ceq_r(v139, splat(4294967293u32 as u32));
					v202 = and_r(v162, v201);
					v203 = bic_r(v162, v201);
					v204 = any(&v202);
					if v204 {
						{ let a = [(v129.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v202); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v209 = v90.wrapping_add(360u64);
						(((v209 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = any(&v203);
				if v214 {
					v217 = ceq_r(v139, splat(4294967292u32 as u32));
					v218 = and_r(v203, v217);
					v219 = any(&v218);
					if v219 {
						{ let a = [(v129.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v218); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v224 = v90.wrapping_add(360u64);
						(((v224 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb2db00cb25a4087(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v51 = fla((cx.fp as u64).wrapping_add(25696), 104);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(25696)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(mul_r(v50, v52), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb692906b3218a64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i28196ab82a2ed30b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `xt_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb9556d98cd15a71(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = fla((cx.fp as u64).wrapping_add(8448), 288);
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0) & 15] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0) & 15] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0) & 15] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			ia0f35db14d15cc8b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		} else {
			i478d2fdeffcf068e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla((cx.fp as u64).wrapping_add(46592), 288);
			cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
			break 'b3;
		}
	}
	v44 = fla((cx.fp as u64).wrapping_add(17920), 288);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(8448), &v0, 288);
	return ;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbb434756ac1e044(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<1>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v56: bool;
	let mut v94: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v74: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v91: u32;
	let mut v89: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							v56 = any(&v1);
							if v56 {
								'b21: {
									v59 = 336u32.wrapping_add(1704u32.wrapping_mul(v44));
									v61 = v59.wrapping_add(4u32.wrapping_mul(a4));
									v64 = a2.wrapping_add(((v61.wrapping_add(424u32) as u64)));
									v65 = (((v64 as u64)) as *const u32).read_unaligned();
									if ((v65 == 4294967295u32)) {
										v72 = v65;
										break 'b21;
									} else {
										v70 = v65.wrapping_add(1u32);
										v72 = v70;
										break 'b21;
									}
								}
								(((v64 as u64)) as *mut u32).write_unaligned(v72);
								v74 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, v27, a4);
								if ((!v74)) {
									'b26: {
										v79 = a2.wrapping_add(((v61.wrapping_add(680u32) as u64)));
										v80 = (((v79 as u64)) as *const u32).read_unaligned();
										v81 = (v80 as u64);
										v84 = v81.wrapping_add(((((v36 & 268435455u32)) as u64)));
										if ((v84 > 4294967295u64)) {
											v91 = 4294967295u32;
											break 'b26;
										} else {
											v89 = (v84 as u32);
											v91 = v89;
											break 'b26;
										}
									}
									(((v79 as u64)) as *mut u32).write_unaligned(v91);
									break 'b8;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v94 = v27.wrapping_add(1u32);
					if v50 {
						if ((v94 < a3)) {
							v27 = v94;
							continue 'l5;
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
	}
}


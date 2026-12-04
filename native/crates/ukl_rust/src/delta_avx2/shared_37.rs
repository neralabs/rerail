//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc4b0020da55b4e(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: i32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: u32;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v656: u64;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v660: u64;
	let mut v661: u32;
	let mut v662: i64;
	let mut v666: i64;
	let mut v664: i64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v668: u64;
	let mut v670: u32;
	let mut v673: u64;
	let mut v676: u64;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v279: R<1>;
	let mut v280: u32;
	let mut v281: R<1>;
	let mut v277: R<2>;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v297: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v306: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v451: u32;
	let mut v458: u32;
	let mut v459: R<1>;
	let mut v453: u32;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v510: u32;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v511: bool;
	let mut v475: bool;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v432: u32;
	let mut v407: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v416: R<2>;
	let mut v420: u32;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v477: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v423: u32;
	let mut v424: u32;
	let mut v520: R<1>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v430: u32;
	let mut v522: u32;
	let mut v529: u32;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v505: R<1>;
	let mut v443: u32;
	let mut v530: u32;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v620: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v629: R<1>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v638: R<1>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v539: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v650: u32;
	let mut v651: u32;
	let mut v544: bool;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v566: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v64 = 0i32;
		v67 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v107 = (cx.fp as u64 + 52736);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v110);
			v118 = v17.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v18.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v20.wrapping_add(v127);
			v129 = v21.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v49.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words1(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words1(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v146 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v176 = (cx.fp as u64 + 29184);
				{ let f = [(v121 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 24); }
				v179 = (((v118.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v179);
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v182);
				v184 = (((v176 as u64)) as *const u64).read_unaligned();
				v185 = (v184 as u32);
				v187 = (((v180.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v189 = (((v180.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v187 < v189)) {
					v194 = v187;
					break 'b28;
				} else {
					v194 = v189;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v194)) {
					(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (0u32, splat(v64 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v210 = add_r(splat(v197 as u32), v102);
							v211 = clt_r(v210, splat(v194 as u32));
							v212 = v211;
							v213 = any(&v212);
							if v213 {
								v227 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v228 = mul_r(splat(4u32 as u32), v210);
								v233 = ld_u32((0u64.wrapping_add((v227 as u64)).wrapping_add((v180 as u64))) as *const u8, ix_on(v212, v228), 1);
								v234 = bsl_r(v212, v233, v198);
								v236 = bsl_r(v212, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v211);
								(v239, v240) = (v236, v234);
								break 'b37;
							} else {
								(v239, v240) = (v211, v198);
								break 'b37;
							}
						}
						'b43: {
							v241 = v239;
							v242 = any(&v241);
							if v242 {
								v244 = (cx.fp as u64 + 29196);
								v245 = (((v244 as u64)) as *const u32).read_unaligned();
								v246 = fla(cx.fp as u64 + 32256, 12);
								v247 = i2d58d4096e809bdd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v245, v246);
								v248 = bsl_r(v241, v247, splat(if false { u32::MAX } else { 0 }));
								v249 = (cx.fp as u64 + 29200);
								v250 = (((v249 as u64)) as *const u32).read_unaligned();
								v251 = fla(cx.fp as u64 + 32768, 12);
								v252 = i2d58d4096e809bdd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v250, v251);
								v254 = bsl_r(v241, and_r(v252, v248), splat(if false { u32::MAX } else { 0 }));
								v255 = (cx.fp as u64 + 29204);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = fla(cx.fp as u64 + 33280, 12);
								v258 = i2d58d4096e809bdd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v256, v257);
								v260 = bsl_r(v241, and_r(v258, v254), splat(if false { u32::MAX } else { 0 }));
								v263 = v260;
								break 'b43;
							} else {
								v263 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v264 = fla(cx.fp as u64 + 34304, 8);
							v265 = v263;
							v266 = bic_r(v15, v265);
							v268 = bsl_r(v266, splat(0u32 as u32), bsl_r(v265, splat(1u32 as u32), v199));
							v269 = and_r(v102, splat(7));
							v270 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-3))));
							v271 = v103.checked_div(8u32).unwrap_or(0);
							v272 = (v271 <= 1u32);
							if v272 {
								v274 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v279, v280, v281) = (v268, 1u32, v200);
								'l46: loop {
									v282 = { let v = words1(v279); let l = words1(splat(v280 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v283 = iota(cx.lid0 % 32);
									v285 = cge_r(v283, splat(v280 as u32));
									v286 = bic_r(v15, v285);
									v288 = bsl_r(v286, v279, bsl_r(v285, v282, v281));
									v290 = cge_r(v269, splat(v280 as u32));
									v292 = bsl_r(v290, add_r(v279, v288), v279);
									v293 = v280.wrapping_shl(1u32 as u32);
									if ((v293 < 8u32)) {
										(v279, v280, v281) = (v292, v293, v288);
										continue 'l46;
									} else {
										v297 = { let v = words1(v292); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v297; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
										v299 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v292, v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v302 = fla(cx.fp as u64 + 37636, 8);
										v303 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
										v304 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v304 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v306 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v288, v201, v202, v203);
										break 'b52;
									}
								}
							} else {
								v277 = fla(cx.fp as u64 + 37888, 4);
								(v324, v325, v326) = (v268, 1u32, v201);
								'l47: loop {
									v327 = { let v = words1(v324); let l = words1(splat(v325 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v328 = iota(cx.lid0 % 32);
									v330 = cge_r(v328, splat(v325 as u32));
									v331 = bic_r(v15, v330);
									v333 = bsl_r(v331, v324, bsl_r(v330, v327, v326));
									v335 = cge_r(v269, splat(v325 as u32));
									v337 = bsl_r(v335, add_r(v324, v333), v324);
									v338 = v325.wrapping_shl(1u32 as u32);
									if ((v338 < 8u32)) {
										(v324, v325, v326) = (v337, v338, v333);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v337; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
											v344 = ceq_r(v269, splat(7u32 as u32));
											v345 = any(&v344);
											if v345 {
												v349 = add64(splat64(v49 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(v270); stj_u32(v344, v350, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v271 <= 8u32)) {
												v358 = clt_r(v269, splat(v271 as u32));
												v359 = bic_r(v15, v358);
												v363 = ld_u32(base_on(&v358, 0u64.wrapping_add((v49 as u64))), ix_on(v358, v269), 4);
												v365 = bsl_r(v359, splat(0u32 as u32), bsl_r(v358, v363, v202));
												(v375, v376, v377) = (v365, 1u32, v203);
												'l66: loop {
													v378 = { let v = words1(v375); let l = words1(splat(v376 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v380 = cge_r(v328, splat(v376 as u32));
													v381 = bic_r(v15, v380);
													v383 = bsl_r(v381, v375, bsl_r(v380, v378, v377));
													v385 = cge_r(v269, splat(v376 as u32));
													v387 = bsl_r(v385, add_r(v375, v383), v375);
													v388 = v376.wrapping_shl(1u32 as u32);
													if ((v388 < 8u32)) {
														(v375, v376, v377) = (v387, v388, v383);
														continue 'l66;
													} else {
														v392 = fla(cx.fp as u64 + 37632, 8);
														v393 = sub_r(v387, v365);
														v395 = { let v = words1(v393); let l = words1(and_r(v270, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v400 = fla(cx.fp as u64 + 37636, 8);
														v401 = { let v = words1(v387); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v401, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v368, v369) = (v365, v383);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v133 {
														'b83: {
															if v133 {
																if ((0u32 < v271)) {
																	(v423, v424) = (0u32, 0u32);
																	'l88: loop {
																		v427 = v49.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
																		v428 = (((v427 as u64)) as *const u32).read_unaligned();
																		(((v427 as u64)) as *mut u32).write_unaligned(v424);
																		v430 = v424.wrapping_add(v428);
																		if v133 {
																			v443 = v423.wrapping_add(1u32);
																			if v133 {
																				if ((v443 < v271)) {
																					(v423, v424) = (v443, v430);
																					continue 'l88;
																				} else {
																					v432 = v430;
																					break 'b83;
																				}
																			} else {
																				v432 = v430;
																				break 'b83;
																			}
																		} else {
																			v432 = v430;
																			break 'b83;
																		}
																	}
																} else {
																	v432 = 0u32;
																	break 'b83;
																}
															} else {
																v432 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v432);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v407 = fla(cx.fp as u64 + 37632, 8);
												v411 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v270, 4);
												v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v411, v412), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v416 = fla(cx.fp as u64 + 37636, 8);
												v420 = (((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v420 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v368, v369) = (v202, v203);
												break 'b80;
											}
										}
										v371 = fla(cx.fp as u64 + 37632, 8);
										v372 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v200, v333, v368, v369);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v313 = fla(cx.fp as u64 + 38912, 8);
							v314 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v319 = and_r(v239, ceq_r(v263, R([vdupq_n_u32(0); 1])));
							v320 = bic_r(v15, v319);
							v322 = bsl_r(v320, splat(4294967295u32 as u32), bsl_r(v319, v210, v204));
							if v272 {
								v451 = { let v = words1(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v458, v459) = (v451, v205);
								break 'b58;
							} else {
								'b65: {
									v453 = { let v = words1(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v455 = ceq_r(v269, splat(0u32 as u32));
									v456 = any(&v455);
									if v456 {
										{ let i = words1(v270); stj_u32(v455, splat(v453 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v469 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v472, v473, v474) = (v15, v269, v205);
								'l70: loop {
									'b87: {
										v475 = any(&v472);
										if v475 {
											v483 = clt_r(v473, splat(v271 as u32));
											v484 = and_r(v472, v483);
											v485 = any(&v484);
											if v485 {
												v490 = add64(splat64(v49 as u64), mul64(cat_w(v473, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v491 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v484, v473), 4);
												v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v494 = clt_r(v491, v492);
												v495 = and_r(v484, v494);
												v496 = bic_r(v484, v494);
												v497 = ld_u32(base_on(&v495, 0u64.wrapping_add((v49 as u64))), ix_on(v495, v473), 4);
												v498 = bsl_r(v495, v497, v474);
												v499 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v500 = bsl_r(v496, v499, v498);
												{ let i = words1(iota(0)); stj_u32(v484, v500, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v485 {
													v505 = bsl_r(v484, add_r(v473, splat(8u32 as u32)), v473);
													(v472, v473, v474) = (v484, v505, v500);
													continue 'l70;
												} else {
													v477 = v500;
													break 'b87;
												}
											} else {
												v477 = v474;
												break 'b87;
											}
										} else {
											v477 = v474;
											break 'b87;
										}
									}
									v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v479 = { let v = words1(v478); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v458, v459) = (v479, v477);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v458 < v206)) {
								v510 = v458;
								break 'b69;
							} else {
								v510 = v206;
								break 'b69;
							}
						}
						'b84: {
							v511 = any(&v265);
							if v511 {
								v513 = fla(cx.fp as u64 + 33288, 12);
								v514 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v516 = bsl_r(v265, R(core::array::from_fn(|r| vshlq_u32(v514.0[r], vdupq_n_s32(-3)))), v207);
								v519 = v516;
								break 'b84;
							} else {
								v519 = v207;
								break 'b84;
							}
						}
						'b95: {
							v520 = bsl_r(v266, splat(0u32 as u32), v519);
							if v272 {
								v522 = { let v = words1(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v529 = v522;
								break 'b95;
							} else {
								'b102: {
									v524 = { let v = words1(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v526 = ceq_r(v269, splat(0u32 as u32));
									v527 = any(&v526);
									if v527 {
										{ let i = words1(v270); stj_u32(v526, splat(v524 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v539 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v542, v543) = (v15, v269);
								'l106: loop {
									'b113: {
										v544 = any(&v542);
										if v544 {
											v551 = clt_r(v543, splat(v271 as u32));
											v552 = and_r(v542, v551);
											v553 = any(&v552);
											if v553 {
												v559 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v552, v543), 4);
												v560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v552, add_r(v560, v559), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v553 {
													v566 = bsl_r(v552, add_r(v543, splat(8u32 as u32)), v543);
													(v542, v543) = (v552, v566);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v546 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v547 = { let v = words1(v546); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v529 = v547;
									break 'b95;
								}
							}
						}
						'b105: {
							v530 = v208.wrapping_add(v529);
							if v511 {
								v569 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v571 = mul_r(splat(8u32 as u32), add_r(splat(v209 as u32), v569));
								v574 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(0u32 as u32))));
								v576 = add64(splat64(v183 as u64), cat_w(v574, R([vdupq_n_u32(0); 1])));
								v577 = (cx.fp as u64 + 29192);
								v578 = (((v577 as u64)) as *const u32).read_unaligned();
								v579 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v265, v180, v210, v578);
								{ let i = words1(v574); stj_u64(v265, v579, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v584 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(1u32 as u32))));
								v586 = add64(splat64(v183 as u64), cat_w(v584, R([vdupq_n_u32(0); 1])));
								v587 = fla(cx.fp as u64 + 32256, 12);
								v588 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v584); stj_u64(v265, cat_w(v588, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v593 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(2u32 as u32))));
								v595 = add64(splat64(v183 as u64), cat_w(v593, R([vdupq_n_u32(0); 1])));
								v596 = fla(cx.fp as u64 + 32768, 12);
								v597 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v593); stj_u64(v265, cat_w(v597, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v602 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(3u32 as u32))));
								v604 = add64(splat64(v183 as u64), cat_w(v602, R([vdupq_n_u32(0); 1])));
								v605 = fla(cx.fp as u64 + 33280, 12);
								v606 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v602); stj_u64(v265, cat_w(v606, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v611 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(4u32 as u32))));
								v613 = add64(splat64(v183 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
								v614 = fla(cx.fp as u64 + 32260, 12);
								v615 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v611); stj_u64(v265, cat_w(v615, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v620 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(5u32 as u32))));
								v622 = add64(splat64(v183 as u64), cat_w(v620, R([vdupq_n_u32(0); 1])));
								v623 = fla(cx.fp as u64 + 32264, 12);
								v624 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v620); stj_u64(v265, cat_w(v624, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v629 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(6u32 as u32))));
								v631 = add64(splat64(v183 as u64), cat_w(v629, R([vdupq_n_u32(0); 1])));
								v632 = fla(cx.fp as u64 + 32772, 12);
								v633 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v629); stj_u64(v265, cat_w(v633, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v638 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(7u32 as u32))));
								v640 = add64(splat64(v183 as u64), cat_w(v638, R([vdupq_n_u32(0); 1])));
								v641 = fla(cx.fp as u64 + 32776, 12);
								v642 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v638); stj_u64(v265, cat_w(v642, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v647 = fla(cx.fp as u64 + 34308, 8);
						v648 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v649 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v650 = v209.wrapping_add(v649);
						v651 = v197.wrapping_add(v103);
						if ((v651 < v194)) {
							(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v651, v240, v268, v309, v310, v311, v312, v322, v459, v510, v520, v530, v650);
							continue 'l31;
						} else {
							(v215, v216, v217) = (v510, v650, v530);
							break 'b32;
						}
					}
				} else {
					(v215, v216, v217) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v220 = cne_r(v102, splat(0u32 as u32));
			v221 = bic_r(v15, v220);
			v222 = any(&v221);
			if v222 {
				'b42: {
					v656 = v183.wrapping_add(336u64);
					if ((v215 != 4294967295u32)) {
						v660 = (cx.fp as u64 + 29192);
						v661 = (((v660 as u64)) as *const u32).read_unaligned();
						v662 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v221, v180, v215, v661);
						v666 = v662;
						break 'b42;
					} else {
						v664 = (9223372036854775808u64 as i64);
						v666 = v664;
						break 'b42;
					}
				}
				(((v656 as u64)) as *mut i64).write_unaligned(v666);
				v668 = v183.wrapping_add(320u64);
				v670 = 32u32.wrapping_add(64u32.wrapping_mul(v216));
				(((v668 as u64)) as *mut u64).write_unaligned(((v670 as u64)));
				v673 = v183.wrapping_add(328u64);
				(((v673 as u64)) as *mut u64).write_unaligned(((v216 as u64)));
				v676 = v183.wrapping_add(344u64);
				(((v676 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				(((v129.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v670);
				return;
			} else {
				return;
			}
		}
	}
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d0ce792c1a9b88b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: bool;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a3)[first(&v4)] as u64);
		v22 = eq64(a3, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v29 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v28 as u32));
				v31 = lda_u32(add64(v29, splat64(352u64 as u64)), v4);
				v32 = cne_r(v31, splat(0u32 as u32));
				v33 = v32;
				v34 = and_r(v4, v33);
				v36 = lda_u32(add64(v29, splat64(356u64 as u64)), v34);
				v38 = and_r(v32, ceq_r(v36, splat(0u32 as u32)));
				v39 = v38;
				v40 = and_r(v4, v39);
				v42 = lda_u32(add64(v29, splat64(364u64 as u64)), v40);
				v44 = and_r(v38, ceq_r(v42, splat(1u32 as u32)));
				v45 = (((a2 as u64)) as *const u32).read_unaligned();
				v46 = (v45 == 4u32);
				if v46 {
					v54 = v44;
					break 'b6;
				} else {
					v54 = splat(if v46 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v55 = v54;
				v56 = and_r(v4, v55);
				v57 = bic_r(v4, v55);
				v58 = any(&v56);
				if v58 {
					v61 = lda_u32(add64(v29, splat64(320u64 as u64)), v56);
					v64 = v61;
					break 'b9;
				} else {
					v64 = splat(v15 as u32);
					break 'b9;
				}
			}
			v65 = bsl_r(v57, splat(0u32 as u32), v64);
			v50 = v65;
			break 'b5;
		} else {
			v48 = i1d528b2177e29a30(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2, v20, a4, a5);
			v50 = splat(v48 as u32);
			break 'b5;
		}
	}
	return v50;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d4ff246641fc723(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i2ea9e53ba3e794ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib9c909de5fab165d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d6cf7f726cab475(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i15239e7aaf5f8d87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d834b8bb1a14319(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dcb79e02c8445e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v63: R<1>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = i31ce74567520fe86(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = i31ce74567520fe86(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i4ec95cdebc9cd9cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dee0f8fe0bf734f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8704, 352);
			v21 = fla(cx.fp as u64 + 19968, 352);
			id2fa2f0712f381f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = fla(cx.fp as u64 + 62464, 352);
			cpy(at((cx.fp as u64 + 19968), iota(0), 352), at((cx.fp as u64 + 62464), iota(0), 352), &v1, 352);
			cpy(at((cx.fp as u64 + 8704), iota(0), 352), at((cx.fp as u64 + 19968), iota(0), 352), &v1, 352);
			v26 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v47 = v46;
							v48 = and_r(v40, v47);
							v49 = any(&v48);
							if v49 {
								v52 = lt64s(a4, v44);
								v53 = eq64(a4, v44);
								v57 = bsl_r(v48, orr_r(v52, and_r(v53, lt64s(a5, v45))), v32);
								v59 = bsl_r(v48, ceq_r(v57, R([vdupq_n_u32(0); 1])), v46);
								(v62, v63) = (v59, v57);
								break 'b11;
							} else {
								(v62, v63) = (v46, v32);
								break 'b11;
							}
						}
						'b16: {
							v64 = v62;
							v65 = and_r(v40, v64);
							v66 = bic_r(v40, v65);
							v67 = any(&v66);
							if v67 {
								'b17: {
									v69 = ceq_r(v33, splat(4294967295u32 as u32));
									v70 = v69;
									v71 = bic_r(v66, v70);
									v72 = any(&v71);
									if v72 {
										v79 = lt64s(v44, v34);
										v80 = eq64(v44, v34);
										v84 = bsl_r(v71, orr_r(v79, and_r(v80, lt64s(v45, v35))), v69);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v69;
										break 'b17;
									}
								}
								v88 = v87;
								v89 = and_r(v66, v88);
								v90 = bsl_r(v89, v31, v33);
								v91 = bsl_w(v89, v44, v34);
								v92 = bsl_w(v89, v45, v35);
								(v75, v76, v77) = (v90, v91, v92);
								break 'b16;
							} else {
								(v75, v76, v77) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v94 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v40, v20);
							v95 = bsl_r(v40, v94, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v95, v63, v75, v76, v77);
							continue 'l4;
						} else {
							v28 = v75;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e1a60c054c12d01(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v4, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v38);
		v40 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
		v41 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v42 = add64(v40, splat64(12u64 as u64));
		v43 = lda_u32(v42, v4);
		v45 = cge_r(v43, v41);
		v46 = and_r(v4, v45);
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			v50 = mul_r(splat(16u32 as u32), v43);
			sta_u32(v42, v47, v50);
			v52 = add64(v40, splat64(16u64 as u64));
			v53 = lda_u32(v52, v47);
			sta_u32(v52, v47, eor_r(v53, splat(1u32 as u32)));
			v57 = bsl_r(v47, clt_r(v50, v41), splat(if false { u32::MAX } else { 0 }));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v60;
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e7e77055bf8a2b0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v29;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5eb25aedb0de2af9(cx: Cx) {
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
	icb7db60c174ef912(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ec3809ea4152468(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla(cx.fp as u64 + 7424, 80);
						v24 = fla(cx.fp as u64 + 9984, 80);
						i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla(cx.fp as u64 + 22016, 80);
						cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v19, 80);
						cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v19, 80);
						v29 = i35241b0f16d84333(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = ifa4d937064114542(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla(cx.fp as u64 + 7476, 80);
					v47 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ow_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5edae8010ddf3196(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v32);
						v41 = i31ce74567520fe86(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = if3b7093f3b745583(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `ix_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ee289b3b4312980(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = a4.wrapping_mul(16u32);
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v12 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v12 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), splat(v12 as u32));
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, splat(v12 as u32)), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), splat(a4 as u32));
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, splat(a4 as u32)), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = ib91a63cfb01ca28a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, splat(a4 as u32)), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ee4c292e44d9677(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: u64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = and_r(a1, splat(255u32 as u32));
		v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v35 = v27.wrapping_add(324u64);
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v43 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = if7a3703b6df8677c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v25, v43, v32);
		v45 = add_r(v44, splat(4u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v45), 1);
		v49 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v31, v48);
		v50 = add_r(v44, splat(12u32 as u32));
		v52 = add64(splat64(v25 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
		v53 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v50), 1);
		v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v58 = and_r(v1, v57);
		v59 = bic_r(v1, v57);
		v60 = any(&v58);
		if v60 {
			v63 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, v31, a0.wrapping_add(208u64), v49);
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = bsl_r(v59, splat(4294967295u32 as u32), v66);
		v69 = cne_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v1, v69);
		v71 = any(&v70);
		if v71 {
			v73 = a0.wrapping_add(208u64);
			v74 = fla(cx.fp as u64 + 16896, 48);
			cpy(at((cx.fp as u64 + 16896), iota(0), 48), [(v73 as u64); 8], &v70, 48);
			v76 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
			v77 = fla(cx.fp as u64 + 16920, 48);
			v78 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
			v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v84 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v70, a0, v83);
			v85 = add_r(splat(4u32 as u32), v32);
			v86 = (((v35 as u64)) as *const u32).read_unaligned();
			v90 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v86.wrapping_mul(v29) as u32), v85)));
			v93 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v70, v90), 1);
			v94 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v70, v84, v93, v34);
			(v97, v98) = (v70, v94);
			break 'b6;
		} else {
			(v97, v98) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v99 = bic_r(v1, v97);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = (((v35 as u64)) as *const u32).read_unaligned();
				v109 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v29).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = (v109 as i32);
				v111 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v99, v50), 1);
				v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v115 = v114;
				v116 = and_r(v99, v115);
				v117 = any(&v116);
				if v117 {
					v122 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v116, v50), 1);
					v126 = bsl_r(v116, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v122.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v114);
					v129 = v126;
					break 'b12;
				} else {
					v129 = v114;
					break 'b12;
				}
			}
			'b15: {
				v130 = v129;
				v131 = and_r(v99, v130);
				v133 = bsl_r(v131, splat(v110.wrapping_neg() as u32), splat(v110 as u32));
				v134 = add_r(splat(4u32 as u32), v32);
				v135 = (((v35 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v135.wrapping_mul(v29) as u32), v134)));
				v142 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v99, v139), 1);
				v143 = a0.wrapping_add(208u64);
				v144 = i0d076b3d240d8f72(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v31, v143, v49);
				v146 = cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v149 = and_r(v146, cne_r(v144, splat(4294967295u32 as u32)));
				v150 = and_r(v99, v149);
				v151 = any(&v150);
				if v151 {
					v153 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, v143, v144, v142, v34);
					v154 = bsl_w(v150, v153, v98);
					v155 = orr_r(v97, v150);
					(v158, v159) = (v155, v154);
					break 'b15;
				} else {
					(v158, v159) = (v97, v98);
					break 'b15;
				}
			}
			v160 = bic_r(v99, v158);
			v161 = any(&v160);
			if v161 {
				v163 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v160, v50), 1);
				v166 = if90eff339419cc7f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v133);
				v167 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v31, v49, v166, v142, v34);
				v168 = bsl_w(v160, v167, v159);
				v120 = v168;
				break 'b11;
			} else {
				v120 = v159;
				break 'b11;
			}
		} else {
			v120 = v98;
			break 'b11;
		}
	}
	return v120;
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5efbe62f3da415aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3cc68ecc43859449(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f4716e507afe359(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = i33b0f374eca0e536(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f51cbe6d09ebd79(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: i64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v230: R<2>;
	let mut v234: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v251: u64;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	v3 = k;
	v7 = 0u32;
	v12 = 0i64;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = add64(a0, splat64(332u64 as u64));
			v30 = lda_u32(v29, v3);
			v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v30); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v32 = lda_u32(v29, v3);
			v34 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
			v35 = lda_u32(v29, v3);
			v37 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
			v38 = fla(cx.fp as u64 + 12288, 32);
			v39 = add64(a0, splat64(240u64 as u64));
			v40 = fla(cx.fp as u64 + 13312, 32);
			v41 = (l64(v39)[first(&v3)] as u64);
			v43 = eq64(v39, splat64(v41 as u64));
			v44 = bic_r(v3, v43);
			v45 = any(&v44);
			if v45 {
				ie07b93770e8faf7d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v39, v37, v34);
				v50 = fla(cx.fp as u64 + 26624, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 26624), iota(0), 32), &v3, 32);
				break 'b5;
			} else {
				i841a03f1c5fbd123(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v41, v37, v34);
				v54 = fla(cx.fp as u64 + 26624, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 26624), iota(0), 32), &v3, 32);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v3, 32);
		v58 = mul_r(v31, splat(128u32 as u32));
		v59 = fla(cx.fp as u64 + 12308, 32);
		v60 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
		v61 = add_r(v58, splat(128u32 as u32));
		v63 = clt_r(v60, v61);
		v64 = bic_r(v3, v63);
		v65 = bsl_r(v64, v61, v60);
		v67 = cge_r(v58, v65);
		v68 = and_r(v3, v67);
		v69 = bic_r(v3, v68);
		v70 = any(&v69);
		if v70 {
			'b10: {
				v72 = i21893473b6314d22(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, splat(0u32 as u32));
				v73 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v75 = i21893473b6314d22(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a0, v38, sub_r(v73, splat(1u32 as u32)));
				v76 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v77 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, v72, v75, v76);
				v78 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v80 = cgt_r(v58, splat(0u32 as u32));
				v81 = and_r(v69, v80);
				v82 = bic_r(v69, v80);
				v83 = any(&v81);
				if v83 {
					v87 = i21893473b6314d22(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, a0, v38, sub_r(v58, splat(1u32 as u32)));
					v90 = v87;
					break 'b10;
				} else {
					v90 = splat64(v12 as u64);
					break 'b10;
				}
			}
			v91 = bsl_w(v82, splat64((0i64 as i64) as u64), v90);
			v92 = fla(cx.fp as u64 + 16128, 16);
			v93 = fla(cx.fp as u64 + 21504, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 21512, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v98 = fla(cx.fp as u64 + 22016, 16);
			cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v69, 16);
			v100 = fla(cx.fp as u64 + 16640, 16);
			cpy(at((cx.fp as u64 + 16640), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 16640), iota(0), 16), &v69, 16);
			v103 = fla(cx.fp as u64 + 17152, 16);
			{ let i = words1(iota(0)); stj_u64(v69, splat64(0u64 as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v69, splat64(v78 as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v69, 16);
			v107 = fla(cx.fp as u64 + 17664, 16);
			cpy(at((cx.fp as u64 + 17664), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v69, 16);
			cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 17664), iota(0), 16), &v69, 16);
			(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v69, v58, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v78 as u64), splat64(v12 as u64), v91, splat(v7 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v120 = any(&v111);
					if v120 {
						v179 = clt_r(v112, v65);
						v180 = and_r(v111, v179);
						v181 = any(&v180);
						if v181 {
							'b19: {
								v184 = i21893473b6314d22(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, a0, v38, v112);
								v186 = lt64s(v184, v113);
								v187 = and_r(v180, v186);
								v188 = bic_r(v180, v186);
								v190 = bsl_w(v188, v113, bsl_w(v187, v184, v114));
								v191 = bsl_w(v180, v190, v113);
								v193 = lt64s(v115, v184);
								v194 = and_r(v180, v193);
								v195 = bic_r(v180, v193);
								v197 = bsl_w(v195, v115, bsl_w(v194, v184, v116));
								v198 = bsl_w(v180, v197, v115);
								v199 = ceq_r(v112, splat(0u32 as u32));
								v202 = orr_r(v199, ne64(v184, v117));
								v203 = and_r(v180, v202);
								v204 = bic_r(v180, v202);
								v206 = bsl_r(v204, splat(0u32 as u32), bsl_r(v203, splat(1u32 as u32), v118));
								v208 = bsl_r(v180, add_r(v119, v206), v119);
								v209 = bsl_w(v180, v184, v117);
								v210 = fla(cx.fp as u64 + 18944, 16);
								v211 = fla(cx.fp as u64 + 19456, 16);
								if9ddc1b400822626(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v184, v72, v112, v77);
								v213 = fla(cx.fp as u64 + 26112, 16);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 26112), iota(0), 16), &v180, 16);
								cpy(at((cx.fp as u64 + 18944), iota(0), 16), at((cx.fp as u64 + 19456), iota(0), 16), &v180, 16);
								v216 = fla(cx.fp as u64 + 19968, 16);
								v217 = (l64(v92)[first(&v180)] as u64);
								v219 = eq64(v92, splat64(v217 as u64));
								v220 = bic_r(v180, v219);
								v221 = (l64(v210)[first(&v180)] as u64);
								v223 = eq64(v210, splat64(v221 as u64));
								v224 = bic_r(v180, v223);
								v225 = orr_r(v220, v224);
								v226 = any(&v225);
								if v226 {
									ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v92, v210);
									v230 = fla(cx.fp as u64 + 23040, 16);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v180, 16);
									break 'b19;
								} else {
									i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v217, v221);
									v234 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v234 as u64); 8], &v180, 16);
									break 'b19;
								}
							}
							'b22: {
								cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 19968), iota(0), 16), &v180, 16);
								v238 = fla(cx.fp as u64 + 20480, 16);
								v239 = (l64(v103)[first(&v180)] as u64);
								v241 = eq64(v103, splat64(v239 as u64));
								v242 = bic_r(v180, v241);
								v243 = orr_r(v242, v224);
								v244 = any(&v243);
								if v244 {
									i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v103, v210);
									v247 = fla(cx.fp as u64 + 23040, 16);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v180, 16);
									break 'b22;
								} else {
									i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v180, v239, v221);
									v251 = (cx.fp as u64 + 23040);
									cpy(at((cx.fp as u64 + 20480), iota(0), 16), [(v251 as u64); 8], &v180, 16);
									break 'b22;
								}
							}
							cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 20480), iota(0), 16), &v180, 16);
							v255 = bic_r(v180, v68);
							v256 = any(&v255);
							if v256 {
								v259 = bsl_r(v255, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112, v113, v114, v115, v116, v117, v118, v119) = (v255, v259, v191, v190, v198, v197, v209, v206, v208);
								continue 'l11;
							} else {
								(v122, v123, v124) = (v191, v198, v208);
								break 'b16;
							}
						} else {
							(v122, v123, v124) = (v113, v115, v119);
							break 'b16;
						}
					} else {
						(v122, v123, v124) = (v113, v115, v119);
						break 'b16;
					}
				}
				v125 = fla(cx.fp as u64 + 21504, 104);
				cpy(at((cx.fp as u64 + 21504), iota(0), 104), l64(v39), &v69, 104);
				v127 = fla(cx.fp as u64 + 21548, 104);
				v128 = ld_u32(((cx.fp as u64 + 21548)) as *const u8, iota(0), 104);
				v130 = add_r(mul_r(splat(2u32 as u32), v37), v34);
				v131 = fla(cx.fp as u64 + 21596, 104);
				v132 = ld_u32(((cx.fp as u64 + 21596)) as *const u8, iota(0), 104);
				v136 = add_r(v128, mul_r(add_r(mul_r(v130, v132), v31), splat(64u32 as u32)));
				v137 = lda_u64(v39, v69);
				sta_u64(add64(v137, cat_w(v136, R([vdupq_n_u32(0); 1]))), v69, v122);
				v141 = lda_u64(v39, v69);
				sta_u64(add64(v141, cat_w(add_r(v136, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v123);
				v146 = lda_u64(v39, v69);
				v149 = add64(v146, cat_w(add_r(v136, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
				v150 = ld_u64(((cx.fp as u64 + 16128)) as *const u8, iota(0), 16);
				sta_u64(v149, v69, v150);
				v152 = lda_u64(v39, v69);
				v155 = add64(v152, cat_w(add_r(v136, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v156 = fla(cx.fp as u64 + 16136, 16);
				v157 = ld_u64(((cx.fp as u64 + 16136)) as *const u8, iota(0), 16);
				sta_u64(v155, v69, v157);
				v159 = lda_u64(v39, v69);
				v162 = add64(v159, cat_w(add_r(v136, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
				v163 = ld_u64(((cx.fp as u64 + 17152)) as *const u8, iota(0), 16);
				sta_u64(v162, v69, v163);
				v165 = lda_u64(v39, v69);
				v168 = add64(v165, cat_w(add_r(v136, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
				v169 = fla(cx.fp as u64 + 17160, 16);
				v170 = ld_u64(((cx.fp as u64 + 17160)) as *const u8, iota(0), 16);
				sta_u64(v168, v69, v170);
				v172 = lda_u64(v39, v69);
				sta_u32(add64(v172, cat_w(add_r(v136, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v69, v124);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i42a01f725e2c41da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1);
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f64454a89103160(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = ib781d73966044e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, splat(v26 as u32), splat(a2 as u32));
			v33 = v27;
			break 'b3;
		} else {
			v30 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, splat(v19.wrapping_add(40u32) as u32), splat(a1 as u32), splat(a2 as u32));
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}


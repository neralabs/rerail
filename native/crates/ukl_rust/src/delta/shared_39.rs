//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn i5b6ff8981f1c1833(cx: Cx) {
	let mut v15: R<2>;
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
	let mut v102: R<2>;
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
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<2>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<2>;
	let mut v160: u32;
	let mut v162: R<2>;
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
	let mut v168: R<2>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v656: u64;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v660: u64;
	let mut v661: u32;
	let mut v662: i64;
	let mut v666: i64;
	let mut v664: i64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v668: u64;
	let mut v670: u32;
	let mut v673: u64;
	let mut v676: u64;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: bool;
	let mut v274: R<4>;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v277: R<4>;
	let mut v324: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v306: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v451: u32;
	let mut v458: u32;
	let mut v459: R<2>;
	let mut v453: u32;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v510: u32;
	let mut v469: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v511: bool;
	let mut v475: bool;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v432: u32;
	let mut v407: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v416: R<4>;
	let mut v420: u32;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v477: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v423: u32;
	let mut v424: u32;
	let mut v520: R<2>;
	let mut v490: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v430: u32;
	let mut v522: u32;
	let mut v529: u32;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v505: R<2>;
	let mut v443: u32;
	let mut v530: u32;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v576: R<4>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: R<4>;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v588: R<2>;
	let mut v593: R<2>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v602: R<2>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v620: R<2>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v624: R<2>;
	let mut v629: R<2>;
	let mut v631: R<4>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v539: R<4>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v647: R<4>;
	let mut v648: R<2>;
	let mut v649: u32;
	let mut v650: u32;
	let mut v651: u32;
	let mut v544: bool;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v566: R<2>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v107 = (cx.fp as u64 + 52736);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v110);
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
						v166 = (words2(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words2(v155)[first(&v132)] != 0);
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
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v179);
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v182);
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
								v247 = i320a6044a8aa4616(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v245, v246);
								v248 = bsl_r(v241, v247, splat(if false { u32::MAX } else { 0 }));
								v249 = (cx.fp as u64 + 29200);
								v250 = (((v249 as u64)) as *const u32).read_unaligned();
								v251 = fla(cx.fp as u64 + 32768, 12);
								v252 = i320a6044a8aa4616(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v250, v251);
								v254 = bsl_r(v241, and_r(v252, v248), splat(if false { u32::MAX } else { 0 }));
								v255 = (cx.fp as u64 + 29204);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = fla(cx.fp as u64 + 33280, 12);
								v258 = i320a6044a8aa4616(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v256, v257);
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
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v279, v280, v281) = (v268, 1u32, v200);
								'l46: loop {
									v282 = { let v = words2(v279); let l = words2(splat(v280 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
										v297 = { let v = words2(v292); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v297; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
										v299 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v292, v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v302 = fla(cx.fp as u64 + 37636, 8);
										v303 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
										v304 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v304 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
									v327 = { let v = words2(v324); let l = words2(splat(v325 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
											{ let v: R<2> = v337; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
											v344 = ceq_r(v269, splat(7u32 as u32));
											v345 = any(&v344);
											if v345 {
												v349 = add64(splat64(v49 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v350 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(v270); stj_u32(v344, v350, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
													v378 = { let v = words2(v375); let l = words2(splat(v376 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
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
														v395 = { let v = words2(v393); let l = words2(and_r(v270, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v396 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v400 = fla(cx.fp as u64 + 37636, 8);
														v401 = { let v = words2(v387); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v401, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v412 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v411, v412), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v416 = fla(cx.fp as u64 + 37636, 8);
												v420 = (((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v420 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v319 = and_r(v239, ceq_r(v263, R([vdupq_n_u32(0); 2])));
							v320 = bic_r(v15, v319);
							v322 = bsl_r(v320, splat(4294967295u32 as u32), bsl_r(v319, v210, v204));
							if v272 {
								v451 = { let v = words2(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v458, v459) = (v451, v205);
								break 'b58;
							} else {
								'b65: {
									v453 = { let v = words2(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v455 = ceq_r(v269, splat(0u32 as u32));
									v456 = any(&v455);
									if v456 {
										{ let i = words2(v270); stj_u32(v455, splat(v453 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v469 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v472, v473, v474) = (v15, v269, v205);
								'l70: loop {
									'b87: {
										v475 = any(&v472);
										if v475 {
											v483 = clt_r(v473, splat(v271 as u32));
											v484 = and_r(v472, v483);
											v485 = any(&v484);
											if v485 {
												v490 = add64(splat64(v49 as u64), mul64(cat_w(v473, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v491 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v484, v473), 4);
												v492 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												v494 = clt_r(v491, v492);
												v495 = and_r(v484, v494);
												v496 = bic_r(v484, v494);
												v497 = ld_u32(base_on(&v495, 0u64.wrapping_add((v49 as u64))), ix_on(v495, v473), 4);
												v498 = bsl_r(v495, v497, v474);
												v499 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												v500 = bsl_r(v496, v499, v498);
												{ let i = words2(iota(0)); stj_u32(v484, v500, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
									v478 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v479 = { let v = words2(v478); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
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
								v522 = { let v = words2(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v529 = v522;
								break 'b95;
							} else {
								'b102: {
									v524 = { let v = words2(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v526 = ceq_r(v269, splat(0u32 as u32));
									v527 = any(&v526);
									if v527 {
										{ let i = words2(v270); stj_u32(v526, splat(v524 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v539 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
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
												v560 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v552, add_r(v560, v559), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
									v546 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v547 = { let v = words2(v546); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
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
								v576 = add64(splat64(v183 as u64), cat_w(v574, R([vdupq_n_u32(0); 2])));
								v577 = (cx.fp as u64 + 29192);
								v578 = (((v577 as u64)) as *const u32).read_unaligned();
								v579 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v265, v180, v210, v578);
								{ let i = words2(v574); stj_u64(v265, v579, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v584 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(1u32 as u32))));
								v586 = add64(splat64(v183 as u64), cat_w(v584, R([vdupq_n_u32(0); 2])));
								v587 = fla(cx.fp as u64 + 32256, 12);
								v588 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words2(v584); stj_u64(v265, cat_w(v588, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v593 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(2u32 as u32))));
								v595 = add64(splat64(v183 as u64), cat_w(v593, R([vdupq_n_u32(0); 2])));
								v596 = fla(cx.fp as u64 + 32768, 12);
								v597 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words2(v593); stj_u64(v265, cat_w(v597, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v602 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(3u32 as u32))));
								v604 = add64(splat64(v183 as u64), cat_w(v602, R([vdupq_n_u32(0); 2])));
								v605 = fla(cx.fp as u64 + 33280, 12);
								v606 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words2(v602); stj_u64(v265, cat_w(v606, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v611 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(4u32 as u32))));
								v613 = add64(splat64(v183 as u64), cat_w(v611, R([vdupq_n_u32(0); 2])));
								v614 = fla(cx.fp as u64 + 32260, 12);
								v615 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words2(v611); stj_u64(v265, cat_w(v615, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v620 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(5u32 as u32))));
								v622 = add64(splat64(v183 as u64), cat_w(v620, R([vdupq_n_u32(0); 2])));
								v623 = fla(cx.fp as u64 + 32264, 12);
								v624 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words2(v620); stj_u64(v265, cat_w(v624, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v629 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(6u32 as u32))));
								v631 = add64(splat64(v183 as u64), cat_w(v629, R([vdupq_n_u32(0); 2])));
								v632 = fla(cx.fp as u64 + 32772, 12);
								v633 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words2(v629); stj_u64(v265, cat_w(v633, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v638 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(7u32 as u32))));
								v640 = add64(splat64(v183 as u64), cat_w(v638, R([vdupq_n_u32(0); 2])));
								v641 = fla(cx.fp as u64 + 32776, 12);
								v642 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words2(v638); stj_u64(v265, cat_w(v642, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
						v662 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v221, v180, v215, v661);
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

/// `merge_ranks_inner`, called.
pub(super) unsafe fn i5b869f355c3a952e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v81: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v240: R<4>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v300: u64;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v317: u64;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v335: R<4>;
	let mut v339: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 115200);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words2(v58)[first(&v62)] as u32);
				v68 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 216);
					v127 = fla(cx.fp as u64 + 26880, 216);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v128, v129, false);
					v131 = fla(cx.fp as u64 + 118272, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 118272), iota(0), 216), &v123, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v123, 216);
					v134 = fla(cx.fp as u64 + 33792, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20180, 216);
					v139 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v140 = fla(cx.fp as u64 + 35840, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 101376, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 101376, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 38144, 104);
					v161 = lda_u32(add64(v75, splat64(8u64 as u64)), v123);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 98304, 64);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 41472, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 124416, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 124416, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						i35a9e1272bfa8632(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33808, 64);
						v211 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v206, 64);
						v213 = fla(cx.fp as u64 + 100352, 16);
						v214 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 100352)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 100360, 16);
						v217 = fla(cx.fp as u64 + 98328, 64);
						v218 = ld_u32(((cx.fp as u64 + 98328)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 100360)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 100364, 16);
						v221 = fla(cx.fp as u64 + 98348, 64);
						v222 = ld_u32(((cx.fp as u64 + 98348)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 100364)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 100864, 16);
						cpy(at((cx.fp as u64 + 100864), iota(0), 16), at((cx.fp as u64 + 100352), iota(0), 16), &v206, 16);
						v226 = fla(cx.fp as u64 + 44800, 16);
						cpy(at((cx.fp as u64 + 44800), iota(0), 16), at((cx.fp as u64 + 100864), iota(0), 16), &v206, 16);
						cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 2]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 45312, 216);
					v241 = any(&v176);
					if v241 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v173);
						v248 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 45312)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 52224, 216);
					if v241 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v173);
						v259 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 38144)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 38168, 104);
						v277 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 68352, 480);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 135680, 480);
							cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v272, 480);
							break 'b32;
						} else {
							i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279, v283);
							v296 = fla(cx.fp as u64 + 135680, 480);
							cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v272, 480);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 59136, 288);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							ic17da54b1730c6f2(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 126464, 288);
							cpy(at((cx.fp as u64 + 59136), iota(0), 288), at((cx.fp as u64 + 126464), iota(0), 288), &v272, 288);
							break 'b35;
						} else {
							ic47028b4981cd9e2(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 126464);
							cpy(at((cx.fp as u64 + 59136), iota(0), 288), [(v317 as u64); 8], &v272, 288);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 83712, 216);
						v321 = any(&v282);
						if v321 {
							i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b38;
						} else {
							i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279);
							v328 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 83712)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 90624, 216);
						if v321 {
							i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b41;
						} else {
							i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279);
							v339 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = if6adcec42abe5e82(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 2]))), v272, v94);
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
		id953ebc02d90f81f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `po_key_order`, called.
pub(super) unsafe fn i5c0f648ba45e0263(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: u32;
	let mut v24: R<4>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	v1 = k;
	v11 = (l64(a0)[first(&v1)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		v20 = 0u32;
		'l3: loop {
			v24 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u8(v24, v1, splat(((v20 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u8 as u32));
			v32 = add_r(a1, splat(152u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(v32, splat(4u32.wrapping_mul(v20) as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u32 as u32));
			v38 = any(&v1);
			if v38 {
				v40 = v20.wrapping_add(1u32);
				if v38 {
					if ((v40 < 64u32)) {
						v20 = v40;
						continue 'l3;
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
		ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
		return ;
	}
}

/// `blk`, called.
pub(super) unsafe fn i5c1fe0f335e0e672(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<2>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}


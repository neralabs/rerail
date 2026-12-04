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
pub(super) unsafe fn i09f8119c0d016ebc(cx: Cx) {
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
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u32;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: u64;
	let mut v229: u64;
	let mut v230: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v660: u64;
	let mut v661: u64;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v665: u64;
	let mut v666: u64;
	let mut v667: u32;
	let mut v668: R<2>;
	let mut v672: R<2>;
	let mut v670: i64;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v674: u64;
	let mut v676: u32;
	let mut v679: u64;
	let mut v682: u64;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v280: R<2>;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v329: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: u32;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: u32;
	let mut v309: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v454: u32;
	let mut v461: u32;
	let mut v462: R<1>;
	let mut v456: u32;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v513: u32;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: u32;
	let mut v514: bool;
	let mut v478: bool;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v435: u32;
	let mut v410: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v419: R<2>;
	let mut v423: u32;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v480: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v426: u32;
	let mut v427: u32;
	let mut v523: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v433: u32;
	let mut v525: u32;
	let mut v532: u32;
	let mut v527: u32;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v508: R<1>;
	let mut v446: u32;
	let mut v533: u32;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v579: R<2>;
	let mut v580: u64;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v542: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v653: u32;
	let mut v654: u32;
	let mut v655: u32;
	let mut v547: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v549: R<1>;
	let mut v550: u32;
	let mut v569: R<1>;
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
				v180 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, splat(v179 as u32));
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, splat(v182 as u32));
				v184 = (((v176 as u64)) as *const u64).read_unaligned();
				v185 = (v184 as u32);
				v186 = (l64(v180)[first(&v15)] as u64);
				v188 = (((v186.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v190 = (((v186.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v188 < v190)) {
					v195 = v188;
					break 'b28;
				} else {
					v195 = v190;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v195)) {
					(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v64 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v211 = add_r(splat(v198 as u32), v102);
							v212 = clt_r(v211, splat(v195 as u32));
							v213 = v212;
							v214 = any(&v213);
							if v214 {
								v227 = (l64(v180)[first(&v213)] as u64);
								v229 = (((v227.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v230 = mul_r(splat(4u32 as u32), v211);
								v235 = ld_u32((0u64.wrapping_add((v229 as u64)).wrapping_add((v227 as u64))) as *const u8, ix_on(v213, v230), 1);
								v236 = bsl_r(v213, v235, v199);
								v238 = bsl_r(v213, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v236.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v212);
								(v241, v242) = (v238, v236);
								break 'b37;
							} else {
								(v241, v242) = (v212, v199);
								break 'b37;
							}
						}
						'b43: {
							v243 = v241;
							v244 = any(&v243);
							if v244 {
								v246 = (l64(v180)[first(&v243)] as u64);
								v247 = (cx.fp as u64 + 29196);
								v248 = (((v247 as u64)) as *const u32).read_unaligned();
								v249 = fla(cx.fp as u64 + 32256, 12);
								v250 = i360f221861d7bf31(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v243, splat64(v104 as u64), v185, v246, v211, v248, v249);
								v251 = bsl_r(v243, v250, splat(if false { u32::MAX } else { 0 }));
								v252 = (cx.fp as u64 + 29200);
								v253 = (((v252 as u64)) as *const u32).read_unaligned();
								v254 = fla(cx.fp as u64 + 32768, 12);
								v255 = i360f221861d7bf31(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v243, splat64(v104 as u64), v185, v246, v211, v253, v254);
								v257 = bsl_r(v243, and_r(v255, v251), splat(if false { u32::MAX } else { 0 }));
								v258 = (cx.fp as u64 + 29204);
								v259 = (((v258 as u64)) as *const u32).read_unaligned();
								v260 = fla(cx.fp as u64 + 33280, 12);
								v261 = i360f221861d7bf31(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v243, splat64(v104 as u64), v185, v246, v211, v259, v260);
								v263 = bsl_r(v243, and_r(v261, v257), splat(if false { u32::MAX } else { 0 }));
								v266 = v263;
								break 'b43;
							} else {
								v266 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v267 = fla(cx.fp as u64 + 34304, 8);
							v268 = v266;
							v269 = bic_r(v15, v268);
							v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(1u32 as u32), v200));
							v272 = and_r(v102, splat(7));
							v273 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-3))));
							v274 = v103.checked_div(8u32).unwrap_or(0);
							v275 = (v274 <= 1u32);
							if v275 {
								v277 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v282, v283, v284) = (v271, 1u32, v201);
								'l46: loop {
									v285 = { let v = words1(v282); let l = words1(splat(v283 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v286 = iota(cx.lid0 % 32);
									v288 = cge_r(v286, splat(v283 as u32));
									v289 = bic_r(v15, v288);
									v291 = bsl_r(v289, v282, bsl_r(v288, v285, v284));
									v293 = cge_r(v272, splat(v283 as u32));
									v295 = bsl_r(v293, add_r(v282, v291), v282);
									v296 = v283.wrapping_shl(1u32 as u32);
									if ((v296 < 8u32)) {
										(v282, v283, v284) = (v295, v296, v291);
										continue 'l46;
									} else {
										v300 = { let v = words1(v295); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v300; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
										v302 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v295, v271), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v305 = fla(cx.fp as u64 + 37636, 8);
										v306 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
										v307 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v307 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v309 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v312, v313, v314, v315) = (v291, v202, v203, v204);
										break 'b52;
									}
								}
							} else {
								v280 = fla(cx.fp as u64 + 37888, 4);
								(v327, v328, v329) = (v271, 1u32, v202);
								'l47: loop {
									v330 = { let v = words1(v327); let l = words1(splat(v328 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v331 = iota(cx.lid0 % 32);
									v333 = cge_r(v331, splat(v328 as u32));
									v334 = bic_r(v15, v333);
									v336 = bsl_r(v334, v327, bsl_r(v333, v330, v329));
									v338 = cge_r(v272, splat(v328 as u32));
									v340 = bsl_r(v338, add_r(v327, v336), v327);
									v341 = v328.wrapping_shl(1u32 as u32);
									if ((v341 < 8u32)) {
										(v327, v328, v329) = (v340, v341, v336);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v340; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
											v347 = ceq_r(v272, splat(7u32 as u32));
											v348 = any(&v347);
											if v348 {
												v352 = add64(splat64(v49 as u64), mul64(cat_w(v273, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v353 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(v273); stj_u32(v347, v353, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v274 <= 8u32)) {
												v361 = clt_r(v272, splat(v274 as u32));
												v362 = bic_r(v15, v361);
												v366 = ld_u32(base_on(&v361, 0u64.wrapping_add((v49 as u64))), ix_on(v361, v272), 4);
												v368 = bsl_r(v362, splat(0u32 as u32), bsl_r(v361, v366, v203));
												(v378, v379, v380) = (v368, 1u32, v204);
												'l66: loop {
													v381 = { let v = words1(v378); let l = words1(splat(v379 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v383 = cge_r(v331, splat(v379 as u32));
													v384 = bic_r(v15, v383);
													v386 = bsl_r(v384, v378, bsl_r(v383, v381, v380));
													v388 = cge_r(v272, splat(v379 as u32));
													v390 = bsl_r(v388, add_r(v378, v386), v378);
													v391 = v379.wrapping_shl(1u32 as u32);
													if ((v391 < 8u32)) {
														(v378, v379, v380) = (v390, v391, v386);
														continue 'l66;
													} else {
														v395 = fla(cx.fp as u64 + 37632, 8);
														v396 = sub_r(v390, v368);
														v398 = { let v = words1(v396); let l = words1(and_r(v273, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v399 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v398, v399), v271), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v403 = fla(cx.fp as u64 + 37636, 8);
														v404 = { let v = words1(v390); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v404, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v371, v372) = (v368, v386);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v133 {
														'b83: {
															if v133 {
																if ((0u32 < v274)) {
																	(v426, v427) = (0u32, 0u32);
																	'l88: loop {
																		v430 = v49.wrapping_add((((v426 as u64)).wrapping_mul(4u64)));
																		v431 = (((v430 as u64)) as *const u32).read_unaligned();
																		(((v430 as u64)) as *mut u32).write_unaligned(v427);
																		v433 = v427.wrapping_add(v431);
																		if v133 {
																			v446 = v426.wrapping_add(1u32);
																			if v133 {
																				if ((v446 < v274)) {
																					(v426, v427) = (v446, v433);
																					continue 'l88;
																				} else {
																					v435 = v433;
																					break 'b83;
																				}
																			} else {
																				v435 = v433;
																				break 'b83;
																			}
																		} else {
																			v435 = v433;
																			break 'b83;
																		}
																	}
																} else {
																	v435 = 0u32;
																	break 'b83;
																}
															} else {
																v435 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v274 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v435);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v410 = fla(cx.fp as u64 + 37632, 8);
												v414 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v273, 4);
												v415 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v414, v415), v271), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v419 = fla(cx.fp as u64 + 37636, 8);
												v423 = (((v49.wrapping_add((((v274 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v423 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v371, v372) = (v203, v204);
												break 'b80;
											}
										}
										v374 = fla(cx.fp as u64 + 37632, 8);
										v375 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v312, v313, v314, v315) = (v201, v336, v371, v372);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v316 = fla(cx.fp as u64 + 38912, 8);
							v317 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v322 = and_r(v241, ceq_r(v266, R([vdupq_n_u32(0); 1])));
							v323 = bic_r(v15, v322);
							v325 = bsl_r(v323, splat(4294967295u32 as u32), bsl_r(v322, v211, v205));
							if v275 {
								v454 = { let v = words1(v325); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v461, v462) = (v454, v206);
								break 'b58;
							} else {
								'b65: {
									v456 = { let v = words1(v325); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v458 = ceq_r(v272, splat(0u32 as u32));
									v459 = any(&v458);
									if v459 {
										{ let i = words1(v273); stj_u32(v458, splat(v456 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v472 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v475, v476, v477) = (v15, v272, v206);
								'l70: loop {
									'b87: {
										v478 = any(&v475);
										if v478 {
											v486 = clt_r(v476, splat(v274 as u32));
											v487 = and_r(v475, v486);
											v488 = any(&v487);
											if v488 {
												v493 = add64(splat64(v49 as u64), mul64(cat_w(v476, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v494 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v487, v476), 4);
												v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v497 = clt_r(v494, v495);
												v498 = and_r(v487, v497);
												v499 = bic_r(v487, v497);
												v500 = ld_u32(base_on(&v498, 0u64.wrapping_add((v49 as u64))), ix_on(v498, v476), 4);
												v501 = bsl_r(v498, v500, v477);
												v502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v503 = bsl_r(v499, v502, v501);
												{ let i = words1(iota(0)); stj_u32(v487, v503, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v488 {
													v508 = bsl_r(v487, add_r(v476, splat(8u32 as u32)), v476);
													(v475, v476, v477) = (v487, v508, v503);
													continue 'l70;
												} else {
													v480 = v503;
													break 'b87;
												}
											} else {
												v480 = v477;
												break 'b87;
											}
										} else {
											v480 = v477;
											break 'b87;
										}
									}
									v481 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v482 = { let v = words1(v481); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v461, v462) = (v482, v480);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v461 < v207)) {
								v513 = v461;
								break 'b69;
							} else {
								v513 = v207;
								break 'b69;
							}
						}
						'b84: {
							v514 = any(&v268);
							if v514 {
								v516 = fla(cx.fp as u64 + 33288, 12);
								v517 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v519 = bsl_r(v268, R(core::array::from_fn(|r| vshlq_u32(v517.0[r], vdupq_n_s32(-3)))), v208);
								v522 = v519;
								break 'b84;
							} else {
								v522 = v208;
								break 'b84;
							}
						}
						'b95: {
							v523 = bsl_r(v269, splat(0u32 as u32), v522);
							if v275 {
								v525 = { let v = words1(v523); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v532 = v525;
								break 'b95;
							} else {
								'b102: {
									v527 = { let v = words1(v523); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v529 = ceq_r(v272, splat(0u32 as u32));
									v530 = any(&v529);
									if v530 {
										{ let i = words1(v273); stj_u32(v529, splat(v527 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v542 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v545, v546) = (v15, v272);
								'l106: loop {
									'b113: {
										v547 = any(&v545);
										if v547 {
											v554 = clt_r(v546, splat(v274 as u32));
											v555 = and_r(v545, v554);
											v556 = any(&v555);
											if v556 {
												v562 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v555, v546), 4);
												v563 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v555, add_r(v563, v562), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v556 {
													v569 = bsl_r(v555, add_r(v546, splat(8u32 as u32)), v546);
													(v545, v546) = (v555, v569);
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
									v549 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v550 = { let v = words1(v549); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v532 = v550;
									break 'b95;
								}
							}
						}
						'b105: {
							v533 = v209.wrapping_add(v532);
							if v514 {
								v572 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v574 = mul_r(splat(8u32 as u32), add_r(splat(v210 as u32), v572));
								v579 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v580 = (l64(v180)[first(&v268)] as u64);
								v581 = (cx.fp as u64 + 29192);
								v582 = (((v581 as u64)) as *const u32).read_unaligned();
								v583 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v268, v580, v211, splat(v582 as u32));
								sta_u64(v579, v268, v583);
								v590 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v591 = fla(cx.fp as u64 + 32256, 12);
								v592 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								sta_u64(v590, v268, cat_w(v592, R([vdupq_n_u32(0); 1])));
								v599 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v600 = fla(cx.fp as u64 + 32768, 12);
								v601 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								sta_u64(v599, v268, cat_w(v601, R([vdupq_n_u32(0); 1])));
								v608 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v609 = fla(cx.fp as u64 + 33280, 12);
								v610 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								sta_u64(v608, v268, cat_w(v610, R([vdupq_n_u32(0); 1])));
								v617 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v618 = fla(cx.fp as u64 + 32260, 12);
								v619 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								sta_u64(v617, v268, cat_w(v619, R([vdupq_n_u32(0); 1])));
								v626 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v627 = fla(cx.fp as u64 + 32264, 12);
								v628 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								sta_u64(v626, v268, cat_w(v628, R([vdupq_n_u32(0); 1])));
								v635 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v636 = fla(cx.fp as u64 + 32772, 12);
								v637 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								sta_u64(v635, v268, cat_w(v637, R([vdupq_n_u32(0); 1])));
								v644 = add64(v183, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v574, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
								v645 = fla(cx.fp as u64 + 32776, 12);
								v646 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								sta_u64(v644, v268, cat_w(v646, R([vdupq_n_u32(0); 1])));
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v651 = fla(cx.fp as u64 + 34308, 8);
						v652 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v653 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v654 = v210.wrapping_add(v653);
						v655 = v198.wrapping_add(v103);
						if ((v655 < v195)) {
							(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v655, v242, v271, v312, v313, v314, v315, v325, v462, v513, v523, v533, v654);
							continue 'l31;
						} else {
							(v216, v217, v218) = (v513, v654, v533);
							break 'b32;
						}
					}
				} else {
					(v216, v217, v218) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v221 = cne_r(v102, splat(0u32 as u32));
			v222 = bic_r(v15, v221);
			v223 = any(&v222);
			if v223 {
				'b42: {
					v660 = (l64(v183)[first(&v222)] as u64);
					v661 = v660.wrapping_add(336u64);
					if ((v216 != 4294967295u32)) {
						v665 = (l64(v180)[first(&v222)] as u64);
						v666 = (cx.fp as u64 + 29192);
						v667 = (((v666 as u64)) as *const u32).read_unaligned();
						v668 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v222, v665, splat(v216 as u32), splat(v667 as u32));
						v672 = v668;
						break 'b42;
					} else {
						v670 = (9223372036854775808u64 as i64);
						v672 = splat64(v670 as u64);
						break 'b42;
					}
				}
				(((v661 as u64)) as *mut i64).write_unaligned((l64(v672)[last(&v222)] as i64));
				v674 = v660.wrapping_add(320u64);
				v676 = 32u32.wrapping_add(64u32.wrapping_mul(v217));
				(((v674 as u64)) as *mut u64).write_unaligned(((v676 as u64)));
				v679 = v660.wrapping_add(328u64);
				(((v679 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				v682 = v660.wrapping_add(344u64);
				(((v682 as u64)) as *mut u64).write_unaligned(((v218 as u64)));
				(((v129.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v676);
				return;
			} else {
				return;
			}
		}
	}
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09ffde44c50cd8ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a15bf55f05272b4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v75 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<1, 2>(cat_w(v78, R([vdupq_n_u32(0); 1]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a15ecbabdbe820a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v119, 352);
						break 'b18;
					} else {
						i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v119, 352);
						break 'b18;
					}
				}
				i79319b9f74577fae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v154, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		iaf667aa8362bfc64(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a1cf56700405d1b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a3340b589642ddc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i3134601d520d844c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, splat(a3 as u32), a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `wv_fits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a5bc38c18e84202(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a1)[first(&v2)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v2)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v42 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v43 = and_r(v42, splat(255u32 as u32));
			v47 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = i6b35ecf22278f70e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v43, a6);
			v50 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v51 = and_r(v2, v50);
			v52 = bic_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				(v61, v62, v63, v64, v65, v66) = (v52, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v51, splat(if v15 { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v67 = any(&v61);
						if v67 {
							v75 = clt_r(v62, v47);
							v76 = and_r(v61, v75);
							v77 = any(&v76);
							if v77 {
								'b14: {
									v84 = bsl_r(v76, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v62)))), v63);
									v86 = add64(a0, cat_w(v84, R([vdupq_n_u32(0); 1])));
									v87 = lda_u32(v86, v76);
									v89 = ceq_r(v87, splat(3u32 as u32));
									v90 = and_r(v76, v89);
									v91 = any(&v90);
									if v91 {
										v94 = iaa49933f0b248bb6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v90, a0, a1, a2, v43, a6, v62);
										v98 = lda_u32(add64(a0, cat_w(add_r(v84, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
										v101 = iaa49933f0b248bb6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v90, a0, a1, a2, v43, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v103 = ne64(v94, v101);
										v104 = and_r(v90, v103);
										v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v64);
										v106 = orr_r(v65, v104);
										v107 = bic_r(v90, v106);
										(v110, v111, v112) = (v107, v106, v105);
										break 'b14;
									} else {
										(v110, v111, v112) = (v10, v65, v64);
										break 'b14;
									}
								}
								'b19: {
									v113 = bic_r(v76, v110);
									v114 = bic_r(v113, v111);
									v115 = any(&v114);
									if v115 {
										'b20: {
											v117 = lda_u32(v86, v114);
											v118 = ceq_r(v117, splat(2u32 as u32));
											v120 = orr_r(v118, ceq_r(v117, splat(4u32 as u32)));
											v123 = bsl_r(v114, orr_r(v120, ceq_r(v117, splat(5u32 as u32))), v66);
											v124 = v123;
											v125 = and_r(v114, v124);
											v126 = any(&v125);
											if v126 {
												v135 = iaa49933f0b248bb6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, v43, a6, v62);
												v136 = i0ff94832e40a6a22(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, a3, a4, v84);
												v138 = bsl_r(v125, ne64(v135, v136), v123);
												v141 = v138;
												break 'b20;
											} else {
												v141 = v123;
												break 'b20;
											}
										}
										v142 = v141;
										v143 = and_r(v114, v142);
										v144 = bsl_r(v143, splat(if false { u32::MAX } else { 0 }), v112);
										v145 = orr_r(v111, v143);
										(v129, v130, v131) = (v145, v144, v123);
										break 'b19;
									} else {
										(v129, v130, v131) = (v111, v112, v66);
										break 'b19;
									}
								}
								v132 = bic_r(v76, v129);
								v133 = any(&v132);
								if v133 {
									v148 = bsl_r(v132, add_r(v62, splat(1u32 as u32)), v62);
									(v61, v62, v63, v64, v65, v66) = (v132, v148, v84, v130, v129, v131);
									continue 'l6;
								} else {
									(v69, v70) = (v129, v130);
									break 'b11;
								}
							} else {
								(v69, v70) = (v65, v64);
								break 'b11;
							}
						} else {
							(v69, v70) = (v65, v64);
							break 'b11;
						}
					}
					v71 = bic_r(v52, v69);
					v72 = bsl_r(v71, splat(if true { u32::MAX } else { 0 }), v70);
					v57 = v72;
					break 'b5;
				}
			} else {
				v57 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v55 = id84f3cb64d105f6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, v27, a2, v32, a4, a5, a6);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7e16d83837f7fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<2>;
	let mut v164: u64;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v186: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v117 as u32));
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v120 as u32));
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, splat(v123 as u32));
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i06185724538a9601(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 2u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v137 as u32));
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v140 as u32));
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v147 = (l64(v138)[first(&v131)] as u64);
					v149 = eq64(v138, splat64(v147 as u64));
					v150 = bic_r(v131, v149);
					v151 = (l64(v141)[first(&v131)] as u64);
					v153 = eq64(v141, splat64(v151 as u64));
					v154 = bic_r(v131, v153);
					v155 = orr_r(v150, v154);
					v156 = any(&v155);
					if v156 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v160 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v147, v151, 8u32, v143, v145);
						v164 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v164 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v169 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v169 as u32));
				v172 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v172 as u32));
				v174 = (((v122 as u64)) as *const u32).read_unaligned();
				v175 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v174 as u32));
				v176 = (((v136 as u64)) as *const u32).read_unaligned();
				v177 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, splat(v176 as u32));
				v178 = if8db20f9744d7eab(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), v118, v170, v173, v175, v177, v135, v121, v85, v126, 2u32, splat64(0u64 as u64), splat(0u32 as u32));
				v180 = lda_u32(add64(v121, splat64(324u64 as u64)), v131);
				v186 = add64(v121, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v85), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
				sta_u32(v186, v131, orr_r(splat(536870912u32 as u32), v178));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0acb5e998608b257(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0afba490adb3a227(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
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
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: u64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v198: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: u64;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v226: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v269: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v259: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 44032);
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v14, v100);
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
		v111 = and_r(v14, v110);
		v112 = bic_r(v14, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v125 as u32));
			v128 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v128 as u32));
			v131 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v131 as u32));
			v134 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v135 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v134 as u32));
			v137 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v137 as u32));
			v140 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, splat(v140 as u32));
			v142 = add64(v138, splat64(324u64 as u64));
			v143 = lda_u32(v142, v112);
			v150 = lda_u32(add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v143, v93), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v112);
			v152 = cne_r(v150, splat(1610612737u32 as u32));
			v153 = and_r(v112, v152);
			v154 = orr_r(v111, v153);
			v155 = bic_r(v112, v154);
			v156 = any(&v155);
			if v156 {
				'b15: {
					v159 = (((v82 as u64)) as *const u32).read_unaligned();
					v161 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = lda_u32(v142, v155);
					v169 = lda_u32(add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v162, v93), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v155);
					v170 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v169, splat(v159 as u32));
					v171 = i0ba82dfc0a0b17f6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159);
					v172 = ia0869937e60829e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159, v161);
					v173 = fla(cx.fp as u64 + 22784, 48);
					v174 = v79.wrapping_add(56u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, splat(v175 as u32));
					v178 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, splat(v178 as u32));
					v180 = fla(cx.fp as u64 + 24320, 48);
					v181 = (l64(v176)[first(&v155)] as u64);
					v183 = eq64(v176, splat64(v181 as u64));
					v184 = bic_r(v155, v183);
					v185 = (l64(v179)[first(&v155)] as u64);
					v187 = eq64(v179, splat64(v185 as u64));
					v188 = bic_r(v155, v187);
					v189 = orr_r(v184, v188);
					v190 = any(&v189);
					if v190 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v79, v176, v179, 5u32, v161, 2u32);
						v194 = fla(cx.fp as u64 + 30208, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 30208), iota(0), 48), &v155, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v79, v181, v185, 5u32, v161, 2u32);
						v198 = (cx.fp as u64 + 30208);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v198 as u64); 8], &v155, 48);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v155, 48);
					v203 = cne_r(v171, splat(4294967295u32 as u32));
					v204 = and_r(v155, v203);
					v205 = bic_r(v155, v203);
					v206 = any(&v204);
					if v206 {
						'b21: {
							v208 = i4c16986c4056e16b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v204, splat64(v65 as u64), v126, v129, v132, v135, v173, v138, v141, v93, v170, v172, v159, v161);
							v209 = i13e48c05754b6991(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v204, splat64(v65 as u64), v126, v129, v132, v135, v173, v138, v93, v170, v171);
							v210 = mul_r(splat(4u32 as u32), v208);
							v216 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v210, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v204);
							v219 = add64(v209, sx64(v216));
							v221 = lt64s(v219, splat64((0i64 as i64) as u64));
							v222 = and_r(v204, v221);
							v223 = any(&v222);
							if v223 {
								v228 = (((v174 as u64)) as *const u32).read_unaligned();
								v229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v222, v65, splat(v228 as u32));
								{ let a = l64(add64(v229, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v222); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v232 = v90.wrapping_add(360u64);
								(((v232 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v235 = orr_r(v154, v222);
								v238 = v235;
								break 'b21;
							} else {
								v238 = v154;
								break 'b21;
							}
						}
						v239 = bic_r(v204, v238);
						v240 = any(&v239);
						if v240 {
							v246 = add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v210, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
							sta_u32(v246, v239, (lo::<1, 2>(v209)));
							v249 = eq64(v209, splat64((0i64 as i64) as u64));
							v250 = eq64(v219, splat64((0i64 as i64) as u64));
							v251 = and_r(v249, splat(1));
							v254 = ceq_r(v251, and_r(v250, splat(1)));
							v255 = and_r(v239, v254);
							v256 = any(&v255);
							if v256 {
								v259 = lda_u32(v142, v255);
								sta_u32(add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v259, v93), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v255, splat(1879048190u32 as u32));
								break 'b20;
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v226 = any(&v205);
				if v226 {
					'b30: {
						v269 = lda_u32(v142, v205);
						v276 = lda_u32(add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v269, v93), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v205);
						v278 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v276.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v279 = v278;
						v280 = and_r(v205, v279);
						v281 = any(&v280);
						if v281 {
							v284 = i6a67fd23d2f14696(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v280, v126, v135, v138, v93, v159);
							v286 = bsl_r(v280, cne_r(v284, splat(4294967295u32 as u32)), v278);
							v289 = v286;
							break 'b30;
						} else {
							v289 = v278;
							break 'b30;
						}
					}
					v290 = v289;
					v291 = and_r(v205, v290);
					v292 = any(&v291);
					if v292 {
						v295 = i4c16986c4056e16b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v291, splat64(v65 as u64), v126, v129, v132, v135, v173, v138, v141, v93, v170, and_r(v172, splat(2147483647u32 as u32)), v159, v161);
						v297 = cne_r(v295, splat(4294967295u32 as u32));
						v298 = and_r(v291, v297);
						v299 = any(&v298);
						if v299 {
							v302 = lda_u32(v142, v298);
							sta_u32(add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v302, v93), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v298, splat(1879048191u32 as u32));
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
		} else {
			return ;
		}
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b1f1729506d293d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
							v42 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, v25);
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v53 = bsl_r(v48, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v48, v53, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = id9d83c6b1b0813a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}


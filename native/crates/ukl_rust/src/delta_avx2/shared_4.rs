//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f77ced3301a739(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072f14911d3be9ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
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
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v213: u32;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v300: u64;
	let mut v303: R<1>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v311: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v291: R<1>;
	let mut v336: u64;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v456: u32;
	let mut v460: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v376: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v454: R<1>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v422: R<1>;
	let mut v424: R<2>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
					v174 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
					v182 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), v181, splat(v170 as u32));
					v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v185 = v184.wrapping_sub(1u32);
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
					v193 = fla(cx.fp as u64 + 24320, 48);
					v195 = splat(if ((v189 == v189)) { u32::MAX } else { 0 });
					v196 = bic_r(v166, v195);
					v198 = splat(if ((v192 == v192)) { u32::MAX } else { 0 });
					v199 = bic_r(v166, v198);
					v200 = orr_r(v196, v199);
					v201 = any(&v200);
					if v201 {
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, splat64(v189 as u64), splat64(v192 as u64), 5u32, v172, 2u32);
						v205 = fla(cx.fp as u64 + 36352, 48);
						cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 36352), &v166, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v209 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v209 as u64); 8], &v166, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 24320), &v166, 48);
				v213 = (((v152 as u64)) as *const u32).read_unaligned();
				v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v213 as u32), v103), splat(2u32 as u32))));
				v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v217), 1);
				v221 = v220;
				v222 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
				v223 = cne_r(v222, splat(4294967295u32 as u32));
				v224 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170, v172);
				v225 = i59fce7871c25a248(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224);
				v226 = and_r(v225, splat(v185 as u32));
				(v228, v229, v230, v231, v232, v233) = (v166, splat(0u32 as u32), v226, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l16: loop {
					'b21: {
						v234 = any(&v228);
						if v234 {
							v240 = cle_r(v229, splat(v185 as u32));
							v241 = and_r(v228, v240);
							v242 = any(&v241);
							if v242 {
								'b26: {
									v245 = v151.wrapping_add(384u64);
									v246 = mul_r(splat(16u32 as u32), v230);
									v248 = add64(splat64(v245 as u64), cat_w(v246, R([vdupq_n_u32(0); 1])));
									v249 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v241); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v250 = bsl_r(v241, v249, v231);
									v252 = ceq_r(v250, splat(0u32 as u32));
									v253 = and_r(v241, v252);
									v254 = any(&v253);
									if v254 {
										v258 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v253); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v259 = bsl_r(v253, v258, v250);
										v262 = v259;
										break 'b26;
									} else {
										v262 = v250;
										break 'b26;
									}
								}
								'b32: {
									v264 = ceq_r(v262, splat(0u32 as u32));
									v265 = and_r(v241, v264);
									v266 = bsl_r(v265, splat(if true { u32::MAX } else { 0 }), v232);
									v267 = orr_r(v233, v265);
									v268 = bic_r(v241, v267);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v273 = iebd23501324adbb8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v269, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224, sub_r(v262, splat(1u32 as u32)), v170, v172);
										v274 = v273;
										v275 = and_r(v269, v274);
										v276 = orr_r(v267, v275);
										v277 = bic_r(v269, v276);
										v278 = bic_r(v277, v165);
										v281 = bsl_r(v278, and_r(add_r(v230, splat(1u32 as u32)), splat(v185 as u32)), v230);
										(v284, v285) = (v276, v281);
										break 'b32;
									} else {
										(v284, v285) = (v267, v230);
										break 'b32;
									}
								}
								v286 = bic_r(v241, v284);
								v287 = bic_r(v286, v165);
								v288 = any(&v287);
								if v288 {
									v291 = bsl_r(v287, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233) = (v287, v291, v285, v250, v266, v284);
									continue 'l16;
								} else {
									(v236, v237) = (v285, v266);
									break 'b21;
								}
							} else {
								(v236, v237) = (v230, v232);
								break 'b21;
							}
						} else {
							(v236, v237) = (v230, v232);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v294 = v223;
							v295 = and_r(v166, v294);
							v296 = bic_r(v166, v294);
							v297 = any(&v295);
							if v297 {
								v300 = v151.wrapping_add(384u64);
								v303 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(1u32 as u32)));
								v305 = add64(splat64(v300 as u64), cat_w(v303, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v300 as u64)), v303, 1); let xs = words1(v221); let ys = [0; 8]; let b = bits(&v295); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v310 = v237;
								break 'b31;
							} else {
								v310 = splat(if v61 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b39: {
							v311 = any(&v296);
							if v311 {
								'b40: {
									v313 = and_r(v224, splat(2147483647u32 as u32));
									v315 = add_r(splat(v172.wrapping_mul(8u32) as u32), v313);
									v317 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v320 = add_r(add_r(splat(v317 as u32), mul_r(splat(128u32 as u32), v315)), splat(8u32 as u32));
									v323 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v296, v320), 1);
									v324 = cne_r(v323, splat(0u32 as u32));
									v325 = v324;
									v326 = and_r(v296, v325);
									v327 = any(&v326);
									if v327 {
										v336 = v151.wrapping_add(384u64);
										v339 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(2u32 as u32)));
										v341 = add64(splat64(v336 as u64), cat_w(v339, R([vdupq_n_u32(0); 1])));
										v342 = ia85c9f7f4c1f9a83(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v326, splat64(v75 as u64), splat64(v136 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103);
										{ let a = at(0u64.wrapping_add((v336 as u64)), v339, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v342)))); let ys = [0; 8]; let b = bits(&v326); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v349 = ceq_r(v237, R([vdupq_n_u32(0); 1]));
								v350 = and_r(v296, v349);
								v351 = bic_r(v296, v349);
								v352 = bsl_r(v350, splat(if false { u32::MAX } else { 0 }), v310);
								v353 = any(&v351);
								if v353 {
									'b49: {
										v355 = and_r(v351, v325);
										v356 = fla(cx.fp as u64 + 22816, 48);
										v357 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v360 = and_r(v324, cne_r(v357, splat(0u32 as u32)));
										v361 = and_r(v351, v360);
										v362 = bic_r(v351, v360);
										v363 = any(&v361);
										if v363 {
											'b50: {
												v366 = fla(cx.fp as u64 + 27904, 128);
												v367 = i3b718ac0cfb44665(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v366);
												v368 = ibbc405d6e7a7afd5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v145 as u64), v186, v313, v366, v367);
												v369 = cne_r(v173, splat(4294967295u32 as u32));
												v370 = v369;
												v371 = and_r(v361, v370);
												v372 = any(&v371);
												if v372 {
													v378 = i2115e93c13705f54(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v371, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
													v380 = bsl_r(v371, cne_r(v378, splat(4294967295u32 as u32)), v369);
													v383 = v380;
													break 'b50;
												} else {
													v383 = v369;
													break 'b50;
												}
											}
											v385 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v386 = and_r(v361, v385);
											v387 = bic_r(v361, v385);
											v388 = ceq_r(v368, splat(0u32 as u32));
											v390 = bsl_r(v386, and_r(v388, v383), v352);
											v391 = any(&v387);
											if v391 {
												v393 = v388;
												v394 = and_r(v387, v393);
												v395 = bic_r(v387, v393);
												v397 = bsl_r(v394, ceq_r(v383, R([vdupq_n_u32(0); 1])), v390);
												v398 = any(&v395);
												if v398 {
													'b62: {
														v402 = ceq_r(and_r(v368, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v403 = v402;
														v404 = and_r(v395, v403);
														v405 = any(&v404);
														if v405 {
															v408 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 8], &v404, 176);
															v410 = fla(cx.fp as u64 + 38912, 48);
															cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 22784), &v404, 48);
															v412 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v413 = fla(cx.fp as u64 + 38936, 48);
															v414 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v419 = lda_u32(add64(v412, mul64(cat_w(add_r(v414, v313), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v404);
															v420 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v404, v408, v419);
															v422 = sub_r(and_r(v368, splat(268435455u32 as u32)), splat(1u32 as u32));
															v424 = lda_u64(add64(v420, splat64(600u64 as u64)), v404);
															v430 = lda_u32(add64(v420, add64(v424, cat_w(mul_r(splat(4u32 as u32), v422), R([vdupq_n_u32(0); 1])))), v404);
															v432 = bsl_r(v404, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v430.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v402);
															v435 = v432;
															break 'b62;
														} else {
															v435 = v402;
															break 'b62;
														}
													}
													v436 = bsl_r(v395, v435, v397);
													v375 = v436;
													break 'b49;
												} else {
													v375 = v397;
													break 'b49;
												}
											} else {
												v375 = v390;
												break 'b49;
											}
										} else {
											v375 = v352;
											break 'b49;
										}
									}
									v376 = any(&v362);
									if v376 {
										'b59: {
											v438 = ceq_r(v173, splat(4294967295u32 as u32));
											v439 = v438;
											v440 = bic_r(v362, v439);
											v441 = any(&v440);
											if v441 {
												v444 = i2115e93c13705f54(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
												v445 = cne_r(v444, splat(4294967295u32 as u32));
												v446 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v447 = and_r(v445, splat(1));
												v450 = bsl_r(v440, ceq_r(v447, and_r(v446, splat(1))), v438);
												v453 = v450;
												break 'b59;
											} else {
												v453 = v438;
												break 'b59;
											}
										}
										v454 = bsl_r(v362, v453, v375);
										v330 = v454;
										break 'b39;
									} else {
										v330 = v375;
										break 'b39;
									}
								} else {
									v330 = v352;
									break 'b39;
								}
							} else {
								v330 = v310;
								break 'b39;
							}
						}
						v332 = ceq_r(v330, R([vdupq_n_u32(0); 1]));
						v333 = and_r(v166, v332);
						v334 = any(&v333);
						if v334 {
							v456 = (((v152 as u64)) as *const u32).read_unaligned();
							v460 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v456 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v460); stj_u32(v333, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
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
	}
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i074f54f6be0a8aff(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = if9d0dc3e7fc37aa9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = ie9b3587d199a8256(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i816da2d0b43d01c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `order_fences_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0762518fa46be492(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 7424, 144);
	v7 = fla(cx.fp as u64 + 12032, 144);
	i2b35a1eae4442272(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla(cx.fp as u64 + 7560, 144);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla(cx.fp as u64 + 7536, 144);
	v20 = ld_u32(((cx.fp as u64 + 7536)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07cbd5adc1dd9805(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v120: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(32u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 32);
					zrob((cx.fp as u64 + 3328), &v42, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v65 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 32);
					v66 = add64(a0, splat64(64u64 as u64));
					v68 = add64(v66, splat64(v35.wrapping_mul(8u64) as u64));
					v69 = lda_u64(v68, v42);
					v70 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v69, v70, splat(0u32 as u32), a2);
					v72 = lda_u64(v68, v42);
					v73 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v72, v73, splat(1u32 as u32), a3);
					v76 = cgt_r(v65, splat(2u32 as u32));
					v77 = and_r(v42, v76);
					v78 = any(&v77);
					if v78 {
						v86 = lda_u64(v68, v77);
						v87 = lda_u32(v37, v77);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v77, v86, v87, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v92 = cgt_r(v65, splat(3u32 as u32));
					v93 = and_r(v42, v92);
					v94 = any(&v93);
					if v94 {
						v96 = lda_u64(v68, v93);
						v97 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v96, v97, splat(3u32 as u32), splat64(a5 as u64));
						v99 = lda_u64(v68, v93);
						v100 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v99, v100, splat(4u32 as u32), a6);
						v102 = lda_u64(v68, v93);
						v103 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v102, v103, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v107 = lda_u64(v68, v42);
				v108 = lda_u32(v37, v42);
				v110 = lda_u32(add64(a0, splat64(132u64 as u64)), v42);
				v112 = lda_u64(add64(v107, splat64(600u64 as u64)), v42);
				sta_u32(add64(v107, add64(v112, cat_w(mul_r(splat(4u32 as u32), v108), R([vdupq_n_u32(0); 1])))), v42, v110);
				i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v107, v108, v110);
				v120 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v120, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v81 = add64(a0, splat64(v36 as u64));
		v82 = lda_u32(v81, v1);
		sta_u32(v81, v1, add_r(v82, splat(1u32 as u32)));
		return ;
	} else {
		i152edc3facac564d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07f07bcc0b068612(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v36: R<1>;
	let mut v50: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v75: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v80: bool;
	let mut v135: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v124: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v176: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v120: R<1>;
	let mut v170: R<1>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v178: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v236: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<2>;
	let mut v267: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<1>;
	v4 = k;
	v8 = 0u32;
	v20 = fla(cx.fp as u64 + 6656, 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(v31, v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, cat_w(add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
							v69 = add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v70 = (words1(v31)[first(&v60)] as u32);
							v71 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v70, v69);
							v72 = ceq_r(v71, v25);
							(v77, v78, v79) = (v60, splat(0u32 as u32), v72);
							'l11: loop {
								'b24: {
									v80 = any(&v77);
									if v80 {
										v102 = and_r(clt_r(v78, v71), v79);
										v103 = and_r(v77, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
											v110 = add64(v65, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v114 = lda_u32(add64(v110, mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v103);
											v116 = bsl_r(v103, ceq_r(v114, v78), v79);
											if v104 {
												v120 = bsl_r(v103, add_r(v78, splat(1u32 as u32)), v78);
												(v77, v78, v79) = (v103, v120, v116);
												continue 'l11;
											} else {
												v82 = v116;
												break 'b24;
											}
										} else {
											v82 = v79;
											break 'b24;
										}
									} else {
										v82 = v79;
										break 'b24;
									}
								}
								v84 = bsl_r(v60, orr_r(v33, v82), v33);
								v85 = add64(v20, splat64(36u64 as u64));
								v86 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v85, mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v91 = add64(v20, splat64(16u64 as u64));
								v92 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v60, add_r(v92, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v91, mul64(cat_w(v92, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, v71);
								v75 = v84;
								break 'b12;
							}
						} else {
							v75 = v33;
							break 'b12;
						}
					}
					if v47 {
						v124 = bsl_r(v46, add_r(v31, splat(1u32 as u32)), v31);
						(v30, v31, v32, v33) = (v46, v124, v56, v75);
						continue 'l1;
					} else {
						v36 = v75;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 1])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v133, v134) = (v41, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v135 = any(&v133);
						if v135 {
							v153 = clt_r(v134, v25);
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add64(v20, splat64(56u64 as u64));
								v159 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v162 = add64(v158, mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v162, mul64(cat_w(v134, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v154, v134);
								if v155 {
									v170 = bsl_r(v154, add_r(v134, splat(1u32 as u32)), v134);
									(v133, v134) = (v154, v170);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v137 = add64(v20, splat64(36u64 as u64));
					v138 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v143 = add64(v20, splat64(16u64 as u64));
					v144 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v41, add_r(v144, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v143, mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v129 = fla(cx.fp as u64 + 6660, 216);
		v130 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v130, |j| (((cx.fp as u64 + 6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v173, v174, v175) = (v4, splat(0u32 as u32), splat(v8 as u32));
		'l21: loop {
			'b36: {
				v176 = any(&v173);
				if v176 {
					v182 = clt_r(v174, v28);
					v183 = and_r(v173, v182);
					v184 = any(&v183);
					if v184 {
						'b40: {
							v187 = lda_u64(v22, v183);
							v192 = lda_u32(add64(v187, cat_w(add_r(splat(64u32 as u32), mul_r(v174, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v183);
							v193 = bsl_r(v183, v192, v175);
							v196 = ceq_r(and_r(v193, splat(1u32 as u32)), splat(0u32 as u32));
							v197 = and_r(v183, v196);
							v198 = bic_r(v183, v197);
							v199 = any(&v198);
							if v199 {
								v202 = add64(v20, splat64(36u64 as u64));
								v203 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v202, mul64(cat_w(v203, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v198, v193);
								v208 = add64(v20, splat64(16u64 as u64));
								v209 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v212 = add64(v208, mul64(cat_w(v209, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v213 = lda_u64(v22, v198);
								v214 = add64(v20, splat64(56u64 as u64));
								v215 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v218 = add64(v214, mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v219 = (words1(v174)[first(&v198)] as u32);
								v220 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v198, v213, v219, v218);
								sta_u32(v212, v198, v220);
								v222 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v198, add_r(v222, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v184 {
							v229 = bsl_r(v183, add_r(v174, splat(1u32 as u32)), v174);
							(v173, v174, v175) = (v183, v229, v193);
							continue 'l21;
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
			v178 = fla(cx.fp as u64 + 6668, 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v232, v233, v234, v235) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v236 = any(&v232);
					if v236 {
						v253 = clt_r(v233, v28);
						v254 = and_r(v232, v253);
						v255 = any(&v254);
						if v255 {
							'b50: {
								v258 = lda_u64(v22, v254);
								v260 = lda_u32(add64(v258, splat64(12u64 as u64)), v254);
								v261 = cne_r(v260, splat(0u32 as u32));
								v262 = v261;
								v263 = and_r(v254, v262);
								v264 = any(&v263);
								if v264 {
									v267 = lda_u64(v22, v263);
									v272 = lda_u32(add64(v267, cat_w(add_r(splat(64u32 as u32), mul_r(v233, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v263);
									v273 = bsl_r(v263, v272, v234);
									v275 = bsl_r(v263, ceq_r(v273, splat(32u32 as u32)), v261);
									(v278, v279) = (v275, v273);
									break 'b50;
								} else {
									(v278, v279) = (v261, v234);
									break 'b50;
								}
							}
							v280 = v278;
							v281 = and_r(v254, v280);
							v282 = bic_r(v254, v280);
							v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(1u32 as u32), v235));
							v285 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v254, add_r(v285, v284), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v255 {
								v290 = bsl_r(v254, add_r(v233, splat(1u32 as u32)), v233);
								(v232, v233, v234, v235) = (v254, v290, v279, v284);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v238 = fla(cx.fp as u64 + 6664, 216);
				v239 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
				v240 = lda_u64(v22, v4);
				v242 = lda_u32(add64(v240, splat64(12u64 as u64)), v4);
				v244 = ceq_r(v242, splat(3u32 as u32));
				v245 = bic_r(v4, v244);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v239, bsl_r(v245, splat(0u32 as u32), v25)), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v249 = fla(cx.fp as u64 + 15360, 216);
				cpyb((cx.fp as u64 + 15360), (cx.fp as u64 + 6656), &v4, 216);
				return ;
			}
		}
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08025688b2fbb028(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u64;
	let mut v198: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: R<1>;
	v10 = k;
	v49 = 0u64;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64 + 7936);
	v60 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64 + 41984);
	{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	v65 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v87 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v92 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v87, splat(v92 as u32));
			v94 = v93;
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v99 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v100 = (v99 != 0u32);
					if v100 {
						v115 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v113 = bsl_r(v95, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
						v115 = v113;
						break 'b8;
					}
				}
				v116 = bsl_r(v95, v115, v93);
				v103 = v116;
				break 'b7;
			} else {
				v103 = v93;
				break 'b7;
			}
		}
		v104 = v103;
		v105 = and_r(v10, v104);
		v106 = bic_r(v10, v105);
		v107 = any(&v106);
		if v107 {
			v119 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v119);
			v122 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v122);
			v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v87), splat(3u32 as u32))));
			v132 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v106, v129), 1);
			v133 = (((v76 as u64)) as *const u32).read_unaligned();
			v136 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v137 = and_r(v106, v136);
			v138 = orr_r(v105, v137);
			v139 = bic_r(v106, v138);
			v140 = any(&v139);
			if v140 {
				v143 = v73.wrapping_add(20u64);
				v144 = (((v143 as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, v59, v144);
				v146 = ic83a5d3c3daa8ab0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v139, splat64(v120 as u64), splat64(v145 as u64), splat64(v123 as u64), v87, v133, 3u32);
				v148 = ceq_r(v146, splat(4294967295u32 as u32));
				v149 = and_r(v139, v148);
				v150 = orr_r(v138, v149);
				v151 = bic_r(v139, v150);
				v152 = any(&v151);
				if v152 {
					'b17: {
						v155 = fla(cx.fp as u64 + 21248, 48);
						v156 = v73.wrapping_add(24u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v157);
						v160 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v160);
						v163 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v165 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v166 = fla(cx.fp as u64 + 22784, 48);
						v168 = splat(if ((v158 == v158)) { u32::MAX } else { 0 });
						v169 = bic_r(v151, v168);
						v171 = splat(if ((v161 == v161)) { u32::MAX } else { 0 });
						v172 = bic_r(v151, v171);
						v173 = orr_r(v169, v172);
						v174 = any(&v173);
						if v174 {
							i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v73, splat64(v158 as u64), splat64(v161 as u64), 8u32, v163, v165);
							v178 = fla(cx.fp as u64 + 28160, 48);
							cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v151, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v73, v158, v161, 8u32, v163, v165);
							v182 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v182 as u64); 8], &v151, 48);
							break 'b17;
						}
					}
					'b20: {
						cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v151, 48);
						v186 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, splat64(v120 as u64), splat64(v123 as u64), v87, v133);
						v187 = v186;
						v188 = and_r(v151, v187);
						v189 = bic_r(v151, v187);
						v190 = any(&v188);
						if v190 {
							v193 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v188, v59, v193);
							v197 = v194;
							break 'b20;
						} else {
							v197 = v49;
							break 'b20;
						}
					}
					'b23: {
						v198 = any(&v189);
						if v198 {
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v189, v59, v201);
							v203 = bsl_w(v189, splat64(v202 as u64), splat64(v197 as u64));
							v206 = v203;
							break 'b23;
						} else {
							v206 = splat64(v197 as u64);
							break 'b23;
						}
					}
					v208 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v208);
					v211 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v211);
					v213 = (((v143 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v213);
					v215 = (((v156 as u64)) as *const u32).read_unaligned();
					v216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v215);
					v218 = ife5a431cb06a213a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, splat64(v59 as u64), splat64(v120 as u64), splat64(v209 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), v155, splat64(v123 as u64), v87, v146, 3u32, v206, and_r(v132, splat(268435455u32 as u32)));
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
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086c25358bf29e51(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 7424, 144);
		v10 = fla(cx.fp as u64 + 12032, 144);
		i2b35a1eae4442272(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v12 = fla(cx.fp as u64 + 31744, 144);
		cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v1, 144);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v1, 144);
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v16);
		v18 = fla(cx.fp as u64 + 7552, 144);
		v19 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
		v20 = fla(cx.fp as u64 + 7532, 144);
		v21 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
		v23 = add64(splat64(v17 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v19), 1);
		v26 = cge_r(v24, v21);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = mul_r(splat(16u32 as u32), v24);
			{ let i = words1(v19); stj_u32(v28, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v33 = add_r(v19, splat(4u32 as u32));
			v35 = add64(splat64(v17 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
			v36 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v28, v33), 1);
			{ let i = words1(v33); stj_u32(v28, eor_r(v36, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v40 = bsl_r(v28, clt_r(v31, v21), splat(if false { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d805556ce46720(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v21: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v130: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v161: bool;
	let mut v193: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v205: R<2>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v265: R<2>;
	let mut v244: bool;
	let mut v256: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v347: R<2>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v360: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v439: bool;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v534: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<2>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	'b5: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v21 = R([vdupq_n_u32(0); 1]);
		v35 = cat_w(a2, R([vdupq_n_u32(0); 1]));
		v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v39), 1);
		v43 = cat_w(v42, R([vdupq_n_u32(0); 1]));
		v44 = add_r(a1, splat(24u32 as u32));
		v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v44), 1);
		v51 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v42, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v55 = cne_r(and_r(ge64(v43, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v56 = bic_r(v8, v55);
		v57 = bsl_w(v56, v51, splat64(18446744073709551615u64 as u64));
		v61 = cne_r(and_r(ceq_r(v38, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v62 = and_r(v8, v61);
		v63 = bic_r(v8, v61);
		v64 = bsl_w(v62, v47, splat64(0u64 as u64));
		v65 = any(&v63);
		if v65 {
			'b6: {
				v67 = add_r(a1, splat(48u32 as u32));
				v70 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v67), 1);
				v72 = v70;
				v73 = (18446744073709551608u64 as u32);
				v74 = and_r(v67, splat(v73 as u32));
				v77 = bsl_r(v63, add_r(v74, mul_r(v72, splat(8u32 as u32))), splat(0u32 as u32));
				v81 = cne_r(and_r(ceq_r(v38, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v82 = and_r(v63, v81);
				v83 = bic_r(v63, v81);
				v84 = any(&v82);
				if v84 {
					v89 = mul64(v35, v43);
					v91 = lo::<1, 2>(shr64(v89, (6u64 as u32) % 64));
					v93 = and_r((lo::<1, 2>(v89)), splat(63u32 as u32));
					v95 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v98 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v95), 1);
					v99 = add_r(v95, splat(8u32 as u32));
					v102 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
					v105 = shrv64(v98, and_r(lo::<1, 2>(cat_w(and_r(v93, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v106 = shl64(v102, (1u64 as u32) % 64);
					v114 = bsl_w(v82, add64(v47, and_r(orr_r(v105, shlv64(v106, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v93), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v57)), splat64(0u64 as u64));
					v117 = v114;
					break 'b6;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v118 = any(&v83);
				if v118 {
					'b14: {
						v123 = cne_r(and_r(ceq_r(v38, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v124 = and_r(v83, v123);
						v125 = bic_r(v83, v123);
						v126 = any(&v124);
						if v126 {
							'b15: {
								v132 = add_r(a1, splat(32u32 as u32));
								v135 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v132), 1);
								v136 = add_r(a1, splat(40u32 as u32));
								v139 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v136), 1);
								v140 = bsl_w(v124, v139, splat64(0u64 as u64));
								v143 = sar64(v135, ((16i64 as i64) as u32) % 64);
								v144 = and_r(v135, splat64(65535u64 as u64));
								v145 = mul64(v35, v143);
								v149 = bsl_w(v124, add64(v145, shr64(mul64(v35, v144), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v151 = and_r(eq64(v43, splat64(0u64 as u64)), splat(1));
								v153 = bsl_w(v124, mul64(v35, v43), splat64(0u64 as u64));
								v155 = cne_r(v151, splat((0i64 as i32) as u32));
								v156 = bic_r(v124, v155);
								v157 = any(&v156);
								if v157 {
									v164 = lo::<1, 2>(shr64(v153, (6u64 as u32) % 64));
									v166 = and_r((lo::<1, 2>(v153)), splat(63u32 as u32));
									v168 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v171 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v168), 1);
									v172 = add_r(v168, splat(8u32 as u32));
									v175 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v172), 1);
									v178 = shrv64(v171, and_r(lo::<1, 2>(cat_w(and_r(v166, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
									v179 = shl64(v175, (1u64 as u32) % 64);
									v186 = bsl_w(v156, and_r(orr_r(v178, shlv64(v179, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v166), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v57), splat64(0u64 as u64));
									v189 = v186;
									break 'b15;
								} else {
									v189 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v193 = bsl_w(v124, add64(add64(add64(v47, v149), v140), v189), splat64(0u64 as u64));
							v160 = v193;
							break 'b14;
						} else {
							v160 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v161 = any(&v125);
						if v161 {
							'b23: {
								v198 = cne_r(and_r(ceq_r(v38, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v199 = and_r(v125, v198);
								v200 = bic_r(v125, v198);
								v201 = any(&v199);
								if v201 {
									'b25: {
										v207 = add_r(a1, splat(12u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v207), 1);
										v212 = bsl_w(v199, cat_w(v210, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
										v217 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v212)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v221 = cne_r(and_r(ge64(v212, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v222 = bic_r(v199, v221);
										v224 = bsl_w(v199, bsl_w(v222, v217, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v225 = add_r(a1, splat(16u32 as u32));
										v228 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v225), 1);
										v229 = cat_w(v228, R([vdupq_n_u32(0); 1]));
										v230 = add_r(a1, splat(56u32 as u32));
										v233 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v230), 1);
										v235 = v233;
										v236 = and_r(v230, splat(v73 as u32));
										v239 = bsl_r(v199, add_r(v236, mul_r(v235, splat(8u32 as u32))), splat(0u32 as u32));
										v240 = bsl_w(v199, v229, splat64(0u64 as u64));
										if v201 {
											(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v199, v240, splat64(0u64 as u64), splat64(0u64 as u64), splat(v13 as u32), splat64(v14 as u64), splat64(v14 as u64), splat64(0u64 as u64), v21);
											'l24: loop {
												'b35: {
													v256 = bsl_w(v246, sub64(v247, v248), v249);
													v260 = cne_r(and_r(lt64(splat64(1u64 as u64), v256), splat(1)), splat((0i64 as i32) as u32));
													v261 = and_r(v246, v260);
													v262 = bic_r(v246, v260);
													v263 = any(&v261);
													if v263 {
														v270 = add64(v248, shr64(v256, (1u64 as u32) % 64));
														v271 = mul64(v270, v212);
														v273 = lo::<1, 2>(shr64(v271, (6u64 as u32) % 64));
														v275 = and_r((lo::<1, 2>(v271)), splat(63u32 as u32));
														v277 = bsl_r(v261, R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v250);
														v278 = add_r(v239, v277);
														v281 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v278), 1);
														v282 = add_r(v278, splat(8u32 as u32));
														v285 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v282), 1);
														v288 = shrv64(v281, and_r(lo::<1, 2>(cat_w(and_r(v275, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
														v289 = shl64(v285, (1u64 as u32) % 64);
														v299 = cne_r(and_r(ge64(v35, and_r(orr_r(v288, shlv64(v289, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v275), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v224)), splat(1)), splat((0i64 as i32) as u32));
														v300 = and_r(v261, v299);
														v301 = bic_r(v261, v299);
														v303 = bsl_w(v301, v248, bsl_w(v300, v270, v251));
														v305 = bsl_w(v301, v270, bsl_w(v300, v247, v252));
														v306 = bsl_w(v261, v303, v248);
														v307 = bsl_w(v261, v305, v247);
														(v310, v311, v312, v313, v314) = (v306, v307, v277, v303, v305);
														break 'b35;
													} else {
														(v310, v311, v312, v313, v314) = (v248, v247, v250, v251, v252);
														break 'b35;
													}
												}
												v315 = bsl_w(v262, v310, v253);
												v316 = orr_r(v254, v262);
												v317 = bic_r(v246, v316);
												v318 = any(&v317);
												if v318 {
													(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v317, v311, v310, v256, v312, v313, v314, v315, v316);
													continue 'l24;
												} else {
													v265 = v315;
													break 'b25;
												}
											}
										} else {
											v265 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v201 {
										v322 = mul64(v265, v43);
										v324 = lo::<1, 2>(shr64(v322, (6u64 as u32) % 64));
										v326 = and_r((lo::<1, 2>(v322)), splat(63u32 as u32));
										v328 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v331 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v328), 1);
										v332 = add_r(v328, splat(8u32 as u32));
										v335 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v332), 1);
										v338 = shrv64(v331, and_r(lo::<1, 2>(cat_w(and_r(v326, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v339 = shl64(v335, (1u64 as u32) % 64);
										v347 = bsl_w(v199, add64(v47, and_r(orr_r(v338, shlv64(v339, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v326), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v57)), splat64(0u64 as u64));
										v243 = v347;
										break 'b23;
									} else {
										v243 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v243 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v244 = any(&v200);
								if v244 {
									'b36: {
										v353 = cne_r(and_r(ceq_r(v38, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v354 = and_r(v200, v353);
										v355 = bic_r(v200, v353);
										v356 = any(&v354);
										if v356 {
											v362 = add_r(a1, splat(12u32 as u32));
											v365 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v362), 1);
											v366 = cat_w(v365, R([vdupq_n_u32(0); 1]));
											v370 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v365, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v374 = cne_r(and_r(ge64(v366, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v375 = bic_r(v354, v374);
											v376 = bsl_w(v375, v370, splat64(18446744073709551615u64 as u64));
											v377 = mul64(v35, v366);
											v379 = lo::<1, 2>(shr64(v377, (6u64 as u32) % 64));
											v381 = and_r((lo::<1, 2>(v377)), splat(63u32 as u32));
											v383 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v379.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v386 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v383), 1);
											v387 = add_r(v383, splat(8u32 as u32));
											v390 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v387), 1);
											v393 = shrv64(v386, and_r(lo::<1, 2>(cat_w(and_r(v381, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v394 = shl64(v390, (1u64 as u32) % 64);
											v400 = and_r(orr_r(v393, shlv64(v394, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v381), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v376);
											v401 = add_r(a1, splat(56u32 as u32));
											v404 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v401), 1);
											v406 = v404;
											v407 = and_r(v401, splat(v73 as u32));
											v409 = add_r(v407, mul_r(v406, splat(8u32 as u32)));
											v410 = mul64(v400, v43);
											v412 = lo::<1, 2>(shr64(v410, (6u64 as u32) % 64));
											v414 = and_r((lo::<1, 2>(v410)), splat(63u32 as u32));
											v416 = add_r(v409, R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v419 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v416), 1);
											v420 = add_r(v416, splat(8u32 as u32));
											v423 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v420), 1);
											v426 = shrv64(v419, and_r(lo::<1, 2>(cat_w(and_r(v414, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v427 = shl64(v423, (1u64 as u32) % 64);
											v435 = bsl_w(v354, add64(v47, and_r(orr_r(v426, shlv64(v427, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v414), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v57)), splat64(0u64 as u64));
											v438 = v435;
											break 'b36;
										} else {
											v438 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v439 = any(&v355);
										if v439 {
											v441 = add_r(a1, splat(12u32 as u32));
											v444 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v441), 1);
											v445 = cat_w(v444, R([vdupq_n_u32(0); 1]));
											v449 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v444, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v453 = cne_r(and_r(ge64(v445, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v454 = bic_r(v355, v453);
											v455 = bsl_w(v454, v449, splat64(18446744073709551615u64 as u64));
											v456 = add_r(a1, splat(16u32 as u32));
											v459 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v456), 1);
											v460 = cat_w(v459, R([vdupq_n_u32(0); 1]));
											v461 = add_r(a1, splat(56u32 as u32));
											v464 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v461), 1);
											v466 = v464;
											v467 = and_r(v461, splat(v73 as u32));
											v469 = add_r(v467, mul_r(v466, splat(8u32 as u32)));
											v474 = shl64(add64(shr64(add64(mul64(v460, v43), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v475 = shr64(v35, (7u64 as u32) % 64);
											v476 = mul64(v475, v43);
											v478 = lo::<1, 2>(shr64(v476, (6u64 as u32) % 64));
											v480 = and_r((lo::<1, 2>(v476)), splat(63u32 as u32));
											v482 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v478.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v485 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v482), 1);
											v486 = add_r(v482, splat(8u32 as u32));
											v489 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v486), 1);
											v492 = shrv64(v485, and_r(lo::<1, 2>(cat_w(and_r(v480, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v493 = shl64(v489, (1u64 as u32) % 64);
											v499 = and_r(orr_r(v492, shlv64(v493, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v480), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v57);
											v501 = add64(v474, mul64(v475, v445));
											v503 = lo::<1, 2>(shr64(v501, (6u64 as u32) % 64));
											v505 = and_r((lo::<1, 2>(v501)), splat(63u32 as u32));
											v507 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v503.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v510 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v507), 1);
											v511 = add_r(v507, splat(8u32 as u32));
											v514 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v511), 1);
											v517 = shrv64(v510, and_r(lo::<1, 2>(cat_w(and_r(v505, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v518 = shl64(v514, (1u64 as u32) % 64);
											v524 = and_r(orr_r(v517, shlv64(v518, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v505), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v455);
											v525 = and_r(v524, splat64(127u64 as u64));
											v526 = shr64(v524, (7u64 as u32) % 64);
											v529 = add64(v526, mul64(and_r(v35, splat64(127u64 as u64)), v525));
											v534 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v525)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v538 = cne_r(and_r(ge64(v525, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v539 = bic_r(v355, v538);
											v540 = bsl_w(v539, v534, splat64(18446744073709551615u64 as u64));
											v542 = lo::<1, 2>(shr64(v529, (6u64 as u32) % 64));
											v544 = and_r((lo::<1, 2>(v529)), splat(63u32 as u32));
											v546 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v542.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v549 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v546), 1);
											v550 = add_r(v546, splat(8u32 as u32));
											v553 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v550), 1);
											v556 = shrv64(v549, and_r(lo::<1, 2>(cat_w(and_r(v544, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v557 = shl64(v553, (1u64 as u32) % 64);
											v563 = and_r(orr_r(v556, shlv64(v557, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v544), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v540);
											v566 = bsl_w(v355, add64(add64(v47, v499), v563), v438);
											v569 = v566;
											break 'b41;
										} else {
											v569 = v438;
											break 'b41;
										}
									}
									v570 = bsl_w(v200, v569, v243);
									v359 = v570;
									break 'b34;
								} else {
									v359 = v243;
									break 'b34;
								}
							}
							v360 = bsl_w(v125, v359, v160);
							v204 = v360;
							break 'b20;
						} else {
							v204 = v160;
							break 'b20;
						}
					}
					v205 = bsl_w(v83, v204, v117);
					v129 = v205;
					break 'b11;
				} else {
					v129 = v117;
					break 'b11;
				}
			}
			v130 = bsl_w(v63, v129, v64);
			v87 = v130;
			break 'b5;
		} else {
			v87 = v64;
			break 'b5;
		}
	}
	return v87;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i090d7bed47581029(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i091d945ca3701af2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v153: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v221: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
		v27 = add64(shrv64(v23, and_r(lo::<1, 2>(v25), splat(63))), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v25), splat(63))));
		v37 = add_r(a2, v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09205a4f954f2515(cx: Cx) {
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
	i225e7d6e3fa66124(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094673336ca66006(cx: Cx) {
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
	i7f73d8c745c9ded9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i097c12bff25c9a60(cx: Cx) {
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
	ic6292ef0ecb82e9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i098f00c767462d3d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09b12fcc914a4d7b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 352);
	cpy(at((cx.fp as u64 + 5888), iota(0), 352), [(a0 as u64); 8], &v3, 176);
	v11 = fla(cx.fp as u64 + 6192, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6196, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6200, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6188, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6204, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6208, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6212, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6216, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6220, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6224, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6064, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6184, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6152, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6160, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6168, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6176, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 17408, 352);
	cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 5888), &v3, 352);
	return ;
}


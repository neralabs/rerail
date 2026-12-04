//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0313c3e878ab2da9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic43da8d5ba5c8acd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03152cf326a982eb(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: u32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	'b4: {
		v1 = k;
		v4 = 0u32;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v19);
				if v24 {
					v27 = lda_u32(add64(a0, splat64(24u64 as u64)), v19);
					v29 = clt_r(v20, v27);
					v30 = and_r(v19, v29);
					v31 = any(&v30);
					if v31 {
						v38 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v20, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v30);
						v39 = bsl_r(v30, v38, v21);
						v41 = ceq_r(v39, splat(16u32 as u32));
						v42 = and_r(v30, v41);
						v43 = bic_r(v30, v41);
						v45 = bsl_r(v43, splat(0u32 as u32), bsl_r(v42, splat(1u32 as u32), v22));
						v47 = bsl_r(v30, add_r(v23, v45), v23);
						if v31 {
							v51 = bsl_r(v30, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21, v22, v23) = (v30, v51, v39, v45, v47);
							continue 'l3;
						} else {
							v17 = v47;
							break 'b4;
						}
					} else {
						v17 = v23;
						break 'b4;
					}
				} else {
					v17 = v23;
					break 'b4;
				}
			}
		} else {
			v15 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v17 = splat(v15 as u32);
			break 'b4;
		}
	}
	return v17;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0319d6521ebcba9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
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
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v229: u64;
	let mut v234: R<1>;
	let mut v236: u32;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v313: bool;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v460: u32;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v372: R<1>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v380: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v493: u32;
	let mut v494: u64;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v505: R<1>;
	let mut v511: R<1>;
	let mut v517: R<1>;
	let mut v523: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v553: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v382: R<1>;
	let mut v384: u32;
	let mut v386: R<2>;
	let mut v391: R<2>;
	let mut v392: i32;
	let mut v396: R<1>;
	let mut v421: bool;
	let mut v417: R<1>;
	let mut v558: R<1>;
	let mut v560: R<2>;
	let mut v565: R<1>;
	let mut v571: R<1>;
	let mut v588: R<1>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v412: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v576: u32;
	let mut v577: u64;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v598: bool;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v423: R<1>;
	let mut v426: R<2>;
	let mut v586: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v449: R<1>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v617: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v632: R<1>;
	let mut v634: R<2>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v646: u32;
	let mut v647: u64;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v664: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v668: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64 + 7936);
	v78 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64 + 49664);
	{ let f = [(v80 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
	{ let f = [(v78 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	v83 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v13, v122);
		v124 = bic_r(v13, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
				v176 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b17: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), v199, splat(v172 as u32));
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = fla(cx.fp as u64 + 23552, 48);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = fla(cx.fp as u64 + 25088, 48);
						v215 = splat(if ((v209 == v209)) { u32::MAX } else { 0 });
						v216 = bic_r(v188, v215);
						v218 = splat(if ((v212 == v212)) { u32::MAX } else { 0 });
						v219 = bic_r(v188, v218);
						v220 = orr_r(v216, v219);
						v221 = any(&v220);
						if v221 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, splat64(v209 as u64), splat64(v212 as u64), 5u32, v174, 2u32);
							v225 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v188, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
							v229 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v229 as u64); 16], &v188, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v188, 48);
						v234 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v236 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v239 = add_r(add_r(splat(v236 as u32), mul_r(splat(128u32 as u32), v234)), splat(8u32 as u32));
						v242 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v239), 1);
						v243 = cne_r(v242, splat(0u32 as u32));
						v244 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
						v246 = cne_r(v244, splat(4294967295u32 as u32));
						v247 = and_r(v188, v246);
						v248 = any(&v247);
						if v248 {
							v250 = i3a178b56b592577d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v247, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v172, v174);
							v252 = ceq_r(v250, splat(4294967295u32 as u32));
							v253 = and_r(v247, v252);
							v254 = orr_r(v187, v253);
							v255 = bic_r(v247, v254);
							v256 = any(&v255);
							if v256 {
								'b28: {
									v263 = mul_r(splat(4u32 as u32), v250);
									v266 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(2u32 as u32))));
									v269 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v266), 1);
									v270 = cat_w(v269, R([vdupq_n_u32(0); 1]));
									v273 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(1u32 as u32))));
									v276 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v273), 1);
									v279 = add64(v270, sx64(v276));
									v280 = cne_r(v201, splat(268435455u32 as u32));
									v283 = and_r(v280, cne_r(v201, splat(268435454u32 as u32)));
									v284 = and_r(v255, v283);
									v285 = any(&v284);
									if v285 {
										v288 = add_r(splat(5u32 as u32), v176);
										v292 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v284, v288), 4);
										v293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v284, v77, v292);
										(v311, v312) = (v284, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v313 = any(&v311);
												if v313 {
													v321 = clt_r(v312, v205);
													v322 = and_r(v311, v321);
													v323 = any(&v322);
													if v323 {
														v326 = (words1(v312)[first(&v322)] as u32);
														v327 = i7c022afbaeca7d73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v322, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v326);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v322, v293, v201, v312, v327);
														v329 = bic_r(v322, v254);
														v330 = any(&v329);
														if v330 {
															v334 = bsl_r(v329, add_r(v312, splat(1u32 as u32)), v312);
															(v311, v312) = (v329, v334);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v315 = bic_r(v284, v254);
												v316 = v243;
												v317 = and_r(v315, v316);
												v318 = any(&v317);
												if v318 {
													v337 = i99fd44b19c222c4b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v317, splat64(v77 as u64), splat64(v138 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v317, v293, v201, v205, v337);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v342 = eq64(v270, splat64((0i64 as i64) as u64));
											v343 = bic_r(v315, v342);
											v345 = bsl_r(v343, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v347 = lda_u64(add64(v293, splat64(600u64 as u64)), v315);
											v352 = add64(v293, add64(v347, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v353 = v345;
											sta_u32(v352, v315, v353);
											ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v315, v293, v201, v353);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(3u32 as u32))));
								v301 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v298), 1);
								v302 = eq64(v270, v279);
								v305 = orr_r(v302, ceq_r(v301, splat(268435455u32 as u32)));
								v306 = and_r(v255, v305);
								v307 = orr_r(v254, v306);
								v308 = bic_r(v255, v307);
								v309 = any(&v308);
								if v309 {
									'b48: {
										v357 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
										v358 = add_r(splat(5u32 as u32), v357);
										v362 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v308, v358), 4);
										v363 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v77, v362);
										v365 = lt64s(splat64((0i64 as i64) as u64), v270);
										v366 = and_r(v308, v365);
										v367 = any(&v366);
										if v367 {
											(v378, v379) = (v366, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v380 = any(&v378);
													if v380 {
														v399 = clt_r(v379, v205);
														v400 = and_r(v378, v399);
														v401 = any(&v400);
														if v401 {
															v404 = (words1(v379)[first(&v400)] as u32);
															v405 = i7c022afbaeca7d73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v404);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, v363, v301, v379, v405);
															v407 = bic_r(v400, v307);
															v408 = any(&v407);
															if v408 {
																v412 = bsl_r(v407, add_r(v379, splat(1u32 as u32)), v379);
																(v378, v379) = (v407, v412);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v382 = bic_r(v366, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v382, v363, v301, v205, v270);
												v384 = ((-1i64 as i32) as u32);
												v386 = lda_u64(add64(v363, splat64(600u64 as u64)), v382);
												v391 = add64(v363, add64(v386, cat_w(mul_r(splat(4u32 as u32), v301), R([vdupq_n_u32(0); 1]))));
												v392 = (v384 as i32);
												sta_u32(v391, v382, splat(v392 as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v382, v363, v301, splat(v392 as u32));
												v396 = bsl_r(v382, add_r(v301, splat(1u32 as u32)), v301);
												v372 = v396;
												break 'b48;
											}
										} else {
											v372 = v301;
											break 'b48;
										}
									}
									'b63: {
										v374 = lt64s(splat64((0i64 as i64) as u64), v279);
										v375 = and_r(v308, v374);
										v376 = any(&v375);
										if v376 {
											(v419, v420) = (v375, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v421 = any(&v419);
													if v421 {
														v436 = clt_r(v420, v205);
														v437 = and_r(v419, v436);
														v438 = any(&v437);
														if v438 {
															v441 = (words1(v420)[first(&v437)] as u32);
															v442 = i7c022afbaeca7d73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v437, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v441);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v437, v363, v372, v420, v442);
															v444 = bic_r(v437, v307);
															v445 = any(&v444);
															if v445 {
																v449 = bsl_r(v444, add_r(v420, splat(1u32 as u32)), v420);
																(v419, v420) = (v444, v449);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v423 = bic_r(v375, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v363, v372, v205, v279);
												v426 = lda_u64(add64(v363, splat64(600u64 as u64)), v423);
												sta_u32(add64(v363, add64(v426, cat_w(mul_r(splat(4u32 as u32), v372), R([vdupq_n_u32(0); 1])))), v423, splat((1i64 as i32) as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v423, v363, v372, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v417 = orr_r(v307, v308);
									v259 = v417;
									break 'b22;
								} else {
									v259 = v307;
									break 'b22;
								}
							} else {
								v259 = v254;
								break 'b22;
							}
						} else {
							v259 = v187;
							break 'b22;
						}
					}
					v260 = bic_r(v188, v259);
					v261 = any(&v260);
					if v261 {
						v453 = ceq_r(v201, splat(268435455u32 as u32));
						v454 = and_r(v260, v453);
						v455 = orr_r(v259, v454);
						v456 = bic_r(v260, v455);
						v457 = any(&v456);
						if v457 {
							'b42: {
								v460 = (((v154 as u64)) as *const u32).read_unaligned();
								v464 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v460 as u32), v105), splat(2u32 as u32))));
								v467 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v456, v464), 1);
								v469 = v467;
								v470 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
								v471 = ifcf59df3e3b42896(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v200, v470, v172, v174);
								v472 = v243;
								v473 = and_r(v456, v472);
								v474 = fla(cx.fp as u64 + 23584, 48);
								v475 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v477 = and_r(v243, cne_r(v475, splat(0u32 as u32)));
								v478 = v477;
								v479 = and_r(v456, v478);
								v480 = any(&v479);
								if v480 {
									v483 = fla(cx.fp as u64 + 27648, 128);
									v484 = i1cfd4581a0453598(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v479, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v483);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v487 = v469;
								v489 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v487.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v490 = and_r(v456, v489);
								v491 = any(&v490);
								if v491 {
									'b64: {
										v493 = (((v207 as u64)) as *const u32).read_unaligned();
										v494 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v490, v77, v493);
										v495 = i3d814953025d3200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v490, splat64(v77 as u64), splat64(v147 as u64), splat64(v153 as u64), v471, v205, v175);
										v496 = mul_r(splat(8u32 as u32), v201);
										v499 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(0u32 as u32))));
										{ let i = words1(v499); stj_u32(v490, v175, |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v505 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(1u32 as u32))));
										{ let i = words1(v505); stj_u32(v490, v495, |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v511 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(2u32 as u32))));
										{ let i = words1(v511); stj_u32(v490, splat(0u32 as u32), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v517 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(3u32 as u32))));
										{ let i = words1(v517); stj_u32(v490, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v523 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(4u32 as u32))));
										v525 = add64(splat64(v494 as u64), cat_w(v523, R([vdupq_n_u32(0); 1])));
										v526 = and_r(v490, v478);
										v527 = bic_r(v490, v478);
										v528 = any(&v526);
										if v528 {
											v535 = mul_r(splat(8u32 as u32), v175);
											v538 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v535, splat(2u32 as u32))));
											v541 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v526, v538), 1);
											v544 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v535, splat(1u32 as u32))));
											v547 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v526, v544), 1);
											v549 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, v77, v541, v495, sub_r(v547, splat(1u32 as u32)));
											v550 = lo::<1, 2>(v549);
											v553 = v550;
											break 'b64;
										} else {
											v553 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words1(v523); stj_u32(v490, bsl_r(v527, splat(0u32 as u32), v553), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v558 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(5u32 as u32))));
										v560 = add64(splat64(v494 as u64), cat_w(v558, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v558); stj_u32(v490, bsl_r(v527, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v565 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(6u32 as u32))));
										{ let i = words1(v565); stj_u32(v490, splat(0u32 as u32), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v571 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(7u32 as u32))));
										{ let i = words1(v571); stj_u32(v490, splat(0u32 as u32), |j| ((0u64.wrapping_add((v494 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v528 {
											v576 = (((v210 as u64)) as *const u32).read_unaligned();
											v577 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, v77, v576);
											v578 = fla(cx.fp as u64 + 27648, 128);
											v580 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i08c3453aeb68ecba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v577 as u64), v176, v578, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v580, add_r(v201, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v586 = orr_r(v455, v490);
									v531 = v586;
									break 'b58;
								} else {
									v531 = v455;
									break 'b58;
								}
							}
							v532 = bic_r(v456, v531);
							v533 = any(&v532);
							if v533 {
								v588 = add_r(splat(5u32 as u32), v176);
								v592 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v532, v588), 4);
								v593 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v532, v77, v592);
								(v596, v597) = (v532, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v598 = any(&v596);
										if v598 {
											v604 = clt_r(v597, v205);
											v605 = and_r(v596, v604);
											v606 = any(&v605);
											if v606 {
												v609 = (words1(v597)[first(&v605)] as u32);
												v610 = i7c022afbaeca7d73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v609);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, v593, v201, v597, v610);
												v612 = bic_r(v605, v531);
												v613 = any(&v612);
												if v613 {
													v617 = bsl_r(v612, add_r(v597, splat(1u32 as u32)), v597);
													(v596, v597) = (v612, v617);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v600 = and_r(v532, v472);
										v601 = any(&v600);
										if v601 {
											v623 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v471), splat(2u32 as u32))));
											v626 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v600, v623), 1);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v600, v593, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v626), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v632 = v487;
										v634 = lda_u64(add64(v593, splat64(600u64 as u64)), v532);
										v639 = add64(v593, add64(v634, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v640 = v632;
										sta_u32(v639, v532, v640);
										ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v532, v593, v201, v640);
										v643 = and_r(v532, v478);
										v644 = any(&v643);
										if v644 {
											v646 = (((v210 as u64)) as *const u32).read_unaligned();
											v647 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, v77, v646);
											v648 = fla(cx.fp as u64 + 27648, 128);
											v649 = i3d814953025d3200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, splat64(v77 as u64), splat64(v147 as u64), splat64(v153 as u64), v471, v205, v175);
											v650 = cne_r(v649, splat(4294967295u32 as u32));
											v651 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i08c3453aeb68ecba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v647 as u64), v176, v648, v205, v650, orr_r(v651, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v659 = and_r(v477, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v487.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v660 = and_r(v532, v659);
									v661 = any(&v660);
									if v661 {
										v663 = (((v210 as u64)) as *const u32).read_unaligned();
										v664 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v660, v77, v663);
										v665 = (((v207 as u64)) as *const u32).read_unaligned();
										v666 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v660, v77, v665);
										v668 = (((v666.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v660, splat64(v664 as u64), splat(v668 as u32), v176, v593, v201);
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
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03329aa79067c3ab(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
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
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_page_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03434eea15c775fb(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words1(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i037c3a3653750ced(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v26: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 6656, 368);
	v10 = fla(cx.fp as u64 + 18432, 368);
	i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v12 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v0, 368);
	v15 = fla(cx.fp as u64 + 6960, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6832, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6956, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v22, v23) = (v0, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v22);
			if v24 {
				v30 = clt_r(v23, a4);
				v31 = and_r(v22, v30);
				v32 = any(&v31);
				if v32 {
					v35 = fla(cx.fp as u64 + 6936, 368);
					v36 = cat_w(v23, R([vdupq_n_u32(0); 1]));
					v39 = shlv64(v36, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v23), R([vdupq_n_u32(0); 1]))), splat(63)));
					v40 = ld_u64(((cx.fp as u64 + 6936)) as *const u8, iota(0), 368);
					{ let i = words1(iota(0)); stj_u64(v31, orr_r(v40, v39), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v32 {
						v46 = bsl_r(v31, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23) = (v31, v46);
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
		v26 = fla(cx.fp as u64 + 30720, 368);
		cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6656), iota(0), 368), &v0, 368);
		return ;
	}
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i039dcbe8a69a0774(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v84: R<1>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v38 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 1]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = iab00a10a1686e5d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03b7c0c20a66f2ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v211: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v24 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v28 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v42 = iff1e69bf2a23fd5f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v43 = fla(cx.fp as u64 + 11264, 4);
		v44 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, splat64(a0 as u64), splat64(a1 as u64), a2, splat64(a3 as u64), v43);
		v45 = v26.wrapping_add(1448u32);
		v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a2));
		v50 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v47), 1);
		v51 = ceq_r(v50, v44);
		v52 = v26.wrapping_add(936u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(8u32 as u32), a2));
		v57 = ld_u64((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v54), 1);
		v58 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v59 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
		v60 = v59;
		v61 = and_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = iac1d5f8e7548a315(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, a0, a1, a2);
			v66 = (((v27.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v69 = bsl_r(v61, eq64(v64, splat64(((v66 as i64)) as u64)), v59);
			v72 = v69;
			break 'b3;
		} else {
			v72 = v59;
			break 'b3;
		}
	}
	'b6: {
		v73 = v72;
		v74 = and_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			{ let i = words1(iota(0)); stj_u32(v74, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v78 = v51;
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v78);
			v82 = lt64(v57, splat64(65536u64 as u64));
			v83 = bic_r(v79, v82);
			{ let i = words1(iota(0)); stj_u64(v74, bsl_w(v80, splat64(65536u64 as u64), bsl_w(v83, splat64(65536u64 as u64), v57)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v74, orr_r(bsl_r(v80, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v74, v90, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v74, 48);
			v96 = v74;
			break 'b6;
		} else {
			v96 = v15;
			break 'b6;
		}
	}
	v97 = bic_r(v3, v96);
	v98 = any(&v97);
	if v98 {
		'b11: {
			v100 = fla(cx.fp as u64 + 12544, 4);
			v101 = fla(cx.fp as u64 + 12800, 4);
			v102 = i28df8bc5e952ae6b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, splat64(a0 as u64), splat64(a1 as u64), a2, v100, v101);
			v103 = ceq_r(v102, splat(4294967295u32 as u32));
			v104 = v103;
			v105 = and_r(v97, v104);
			v106 = any(&v105);
			if v106 {
				v109 = i99b264e381d3426b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v110 = iff1e69bf2a23fd5f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v111 = i64bb8c7be52631c8(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, v27, v109, v110);
				v113 = bsl_r(v105, cne_r(v111, splat(4294967295u32 as u32)), v103);
				v116 = v113;
				break 'b11;
			} else {
				v116 = v103;
				break 'b11;
			}
		}
		v117 = v116;
		v118 = and_r(v97, v117);
		v119 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v118, 48);
		v121 = orr_r(v96, v118);
		v122 = bic_r(v97, v121);
		v123 = any(&v122);
		if v123 {
			'b18: {
				v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v127 = cne_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v122, v127);
				v129 = bic_r(v122, v127);
				v130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(16 * r))));
				v132 = bsl_r(v129, v131, v130);
				v133 = fla(cx.fp as u64 + 11520, 4);
				v134 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, v42, v44, v133);
				{ let i = words1(iota(0)); stj_u32(v122, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v136 = i8cf4da28125db7eb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, v132, 0u64, 0u32);
				{ let i = words1(iota(0)); stj_u64(v122, v136, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
				v140 = iddd7d00387393eae(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, splat64(a0 as u64), v132, v134, v138, add64(v28, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v122, v140, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v142 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, a1, a2);
				v144 = ceq_r(v142, R([vdupq_n_u32(0); 1]));
				v145 = and_r(v122, v144);
				v146 = any(&v145);
				if v146 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v145, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v145, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v151 = v51;
						v152 = and_r(v145, v151);
						v153 = any(&v152);
						if v153 {
							v161 = lt64(v57, splat64(65536u64 as u64));
							v162 = bic_r(v152, v161);
							{ let i = words1(iota(0)); stj_u64(v152, bsl_w(v162, splat64(65536u64 as u64), v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v152, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v168 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v145, orr_r(v168, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v171 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v145, v171, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v145, 48);
					v174 = orr_r(v121, v145);
					v156 = v174;
					break 'b18;
				} else {
					v156 = v121;
					break 'b18;
				}
			}
			v157 = bic_r(v122, v156);
			v158 = any(&v157);
			if v158 {
				'b26: {
					v176 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v177 = fla(cx.fp as u64 + 13568, 4);
					v178 = iea60d50c6c26b7b9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v157, splat64(a0 as u64), splat64(a1 as u64), a2, v132, v44, v176, v177);
					v179 = v51;
					v180 = bic_r(v157, v179);
					{ let i = words1(iota(0)); stj_u64(v157, bsl_w(v180, v178, v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v157, bsl_r(v180, v183, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v188 = cne_r(v186, splat(0u32 as u32));
					v189 = and_r(v157, v188);
					v190 = any(&v189);
					if v190 {
						'b27: {
							v193 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v195 = lt64(splat64(65536u64 as u64), v193);
							v196 = and_r(v189, v195);
							v197 = any(&v196);
							if v197 {
								{ let i = words1(iota(0)); stj_u64(v196, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v211 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v189, orr_r(v211, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v200 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v157, v200, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = bic_r(v157, v204);
					v206 = any(&v205);
					if v206 {
						v215 = ie4f682ed5454d3e4(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v205, a0, a1, a2, a3, v178);
						v216 = bsl_w(v205, v215, splat64(18446744073709551615u64 as u64));
						v219 = v216;
						break 'b30;
					} else {
						v219 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v221 = ne64(v219, splat64(18446744073709551615u64 as u64));
					v222 = and_r(v157, v221);
					v223 = any(&v222);
					if v223 {
						{ let i = words1(iota(0)); stj_u64(v222, v219, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v157, 48);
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

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03e5d29891c2f645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v73: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v67: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v106: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v99: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v150: R<1>;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v169: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v175: bool;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v177: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v15 = false;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v32 = v31.wrapping_sub(1u32);
	v34 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), a2));
	v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v3, v34), 1);
	v38 = add_r(a2, splat(1u32 as u32));
	v39 = i1e92d830a1115c11(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v20, v32);
	(v41, v42) = (v3, a2);
	'l1: loop {
		'b6: {
			v43 = any(&v41);
			if v43 {
				'b7: {
					v45 = cgt_r(v42, splat(0u32 as u32));
					v46 = v45;
					v47 = and_r(v41, v46);
					v48 = any(&v47);
					if v48 {
						v53 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), sub_r(v42, splat(1u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v53), 1);
						v57 = ia4246deb846629c4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v47, a0, v39, v32, v56, v37);
						v58 = bsl_r(v47, v57, v45);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v45;
						break 'b7;
					}
				}
				v62 = v61;
				v63 = and_r(v41, v62);
				v64 = any(&v63);
				if v64 {
					v67 = bsl_r(v63, sub_r(v42, splat(1u32 as u32)), v42);
					(v41, v42) = (v63, v67);
					continue 'l1;
				} else {
					(v70, v71, v72) = (v3, v38, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v70, v71, v72) = (v3, v38, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v73 = any(&v70);
				if v73 {
					'b15: {
						v76 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v77 = bsl_r(v70, splat(v76 as u32), v72);
						v78 = clt_r(v71, v77);
						v79 = v78;
						v80 = and_r(v70, v79);
						v81 = any(&v80);
						if v81 {
							v85 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v71));
							v88 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v80, v85), 1);
							v89 = ia4246deb846629c4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v80, a0, v39, v32, v88, v37);
							v90 = bsl_r(v80, v89, v78);
							v93 = v90;
							break 'b15;
						} else {
							v93 = v78;
							break 'b15;
						}
					}
					v94 = v93;
					v95 = and_r(v70, v94);
					v96 = any(&v95);
					if v96 {
						v99 = bsl_r(v95, add_r(v71, splat(1u32 as u32)), v71);
						(v70, v71, v72) = (v95, v99, v77);
						continue 'l6;
					} else {
						(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v106 = any(&v102);
					if v106 {
						v114 = clt_r(v103, v71);
						v115 = and_r(v102, v114);
						v116 = any(&v115);
						if v116 {
							v119 = cne_r(v103, a2);
							v120 = v119;
							v121 = and_r(v115, v120);
							v123 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v103));
							v126 = ld_u32(base_on(&v121, 0u64.wrapping_add((v21 as u64))), ix_on(v121, v123), 1);
							v129 = and_r(v119, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v115, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v104);
							v132 = orr_r(v105, v130);
							v133 = bic_r(v115, v132);
							v134 = any(&v133);
							if v134 {
								v138 = bsl_r(v133, add_r(v103, splat(1u32 as u32)), v103);
								(v102, v103, v104, v105) = (v133, v138, v131, v132);
								continue 'l14;
							} else {
								(v108, v109) = (v132, v131);
								break 'b22;
							}
						} else {
							(v108, v109) = (v105, v104);
							break 'b22;
						}
					} else {
						(v108, v109) = (v105, v104);
						break 'b22;
					}
				}
				'b28: {
					v110 = bic_r(v3, v108);
					v111 = any(&v110);
					if v111 {
						v141 = fla(cx.fp as u64 + 10496, 368);
						v142 = fla(cx.fp as u64 + 22272, 368);
						iedaf4790446a10c9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v110, a0, v27, v29, v37, v39, v32);
						v144 = fla(cx.fp as u64 + 66560, 368);
						cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v110, 368);
						cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v110, 368);
						v147 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v110, v141);
						(v152, v153, v154, v155) = (v110, v147, v108, v109);
						'l27: loop {
							'b33: {
								v156 = any(&v152);
								if v156 {
									v164 = cne_r(v153, splat(4294967295u32 as u32));
									v165 = and_r(v152, v164);
									v166 = any(&v165);
									if v166 {
										v169 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v165, a0, v27, v153, v32);
										(v172, v173, v174) = (v165, v42, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v175 = any(&v172);
												if v175 {
													v187 = clt_r(v173, v71);
													v190 = and_r(v187, ceq_r(v174, R([vdupq_n_u32(0); 1])));
													v191 = and_r(v172, v190);
													v192 = any(&v191);
													if v192 {
														'b44: {
															v195 = mul_r(splat(4u32 as u32), v173);
															v196 = add_r(splat(v25 as u32), v195);
															v199 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v191, v196), 1);
															v200 = cne_r(v199, splat(1u32 as u32));
															v201 = v200;
															v202 = and_r(v191, v201);
															v203 = any(&v202);
															if v203 {
																v206 = add_r(splat(v23 as u32), v195);
																v209 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v202, v206), 1);
																v210 = i6c4e5403d2e1033f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v202, a0, v209, v32);
																v212 = bsl_r(v202, eq64(v210, v169), v200);
																v215 = v212;
																break 'b44;
															} else {
																v215 = v200;
																break 'b44;
															}
														}
														v216 = bsl_r(v191, v215, v174);
														v217 = bic_r(v191, v154);
														v218 = any(&v217);
														if v218 {
															v221 = bsl_r(v217, add_r(v173, splat(1u32 as u32)), v173);
															(v172, v173, v174) = (v217, v221, v216);
															continue 'l34;
														} else {
															v177 = v216;
															break 'b39;
														}
													} else {
														v177 = v174;
														break 'b39;
													}
												} else {
													v177 = v174;
													break 'b39;
												}
											}
											v178 = bic_r(v165, v154);
											v180 = ceq_r(v177, R([vdupq_n_u32(0); 1]));
											v181 = and_r(v178, v180);
											v182 = bsl_r(v181, splat(if false { u32::MAX } else { 0 }), v155);
											v183 = orr_r(v154, v181);
											v184 = bic_r(v165, v183);
											v185 = any(&v184);
											if v185 {
												v224 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v184, v141);
												v225 = bsl_r(v184, v224, v153);
												(v152, v153, v154, v155) = (v184, v225, v183, v182);
												continue 'l27;
											} else {
												(v158, v159) = (v183, v182);
												break 'b33;
											}
										}
									} else {
										(v158, v159) = (v154, v155);
										break 'b33;
									}
								} else {
									(v158, v159) = (v154, v155);
									break 'b33;
								}
							}
							v160 = bic_r(v110, v158);
							v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v159);
							v150 = v161;
							break 'b28;
						}
					} else {
						v150 = v109;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `ch_reads_from`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i042f65d905acc77c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0455d095f42686bc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: i32) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v173: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v307: u64;
	let mut v309: R<1>;
	let mut v243: R<1>;
	let mut v249: R<1>;
	let mut v247: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: u64;
	let mut v326: R<1>;
	let mut v185: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v276: R<1>;
	let mut v279: u64;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v286: R<1>;
	let mut v289: u64;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = id049b8827b302248(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v123, v124, v125, v126, v127) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v128 = any(&v123);
						if v128 {
							v131 = clt_r(v124, splat(v118 as u32));
							v132 = and_r(v123, v131);
							v133 = any(&v132);
							if v133 {
								'b28: {
									v137 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v124));
									v140 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v132, v137), 1);
									v142 = eq64(v140, splat64(0u64 as u64));
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v143);
									v145 = any(&v144);
									if v145 {
										v148 = v140;
										v149 = add64(splat64(a0 as u64), v148);
										v150 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), a1, v124);
										v158 = bsl_r(v144, and_r((lo::<1, 2>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v144); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, v108)), v144, v164);
										(v180, v181, v182) = (v158, v164, v173);
										break 'b28;
									} else {
										(v180, v181, v182) = (v125, v126, v127);
										break 'b28;
									}
								}
								if v133 {
									v185 = bsl_r(v132, add_r(v124, splat(1u32 as u32)), v124);
									(v123, v124, v125, v126, v127) = (v132, v185, v180, v181, v182);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b22: {
				if ((a2 > (0i64 as i32))) {
					v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v189)) {
						v226 = 0u32;
						'l25: loop {
							'b34: {
								v227 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<1, 2>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<1, 2>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<1, 2>(shr64(v237, (32u64 as u32) % 64));
									v255 = v252;
									break 'b37;
								} else {
									v255 = splat(0u32 as u32);
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words1(v249); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words1(v249); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words1(v255); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words1(v255); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v241 = any(&v18);
							if v241 {
								v299 = v226.wrapping_add(1u32);
								if v241 {
									if ((v299 < v189)) {
										v226 = v299;
										continue 'l25;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				v194 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v196 = a0.wrapping_add(((v194 as u64)));
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v204 = v201;
				v205 = ceq_r(v204, splat((0i64 as i32) as u32));
				v208 = and_r(v205, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v209 = bic_r(v18, v208);
				v210 = bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v211 = cne_r(v204, splat((0i64 as i32) as u32));
				v215 = and_r(v211, ceq_r(add_r(v204, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v216 = bic_r(v18, v215);
				v220 = sub_r(v210, bsl_r(v216, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v222 = cne_r(v220, splat((0i64 as i32) as u32));
				v223 = and_r(v18, v222);
				v224 = any(&v223);
				if v224 {
					v307 = a0.wrapping_add(644u64);
					{ let a = [(v307 as u64); 16]; let xs = words1(v220); let ys = [0; 16]; let b = bits(&v223); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<1, 2>(v313);
			v316 = { let a = [(v314 as u64); 16]; let xs = words1(v315); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `row_blob`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04c55b798dbf496b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: bool;
	let mut v24: u32;
	let mut v22: R<1>;
	v0 = k;
	v12 = 0u32;
	'l1: loop {
		'b6: {
			v13 = fla(cx.fp as u64 + 6912, 32);
			v15 = ((v12 as u64)).wrapping_mul(8u64);
			v16 = add64(v13, splat64(v15 as u64));
			v18 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a2 as u64), a3, splat(a4.wrapping_add(v12) as u32));
			{ let i = words1(iota(0)); stj_u64(v0, v18, |j| (((cx.fp as u64 + 6912).wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v20 = any(&v0);
			if v20 {
				v24 = v12.wrapping_add(1u32);
				if v20 {
					if ((v24 < 4u32)) {
						v12 = v24;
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
		v22 = i0e8b6c8164809bb8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a0 as u64), splat(a1 as u32), v13, splat64(a5 as u64));
		return v22;
	}
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i050f6d3f1ad87c1f(cx: Cx) {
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
	i183cec02bb746e99(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05630e5faa65f91e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i88cb842b4a7a3b0a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = i4e31a338fe3b5415(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0572076b7858c01b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
	v16 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v17 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v12), 1);
	(v19, v20, v21, v22) = (v0, v17, v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v26 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v27 = and_r(v19, v26);
			v28 = orr_r(v21, v27);
			v29 = bic_r(v19, v28);
			v30 = any(&v29);
			if v30 {
				v34 = and_r(v20, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))));
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words1(v20); let ys = words1(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v38 = bsl_r(v29, v37, v22);
				v40 = ceq_r(v38, v20);
				v41 = and_r(v29, v40);
				v42 = orr_r(v28, v41);
				v43 = bic_r(v29, v42);
				v44 = bsl_r(v43, v38, v20);
				(v47, v48, v49) = (v42, v44, v38);
				break 'b4;
			} else {
				(v47, v48, v49) = (v28, v20, v22);
				break 'b4;
			}
		}
		v50 = bic_r(v19, v47);
		v51 = any(&v50);
		if v51 {
			(v19, v20, v21, v22) = (v50, v48, v47, v49);
			continue 'l1;
		} else {
			return ;
		}
	}
}


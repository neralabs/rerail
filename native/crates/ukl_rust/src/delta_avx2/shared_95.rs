//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdab02ed6f644d7d(cx: Cx) {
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
	ib9f17491b6197eb4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdc88bc07f5413ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ica65cee6cb27866e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdc8a43e6631d005(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v179: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v191: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v193: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v194: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v289: bool;
	let mut v227: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v291: R<1>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v336: R<1>;
	let mut v351: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v353: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v421: bool;
	let mut v376: bool;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v454: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v473: R<2>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v481: R<2>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v592: bool;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v506: R<1>;
	let mut v614: u32;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v633: bool;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v652: R<2>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v660: R<2>;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v672: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v677: R<1>;
	let mut v682: bool;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v684: R<2>;
	let mut v711: R<1>;
	let mut v698: R<2>;
	let mut v699: u32;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v685: R<2>;
	let mut v686: u32;
	let mut v687: R<2>;
	let mut v689: R<1>;
	let mut v707: R<1>;
	'b4: {
		v12 = k;
		v15 = 0u32;
		v31 = 0u64;
		v32 = (l64(a0)[first(&v12)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v12, v34);
		v36 = any(&v35);
		if v36 {
			v39 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v12, v39, splat(v15 as u32), splat64(v31 as u64), splat(0u32 as u32), splat64(v31 as u64), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32));
			'l3: loop {
				v63 = any(&v45);
				if v63 {
					v66 = cne_r(v46, splat(4294967295u32 as u32));
					v67 = and_r(v45, v66);
					v68 = any(&v67);
					if v68 {
						'b11: {
							v71 = fla(cx.fp as u64 + 768, 80);
							v72 = fla(cx.fp as u64 + 3328, 80);
							v73 = (l64(a0)[first(&v67)] as u64);
							v75 = eq64(a0, splat64(v73 as u64));
							v76 = bic_r(v67, v75);
							v77 = any(&v76);
							if v77 {
								ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, a0, v46);
								v81 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							} else {
								i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, v73, v46);
								v85 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v67, 80);
						v89 = fla(cx.fp as u64 + 816, 80);
						v90 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
						v91 = fla(cx.fp as u64 + 812, 80);
						v92 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
						v93 = sub_r(v90, v92);
						v94 = fla(cx.fp as u64 + 820, 80);
						v95 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
						v96 = bsl_r(v67, v95, v46);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 768), iota(0), 80), &v67, 80);
						v100 = ceq_r(v93, splat(0u32 as u32));
						v101 = and_r(v67, v100);
						v102 = bic_r(v67, v101);
						v103 = any(&v102);
						if v103 {
							'b18: {
								v105 = fla(cx.fp as u64 + 832, 80);
								v106 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v107 = v106;
								v108 = and_r(v102, v107);
								v109 = any(&v108);
								if v109 {
									'b19: {
										v112 = add64(a0, splat64(304u64 as u64));
										v113 = lda_u32(v112, v108);
										v115 = cne_r(v113, splat(0u32 as u32));
										v116 = and_r(v108, v115);
										v117 = bic_r(v108, v115);
										v118 = any(&v116);
										if v118 {
											v130 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
											v132 = lda_u64(add64(a0, splat64(280u64 as u64)), v116);
											v136 = bsl_r(v116, and_r((lo::<1, 2>(shr64(v132, (0u64 as u32) % 64))), splat(15u32 as u32)), v47);
											v141 = lda_u64(add64(v130, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v116);
											v142 = bsl_w(v116, v141, v48);
											(v145, v146) = (v142, v136);
											break 'b19;
										} else {
											(v145, v146) = (v48, v47);
											break 'b19;
										}
									}
									v147 = bsl_w(v117, splat64(0u64 as u64), v145);
									v149 = eq64(v147, splat64(0u64 as u64));
									v150 = and_r(v108, v149);
									v152 = bsl_r(v150, add_r(v49, v93), v49);
									v153 = orr_r(v101, v150);
									v154 = bic_r(v108, v153);
									v155 = any(&v154);
									if v155 {
										v157 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v159 = lda_u32(add64(v157, splat64(632u64 as u64)), v154);
										v161 = v147;
										v169 = bsl_w(v154, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v50);
										v170 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v171 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v154, a0, 0u32);
										v179 = bsl_r(v154, and_r((lo::<1, 2>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v159), v51);
										v185 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), v179), R([vdupq_n_u32(0); 1])))), v154);
										(v188, v189, v190) = (v154, v185, v152);
										'l26: loop {
											'b34: {
												v191 = any(&v188);
												if v191 {
													v197 = cne_r(v189, splat(0u32 as u32));
													v198 = and_r(v188, v197);
													v199 = any(&v198);
													if v199 {
														'b41: {
															v202 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
															v204 = sub_r(add_r(v202, v189), splat(1u32 as u32));
															v205 = lda_u32(v112, v198);
															v206 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v198, a0, v71, v204, v205);
															v207 = ceq_r(v206, splat((0i64 as i32) as u32));
															v208 = v207;
															v209 = and_r(v198, v208);
															v210 = any(&v209);
															if v210 {
																v213 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
																v216 = id716051d3eec0b9e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v209, a0, v71, sub_r(add_r(v213, v189), splat(1u32 as u32)));
																v218 = bsl_r(v209, ceq_r(v216, R([vdupq_n_u32(0); 1])), v207);
																v221 = v218;
																break 'b41;
															} else {
																v221 = v207;
																break 'b41;
															}
														}
														v222 = v221;
														v223 = and_r(v198, v222);
														v225 = bsl_r(v223, add_r(v190, splat(1u32 as u32)), v190);
														if v199 {
															v227 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
															v234 = lda_u32(add64(v227, add64(v169, cat_w(mul_r(splat(4u32 as u32), sub_r(v189, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v198);
															v235 = bsl_r(v198, v234, v189);
															(v188, v189, v190) = (v198, v235, v225);
															continue 'l26;
														} else {
															v193 = v225;
															break 'b34;
														}
													} else {
														v193 = v190;
														break 'b34;
													}
												} else {
													v193 = v190;
													break 'b34;
												}
											}
											v194 = orr_r(v153, v154);
											(v121, v122, v123, v124, v125, v126) = (v194, v193, v146, v147, v169, v179);
											break 'b18;
										}
									} else {
										(v121, v122, v123, v124, v125, v126) = (v153, v152, v146, v147, v50, v51);
										break 'b18;
									}
								} else {
									(v121, v122, v123, v124, v125, v126) = (v101, v49, v47, v48, v50, v51);
									break 'b18;
								}
							}
							v127 = bic_r(v102, v121);
							v128 = any(&v127);
							if v128 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v127);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v127, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i6503cd7af7fbe708(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v242, a0, v46);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 1])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v127, v252);
								v254 = orr_r(v121, v253);
								v255 = bic_r(v127, v254);
								v256 = any(&v255);
								if v256 {
									v258 = i64a908c68ed5283d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v255, a0, v71);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v122, sub_r(v262, v264)), v122);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v93), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287, v288) = (v280, splat(0u32 as u32), v52);
											'l42: loop {
												'b49: {
													v289 = any(&v286);
													if v289 {
														'b50: {
															v298 = lda_u32(v238, v286);
															v299 = clt_r(v287, v298);
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = fla(cx.fp as u64 + 824, 80);
															v303 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
															v305 = and_r(v299, clt_r(v287, v303));
															v306 = v305;
															v307 = and_r(v286, v306);
															v308 = any(&v307);
															if v308 {
																v311 = fla(cx.fp as u64 + 792, 80);
																v312 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
																v315 = lda_u8(add64(v312, cat_w(v287, R([vdupq_n_u32(0); 1]))), v307);
																v316 = v315;
																v318 = lda_u64(add64(a0, splat64(280u64 as u64)), v307);
																v324 = bsl_r(v307, and_r((lo::<1, 2>(shrv64(v318, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v288);
																v326 = bsl_r(v307, ceq_r(v316, v324), v305);
																(v329, v330) = (v326, v324);
																break 'b50;
															} else {
																(v329, v330) = (v305, v288);
																break 'b50;
															}
														}
														v331 = v329;
														v332 = and_r(v286, v331);
														v333 = any(&v332);
														if v333 {
															v336 = bsl_r(v332, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287, v288) = (v332, v336, v330);
															continue 'l42;
														} else {
															v291 = v330;
															break 'b49;
														}
													} else {
														v291 = v288;
														break 'b49;
													}
												}
												'b56: {
													v292 = lda_u32(v238, v280);
													v294 = ceq_r(v287, v292);
													v295 = and_r(v280, v294);
													v296 = any(&v295);
													if v296 {
														v339 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v340 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v348, v349, v350) = (v295, v339, v340);
														'l55: loop {
															'b63: {
																v351 = any(&v348);
																if v351 {
																	v356 = clt_r(v349, v350);
																	v357 = and_r(v348, v356);
																	v358 = any(&v357);
																	if v358 {
																		v362 = R(core::array::from_fn(|r| vshlq_u32(add_r(v349, v350).0[r], vdupq_n_s32(-1))));
																		v363 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v357, a0, v71, v362, v287);
																		v365 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v366 = and_r(v357, v365);
																		v367 = bic_r(v357, v365);
																		v369 = bsl_r(v366, add_r(v362, splat(1u32 as u32)), v349);
																		v370 = bsl_r(v367, v362, v350);
																		(v348, v349, v350) = (v357, v369, v370);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v353 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
															(v373, v374, v375) = (v295, v349, v353);
															'l65: loop {
																'b75: {
																	v376 = any(&v373);
																	if v376 {
																		v384 = clt_r(v374, v375);
																		v385 = and_r(v373, v384);
																		v386 = any(&v385);
																		if v386 {
																			v390 = R(core::array::from_fn(|r| vshlq_u32(add_r(v374, v375).0[r], vdupq_n_s32(-1))));
																			v391 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v385, a0, v71, v390, v287);
																			v393 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v394 = and_r(v385, v393);
																			v395 = bic_r(v385, v393);
																			v397 = bsl_r(v394, add_r(v390, splat(1u32 as u32)), v374);
																			v398 = bsl_r(v395, v390, v375);
																			(v373, v374, v375) = (v385, v397, v398);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v380 = bsl_r(v295, add_r(v278, sub_r(v374, v349)), v278);
																v381 = orr_r(v279, v295);
																(v343, v344) = (v381, v380);
																break 'b56;
															}
														}
													} else {
														(v343, v344) = (v279, v278);
														break 'b56;
													}
												}
												v345 = bic_r(v280, v343);
												v346 = any(&v345);
												if v346 {
													v401 = fla(cx.fp as u64 + 9216, 80);
													cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
													v403 = fla(cx.fp as u64 + 9280, 80);
													v404 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v405 = v404;
													v406 = and_r(v345, v405);
													v407 = bic_r(v345, v405);
													v408 = bsl_r(v406, splat(0u32 as u32), v53);
													v409 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
													v411 = lda_u32(add64(v409, splat64(36u64 as u64)), v407);
													v412 = bsl_r(v407, v411, v408);
													v413 = bsl_r(v345, v412, v54);
													(v416, v417, v418, v419, v420) = (v345, splat(0u32 as u32), splat(4294967295u32 as u32), v55, v56);
													'l64: loop {
														'b72: {
															v421 = any(&v416);
															if v421 {
																v427 = clt_r(v417, v413);
																v430 = and_r(v427, ceq_r(v418, splat(4294967295u32 as u32)));
																v431 = and_r(v416, v430);
																v432 = any(&v431);
																if v432 {
																	v435 = (words1(v417)[first(&v431)] as u32);
																	v436 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v431, v71, v435);
																	v438 = lda_u32(add64(v436, splat64(4u64 as u64)), v431);
																	v439 = ceq_r(v438, splat(2u32 as u32));
																	v440 = v439;
																	v441 = and_r(v431, v440);
																	v443 = lda_u32(add64(v436, splat64(0u64 as u64)), v441);
																	v444 = lda_u32(v238, v441);
																	v446 = and_r(v439, cge_r(v443, v444));
																	(v449, v450, v451, v452, v453) = (v431, splat(0u32 as u32), v446, v419, v420);
																	'l76: loop {
																		'b85: {
																			v454 = any(&v449);
																			if v454 {
																				v465 = lda_u32(v238, v449);
																				v468 = and_r(clt_r(v450, v465), v451);
																				v469 = and_r(v449, v468);
																				v470 = any(&v469);
																				if v470 {
																					v473 = add64(v436, splat64(8u64 as u64));
																					v477 = lda_u16(add64(v473, cat_w(mul_r(splat(2u32 as u32), v450), R([vdupq_n_u32(0); 1]))), v469);
																					v479 = bsl_r(v469, v477, v452);
																					v481 = lda_u64(add64(a0, splat64(280u64 as u64)), v469);
																					v487 = bsl_r(v469, and_r((lo::<1, 2>(shrv64(v481, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v450), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v453);
																					v489 = bsl_r(v469, ceq_r(v479, v487), v451);
																					if v470 {
																						v493 = bsl_r(v469, add_r(v450, splat(1u32 as u32)), v450);
																						(v449, v450, v451, v452, v453) = (v469, v493, v489, v479, v487);
																						continue 'l76;
																					} else {
																						(v456, v457, v458) = (v489, v479, v487);
																						break 'b85;
																					}
																				} else {
																					(v456, v457, v458) = (v451, v452, v453);
																					break 'b85;
																				}
																			} else {
																				(v456, v457, v458) = (v451, v452, v453);
																				break 'b85;
																			}
																		}
																		'b96: {
																			v460 = ceq_r(v456, R([vdupq_n_u32(0); 1]));
																			v461 = and_r(v431, v460);
																			v462 = bic_r(v431, v461);
																			v463 = any(&v462);
																			if v463 {
																				i34124edcd8da6a17(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v462, a0, v436);
																				v497 = lda_u32(v261, v462);
																				v498 = lda_u32(v263, v462);
																				v500 = bsl_r(v462, sub_r(v497, v498), v418);
																				v503 = v500;
																				break 'b96;
																			} else {
																				v503 = v418;
																				break 'b96;
																			}
																		}
																		if v432 {
																			v506 = bsl_r(v431, add_r(v417, splat(1u32 as u32)), v417);
																			(v416, v417, v418, v419, v420) = (v431, v506, v503, v457, v458);
																			continue 'l64;
																		} else {
																			(v423, v424, v425) = (v503, v457, v458);
																			break 'b72;
																		}
																	}
																} else {
																	(v423, v424, v425) = (v418, v419, v420);
																	break 'b72;
																}
															} else {
																(v423, v424, v425) = (v418, v419, v420);
																break 'b72;
															}
														}
														if v346 {
															'b88: {
																v509 = ceq_r(v423, splat(4294967295u32 as u32));
																v510 = v509;
																v511 = and_r(v345, v510);
																v512 = lda_u32(v238, v511);
																v514 = and_r(v509, ceq_r(v512, splat(1u32 as u32)));
																v515 = v514;
																v516 = and_r(v345, v515);
																v517 = fla(cx.fp as u64 + 800, 80);
																v518 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v520 = and_r(v514, ne64(v518, splat64(0u64 as u64)));
																v521 = v520;
																v522 = and_r(v345, v521);
																v523 = fla(cx.fp as u64 + 808, 80);
																v524 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
																v527 = and_r(v520, cne_r(v524, splat(2u32 as u32)));
																v528 = and_r(v345, v527);
																v529 = any(&v528);
																if v529 {
																	v532 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																	v534 = lda_u64(add64(a0, splat64(280u64 as u64)), v528);
																	v538 = bsl_r(v528, and_r((lo::<1, 2>(shr64(v534, (0u64 as u32) % 64))), splat(15u32 as u32)), v57);
																	v539 = if561bbbf0d1e23ea(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v528, v532, v538);
																	v541 = v539;
																	v543 = ne64(v541, splat64(0u64 as u64));
																	v544 = and_r(v528, v543);
																	v545 = any(&v544);
																	if v545 {
																		'b97: {
																			v562 = fla(cx.fp as u64 + 7168, 8);
																			v563 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, a0, 0u32);
																			v564 = fla(cx.fp as u64 + 7424, 8);
																			v565 = (l64(v541)[first(&v544)] as u64);
																			v567 = eq64(v541, splat64(v565 as u64));
																			v568 = bic_r(v544, v567);
																			v569 = any(&v568);
																			if v569 {
																				i4518576e165bc16d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v541, v563);
																				v573 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			} else {
																				i3496d7854bd61157(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v565, v563);
																				v577 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			}
																		}
																		cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v544, 8);
																		v581 = fla(cx.fp as u64 + 7172, 8);
																		v582 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																		v583 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																		v585 = bsl_r(v544, sub_r(v582, v583), v423);
																		(v548, v549) = (v585, v538);
																		break 'b88;
																	} else {
																		(v548, v549) = (v423, v538);
																		break 'b88;
																	}
																} else {
																	(v548, v549) = (v423, v57);
																	break 'b88;
																}
															}
															cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
															v551 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v552 = v551;
															v553 = and_r(v345, v552);
															v554 = bic_r(v345, v552);
															v555 = bsl_r(v553, splat(0u32 as u32), v58);
															v556 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
															v558 = lda_u32(add64(v556, splat64(36u64 as u64)), v554);
															v559 = bsl_r(v554, v558, v555);
															v560 = bsl_r(v345, v559, v59);
															(v587, v588, v589, v590, v591) = (v345, splat(0u32 as u32), v548, v60, v61);
															'l95: loop {
																'b104: {
																	v592 = any(&v587);
																	if v592 {
																		v606 = clt_r(v588, v560);
																		v609 = and_r(v606, ceq_r(v589, splat(4294967295u32 as u32)));
																		v610 = and_r(v587, v609);
																		v611 = any(&v610);
																		if v611 {
																			v614 = (words1(v588)[first(&v610)] as u32);
																			v615 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v610, v71, v614);
																			v617 = lda_u32(add64(v615, splat64(4u64 as u64)), v610);
																			v618 = ceq_r(v617, splat(0u32 as u32));
																			v619 = v618;
																			v620 = and_r(v610, v619);
																			v622 = lda_u32(add64(v615, splat64(0u64 as u64)), v620);
																			v623 = lda_u32(v238, v620);
																			v625 = and_r(v618, ceq_r(v622, v623));
																			(v628, v629, v630, v631, v632) = (v610, splat(0u32 as u32), v625, v590, v591);
																			'l105: loop {
																				'b110: {
																					v633 = any(&v628);
																					if v633 {
																						v644 = lda_u32(v238, v628);
																						v647 = and_r(clt_r(v629, v644), v630);
																						v648 = and_r(v628, v647);
																						v649 = any(&v648);
																						if v649 {
																							v652 = add64(v615, splat64(8u64 as u64));
																							v656 = lda_u16(add64(v652, cat_w(mul_r(splat(2u32 as u32), v629), R([vdupq_n_u32(0); 1]))), v648);
																							v658 = bsl_r(v648, v656, v631);
																							v660 = lda_u64(add64(a0, splat64(280u64 as u64)), v648);
																							v666 = bsl_r(v648, and_r((lo::<1, 2>(shrv64(v660, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v629), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v632);
																							v668 = bsl_r(v648, ceq_r(v658, v666), v630);
																							if v649 {
																								v672 = bsl_r(v648, add_r(v629, splat(1u32 as u32)), v629);
																								(v628, v629, v630, v631, v632) = (v648, v672, v668, v658, v666);
																								continue 'l105;
																							} else {
																								(v635, v636, v637) = (v668, v658, v666);
																								break 'b110;
																							}
																						} else {
																							(v635, v636, v637) = (v630, v631, v632);
																							break 'b110;
																						}
																					} else {
																						(v635, v636, v637) = (v630, v631, v632);
																						break 'b110;
																					}
																				}
																				'b116: {
																					v639 = ceq_r(v635, R([vdupq_n_u32(0); 1]));
																					v640 = and_r(v610, v639);
																					v641 = bic_r(v610, v640);
																					v642 = any(&v641);
																					if v642 {
																						(v679, v680, v681) = (v641, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v682 = any(&v679);
																								if v682 {
																									v691 = lda_u32(v238, v679);
																									v693 = clt_r(v680, v691);
																									v694 = and_r(v679, v693);
																									v695 = any(&v694);
																									if v695 {
																										v698 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																										v699 = (words1(v680)[first(&v694)] as u32);
																										v700 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, a0, v699);
																										v702 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, v698, 0u32, v681, v700);
																										v703 = bsl_w(v694, v702, v681);
																										if v695 {
																											v707 = bsl_r(v694, add_r(v680, splat(1u32 as u32)), v680);
																											(v679, v680, v681) = (v694, v707, v703);
																											continue 'l115;
																										} else {
																											v684 = v703;
																											break 'b123;
																										}
																									} else {
																										v684 = v681;
																										break 'b123;
																									}
																								} else {
																									v684 = v681;
																									break 'b123;
																								}
																							}
																							v685 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																							v686 = (words1(v588)[first(&v641)] as u32);
																							v687 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v641, v685, 0u32, v686, v684);
																							v689 = bsl_r(v641, (lo::<1, 2>(v687)), v589);
																							v677 = v689;
																							break 'b116;
																						}
																					} else {
																						v677 = v589;
																						break 'b116;
																					}
																				}
																				if v611 {
																					v711 = bsl_r(v610, add_r(v588, splat(1u32 as u32)), v588);
																					(v587, v588, v589, v590, v591) = (v610, v711, v677, v636, v637);
																					continue 'l95;
																				} else {
																					(v594, v595, v596) = (v677, v636, v637);
																					break 'b104;
																				}
																			}
																		} else {
																			(v594, v595, v596) = (v589, v590, v591);
																			break 'b104;
																		}
																	} else {
																		(v594, v595, v596) = (v589, v590, v591);
																		break 'b104;
																	}
																}
																v598 = ceq_r(v594, splat(4294967295u32 as u32));
																v599 = and_r(v345, v598);
																v600 = bic_r(v345, v598);
																v602 = bsl_r(v600, v594, bsl_r(v599, v93, v62));
																v604 = bsl_r(v345, add_r(v344, v602), v344);
																(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v604, v125, v126, v291, v412, v413, v424, v425, v549, v559, v560, v595, v596, v602);
																continue 'l3;
															}
														} else {
															(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v412, v413, v424, v425, v57, v58, v59, v60, v61, v62);
															continue 'l3;
														}
													}
												} else {
													(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
													continue 'l3;
												}
											}
										} else {
											(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v278, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
											continue 'l3;
										}
									} else {
										(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v267, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
										continue 'l3;
									}
								} else {
									(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
									continue 'l3;
								}
							} else {
								(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
								continue 'l3;
							}
						} else {
							(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
							continue 'l3;
						}
					} else {
						v43 = v49;
						break 'b4;
					}
				} else {
					v43 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = i849b7ec29f82f27b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v32);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdcabeacf72463dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i6e84c04c375a894c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		iea99fff037fc0422(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdd00b16f3a37de2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i522e5f211585e0ff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdf1b61be5dbf6f4(cx: Cx) {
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
	i0b79f5d3633cb61f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice09d05117055da2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v31: u32;
	let mut v43: i32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: u64;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: u64;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v172: u32;
	let mut v173: bool;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v267: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v269: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v307: R<2>;
	let mut v309: u64;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v561: bool;
	let mut v346: u64;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v392: bool;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v543: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v447: u32;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v455: R<2>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v463: u64;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v484: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v539: R<1>;
	let mut v523: u32;
	let mut v507: R<2>;
	let mut v500: R<2>;
	let mut v501: u32;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v517: u32;
	let mut v521: R<1>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v529: u32;
	let mut v532: u32;
	'b3: {
		v13 = k;
		v31 = 0u32;
		v43 = 0i32;
		v45 = fla(cx.fp as u64 + 512, 80);
		v46 = fla(cx.fp as u64 + 3072, 80);
		i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v48 = fla(cx.fp as u64 + 17408, 80);
		cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		v51 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v51 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
		v55 = a0.wrapping_add(316u64);
		v56 = fla(cx.fp as u64 + 564, 80);
		v57 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		(((v55 as u64)) as *mut u32).write_unaligned((words1(v57)[last(&v13)] as u32));
		v59 = a0.wrapping_add(328u64);
		v60 = fla(cx.fp as u64 + 556, 80);
		v61 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		(((v59 as u64)) as *mut u32).write_unaligned((words1(v61)[last(&v13)] as u32));
		v63 = a0.wrapping_add(332u64);
		v64 = fla(cx.fp as u64 + 560, 80);
		v65 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		(((v63 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v13)] as u32));
		v67 = a0.wrapping_add(320u64);
		(((v67 as u64)) as *mut u32).write_unaligned(2u32);
		v69 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v71 = ceq_r(v69, v70);
		v72 = v71;
		v73 = bic_r(v13, v72);
		v74 = a0.wrapping_add(304u64);
		v75 = (((base_on(&v73, (v74 as u64)) as u64)) as *const u32).read_unaligned();
		v76 = (v75 == 0u32);
		if v76 {
			v79 = (((base_on(&v73, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v81 = bsl_r(v73, splat(if ((v79 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v76 { u32::MAX } else { 0 }));
			v84 = v81;
			break 'b3;
		} else {
			v84 = splat(if v76 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v86 = orr_r(v71, v84);
	v87 = and_r(v13, v86);
	v88 = bic_r(v13, v87);
	v89 = any(&v88);
	if v89 {
		'b10: {
			v91 = fla(cx.fp as u64 + 576, 80);
			v92 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v93 = v92;
			v94 = and_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((v98 == 0u32)) {
					v106 = orr_r(v87, v94);
					v102 = v106;
					break 'b10;
				} else {
					if v95 {
						'b19: {
							v109 = a0.wrapping_add(280u64);
							v110 = (((v109 as u64)) as *const u64).read_unaligned();
							if ((((((v110.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v117 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v118 = (((v109 as u64)) as *const u64).read_unaligned();
								v126 = lda_u64(add64(v117, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v94);
								v129 = v126;
								break 'b19;
							} else {
								v129 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v131 = eq64(v129, splat64(0u64 as u64));
						v132 = and_r(v94, v131);
						v133 = orr_r(v87, v132);
						v134 = bic_r(v94, v133);
						v135 = any(&v134);
						if v135 {
							v137 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v139 = lda_u32(add64(v137, splat64(632u64 as u64)), v134);
							(((v67 as u64)) as *mut u32).write_unaligned(3u32);
							v141 = a0.wrapping_add(344u64);
							v143 = v129;
							(((v141 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v143, mul64(splat64(4u64 as u64), add64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v134)] as u64));
							v152 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v153 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v134, a0, 0u32);
							v166 = lda_u32(add64(v152, add64(v129, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v153 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v139)), R([vdupq_n_u32(0); 1])))), v134);
							(((v59 as u64)) as *mut u32).write_unaligned((words1(v166)[last(&v134)] as u32));
							(((v63 as u64)) as *mut u32).write_unaligned(0u32);
							v169 = orr_r(v133, v134);
							v102 = v169;
							break 'b10;
						} else {
							v102 = v133;
							break 'b10;
						}
					} else {
						v102 = v87;
						break 'b10;
					}
				}
			} else {
				v102 = v87;
				break 'b10;
			}
		}
		v103 = bic_r(v88, v102);
		v104 = any(&v103);
		if v104 {
			'b20: {
				v172 = (((v74 as u64)) as *const u32).read_unaligned();
				v173 = (v172 != 0u32);
				if v173 {
					v176 = i600dcbb6321b9792(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, a1);
					v178 = bsl_r(v103, ceq_r(v176, R([vdupq_n_u32(0); 1])), splat(if v173 { u32::MAX } else { 0 }));
					v181 = v178;
					break 'b20;
				} else {
					v181 = splat(if v173 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v182 = v181;
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v63 as u64)) as *mut u32).write_unaligned(v186);
					v188 = orr_r(v102, v183);
					v191 = v188;
					break 'b25;
				} else {
					v191 = v102;
					break 'b25;
				}
			}
			v192 = bic_r(v103, v191);
			v193 = any(&v192);
			if v193 {
				v195 = i64a908c68ed5283d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v192, splat64(a0 as u64), v45);
				v196 = v195;
				v197 = and_r(v192, v196);
				v198 = orr_r(v191, v197);
				v199 = bic_r(v192, v198);
				v200 = any(&v199);
				if v200 {
					v203 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((v203 == 0u32)) {
						return ;
					} else {
						if v200 {
							(v211, v212, v213) = (v199, splat(0u32 as u32), splat(v31 as u32));
							'l34: loop {
								'b39: {
									v214 = any(&v211);
									if v214 {
										'b40: {
											v216 = (((v74 as u64)) as *const u32).read_unaligned();
											v217 = clt_r(v212, splat(v216 as u32));
											v218 = v217;
											v219 = and_r(v211, v218);
											v220 = fla(cx.fp as u64 + 568, 80);
											v221 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v223 = and_r(v217, clt_r(v212, v221));
											v224 = v223;
											v225 = and_r(v211, v224);
											v226 = any(&v225);
											if v226 {
												v229 = fla(cx.fp as u64 + 536, 80);
												v230 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v233 = lda_u8(add64(v230, cat_w(v212, R([vdupq_n_u32(0); 1]))), v225);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v242 = bsl_r(v225, and_r((lo::<1, 2>(shrv64(splat64(v236 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v212), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v213);
												v244 = bsl_r(v225, ceq_r(v234, v242), v223);
												(v247, v248) = (v244, v242);
												break 'b40;
											} else {
												(v247, v248) = (v223, v213);
												break 'b40;
											}
										}
										v249 = v247;
										v250 = and_r(v211, v249);
										v251 = any(&v250);
										if v251 {
											v254 = bsl_r(v250, add_r(v212, splat(1u32 as u32)), v212);
											v255 = bic_r(v250, v198);
											(v211, v212, v213) = (v255, v254, v248);
											continue 'l34;
										} else {
											(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
											break 'b39;
										}
									} else {
										(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v267 = any(&v258);
										if v267 {
											v273 = clt_r(v259, splat(2u32 as u32));
											v274 = v273;
											v275 = and_r(v258, v274);
											v276 = (((base_on(&v275, (v74 as u64)) as u64)) as *const u32).read_unaligned();
											v279 = and_r(v273, clt_r(v212, splat(v276 as u32)));
											v280 = and_r(v258, v279);
											v281 = any(&v280);
											if v281 {
												'b54: {
													v284 = ceq_r(v259, splat(1u32 as u32));
													v285 = v284;
													v286 = and_r(v280, v285);
													v287 = (((base_on(&v286, (v74 as u64)) as u64)) as *const u32).read_unaligned();
													v289 = and_r(v284, splat(if ((v287 == 1u32)) { u32::MAX } else { 0 }));
													v290 = v289;
													v291 = and_r(v280, v290);
													v292 = fla(cx.fp as u64 + 544, 80);
													v293 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v295 = and_r(v289, ne64(v293, splat64(0u64 as u64)));
													v296 = v295;
													v297 = and_r(v280, v296);
													v298 = fla(cx.fp as u64 + 552, 80);
													v299 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v302 = and_r(v295, cne_r(v299, splat(2u32 as u32)));
													v303 = and_r(v280, v302);
													v304 = any(&v303);
													if v304 {
														v307 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v309 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v313 = bsl_r(v303, splat(((((v309.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v260);
														v314 = if561bbbf0d1e23ea(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v303, v307, v313);
														v316 = ne64(v314, splat64(0u64 as u64));
														v317 = and_r(v303, v316);
														v318 = any(&v317);
														if v318 {
															'b62: {
																v326 = fla(cx.fp as u64 + 6400, 8);
																v327 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, splat64(a0 as u64), 0u32);
																v328 = fla(cx.fp as u64 + 6656, 8);
																v329 = (l64(v314)[first(&v317)] as u64);
																v331 = eq64(v314, splat64(v329 as u64));
																v332 = bic_r(v317, v331);
																v333 = any(&v332);
																if v333 {
																	i4518576e165bc16d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v314, v327);
																	v337 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																} else {
																	i3496d7854bd61157(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v329, v327);
																	v341 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v317, 8);
															(((v67 as u64)) as *mut u32).write_unaligned(5u32);
															v346 = a0.wrapping_add(340u64);
															v348 = add64(v314, splat64(136u64 as u64));
															v349 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v351 = sub64(v348, v349);
															(((v346 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v351); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v317)] as u32));
															v355 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															(((v59 as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v317)] as u32));
															v357 = fla(cx.fp as u64 + 6404, 8);
															v358 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															(((v63 as u64)) as *mut u32).write_unaligned((words1(v358)[last(&v317)] as u32));
															v360 = orr_r(v261, v317);
															(v321, v322) = (v360, v313);
															break 'b54;
														} else {
															(v321, v322) = (v261, v313);
															break 'b54;
														}
													} else {
														(v321, v322) = (v261, v260);
														break 'b54;
													}
												}
												'b64: {
													v323 = bic_r(v280, v321);
													v324 = any(&v323);
													if v324 {
														v362 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v323, 80);
														v364 = fla(cx.fp as u64 + 8768, 80);
														v365 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v366 = v365;
														v367 = and_r(v323, v366);
														v368 = bic_r(v323, v366);
														v369 = bsl_r(v367, splat(0u32 as u32), v262);
														v370 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v372 = lda_u32(add64(v370, splat64(36u64 as u64)), v368);
														v373 = bsl_r(v368, v372, v369);
														v374 = bsl_r(v323, v373, v263);
														(v386, v387, v388, v389, v390, v391) = (v323, splat(0u32 as u32), v264, v265, v266, v321);
														'l63: loop {
															v392 = any(&v386);
															if v392 {
																v395 = clt_r(v387, v374);
																v396 = and_r(v386, v395);
																v397 = any(&v396);
																if v397 {
																	v400 = (words1(v387)[first(&v396)] as u32);
																	v401 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v45, v400);
																	v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v396);
																	v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v396);
																	v407 = ceq_r(v259, splat(0u32 as u32));
																	v408 = and_r(v396, v407);
																	v409 = bic_r(v396, v407);
																	v410 = ceq_r(v405, splat(2u32 as u32));
																	v411 = v410;
																	v412 = and_r(v408, v411);
																	v413 = (((base_on(&v412, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v417 = bsl_r(v408, and_r(and_r(v410, cge_r(v403, splat(v413 as u32))), splat(1)), v388);
																	v418 = ceq_r(v405, splat(0u32 as u32));
																	v419 = v418;
																	v420 = and_r(v409, v419);
																	v421 = (((base_on(&v420, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v425 = bsl_r(v409, and_r(and_r(v418, ceq_r(v403, splat(v421 as u32))), splat(1)), v417);
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 1]));
																	(v429, v430, v431, v432, v433) = (v396, splat(0u32 as u32), v426, v389, v390);
																	'l76: loop {
																		'b81: {
																			v434 = any(&v429);
																			if v434 {
																				v447 = (((v74 as u64)) as *const u32).read_unaligned();
																				v450 = and_r(clt_r(v430, splat(v447 as u32)), v431);
																				v451 = and_r(v429, v450);
																				v452 = any(&v451);
																				if v452 {
																					v455 = add64(v401, splat64(8u64 as u64));
																					v459 = lda_u16(add64(v455, cat_w(mul_r(splat(2u32 as u32), v430), R([vdupq_n_u32(0); 1]))), v451);
																					v461 = bsl_r(v451, v459, v432);
																					v463 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v469 = bsl_r(v451, and_r((lo::<1, 2>(shrv64(splat64(v463 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v430), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v433);
																					v471 = bsl_r(v451, ceq_r(v461, v469), v431);
																					v472 = bic_r(v451, v391);
																					v473 = any(&v472);
																					if v473 {
																						v477 = bsl_r(v472, add_r(v430, splat(1u32 as u32)), v430);
																						(v429, v430, v431, v432, v433) = (v472, v477, v471, v461, v469);
																						continue 'l76;
																					} else {
																						(v436, v437, v438) = (v471, v461, v469);
																						break 'b81;
																					}
																				} else {
																					(v436, v437, v438) = (v431, v432, v433);
																					break 'b81;
																				}
																			} else {
																				(v436, v437, v438) = (v431, v432, v433);
																				break 'b81;
																			}
																		}
																		'b88: {
																			v439 = bic_r(v396, v391);
																			v441 = ceq_r(v436, R([vdupq_n_u32(0); 1]));
																			v442 = and_r(v439, v441);
																			v443 = bic_r(v439, v442);
																			v444 = bic_r(v443, v391);
																			v445 = any(&v444);
																			if v445 {
																				'b89: {
																					v480 = and_r(v444, v407);
																					v481 = any(&v480);
																					if v481 {
																						(((v67 as u64)) as *mut u32).write_unaligned(4u32);
																						i34124edcd8da6a17(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v480, splat64(a0 as u64), v401);
																						v490 = orr_r(v391, v480);
																						v493 = v490;
																						break 'b89;
																					} else {
																						v493 = v391;
																						break 'b89;
																					}
																				}
																				v494 = bic_r(v444, v442);
																				v495 = bic_r(v494, v493);
																				v496 = any(&v495);
																				if v496 {
																					'b98: {
																						if v496 {
																							v523 = (((v74 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v523)) {
																								(v500, v501) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v502 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v503 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, splat64(a0 as u64), v501);
																									v505 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v502, 0u32, v500, v503);
																									if v496 {
																										v529 = v501.wrapping_add(1u32);
																										if v496 {
																											v532 = (((v74 as u64)) as *const u32).read_unaligned();
																											if ((v529 < v532)) {
																												(v500, v501) = (v505, v529);
																												continue 'l99;
																											} else {
																												v507 = v505;
																												break 'b98;
																											}
																										} else {
																											v507 = v505;
																											break 'b98;
																										}
																									} else {
																										v507 = v505;
																										break 'b98;
																									}
																								}
																							} else {
																								v507 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v507 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v508 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																					v509 = (words1(v387)[first(&v495)] as u32);
																					v510 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v508, 0u32, v509, v507);
																					(((v67 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v495)] as u32));
																					(((v59 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v510, (32u64 as u32) % 64))))[last(&v495)] as u32));
																					v517 = (((v59 as u64)) as *const u32).read_unaligned();
																					(((v63 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v517 as u32), (lo::<1, 2>(v510))))[last(&v495)] as u32));
																					v521 = orr_r(v493, v495);
																					v484 = v521;
																					break 'b88;
																				} else {
																					v484 = v493;
																					break 'b88;
																				}
																			} else {
																				v484 = v391;
																				break 'b88;
																			}
																		}
																		v485 = bic_r(v396, v484);
																		v486 = any(&v485);
																		if v486 {
																			v539 = bsl_r(v485, add_r(v387, splat(1u32 as u32)), v387);
																			(v386, v387, v388, v389, v390, v391) = (v485, v539, v425, v437, v438, v484);
																			continue 'l63;
																		} else {
																			(v377, v378, v379, v380, v381, v382) = (v484, v373, v374, v425, v437, v438);
																			break 'b64;
																		}
																	}
																} else {
																	(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																	break 'b64;
																}
															} else {
																(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																break 'b64;
															}
														}
													} else {
														(v377, v378, v379, v380, v381, v382) = (v321, v262, v263, v264, v265, v266);
														break 'b64;
													}
												}
												v383 = bic_r(v280, v377);
												v384 = any(&v383);
												if v384 {
													v543 = bsl_r(v383, add_r(v259, splat(1u32 as u32)), v259);
													(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v383, v543, v322, v377, v378, v379, v380, v381, v382);
													continue 'l39;
												} else {
													v269 = v377;
													break 'b47;
												}
											} else {
												v269 = v261;
												break 'b47;
											}
										} else {
											v269 = v261;
											break 'b47;
										}
									}
									v270 = bic_r(v199, v269);
									v271 = any(&v270);
									if v271 {
										v547 = ceq_r(v212, splat(0u32 as u32));
										v548 = and_r(v270, v547);
										v549 = orr_r(v269, v548);
										v550 = bic_r(v270, v549);
										v551 = any(&v550);
										if v551 {
											v554 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v555 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v558, v559, v560) = (v550, v554, v555);
											'l61: loop {
												'b73: {
													v561 = any(&v558);
													if v561 {
														v569 = clt_r(v559, v560);
														v570 = and_r(v558, v569);
														v571 = any(&v570);
														if v571 {
															v575 = R(core::array::from_fn(|r| vshlq_u32(add_r(v559, v560).0[r], vdupq_n_s32(-1))));
															v576 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v570, splat64(a0 as u64), v45, v575, v212);
															v578 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v576.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v579 = and_r(v570, v578);
															v580 = bic_r(v570, v578);
															v582 = bsl_r(v579, add_r(v575, splat(1u32 as u32)), v559);
															v583 = bsl_r(v580, v575, v560);
															v584 = bic_r(v570, v549);
															(v558, v559, v560) = (v584, v582, v583);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v67 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v212)[last(&v550)] as u32));
												(((v59 as u64)) as *mut u32).write_unaligned((words1(v559)[last(&v550)] as u32));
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
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice803b30b4dd4856(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ie837cb055e167344(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice9b40b37f670bde(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: i64, a5: i64) -> R<1> {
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
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8960, 368);
			v21 = fla(cx.fp as u64 + 20736, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v26 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = (!a3);
							if v46 {
								v49 = lt64s(splat64(a4 as u64), v44);
								v50 = eq64(splat64(a4 as u64), v44);
								v54 = bsl_r(v40, orr_r(v49, and_r(v50, lt64s(splat64(a5 as u64), v45))), v32);
								v56 = bsl_r(v40, ceq_r(v54, R([vdupq_n_u32(0); 1])), splat(if v46 { u32::MAX } else { 0 }));
								(v59, v60) = (v56, v54);
								break 'b11;
							} else {
								(v59, v60) = (splat(if v46 { u32::MAX } else { 0 }), v32);
								break 'b11;
							}
						}
						'b16: {
							v61 = v59;
							v62 = and_r(v40, v61);
							v63 = bic_r(v40, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v33, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v44, v34);
										v77 = eq64(v44, v34);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v45, v35))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v33);
								v88 = bsl_w(v86, v44, v34);
								v89 = bsl_w(v86, v45, v35);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v91 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, v20);
							v92 = bsl_r(v40, v91, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v92, v60, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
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

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icecd4b974ad6b926(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee4544e9e8e1141(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25676, 104);
	v76 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
	v77 = mul_r(splat(2u32 as u32), v76);
	v78 = fla(cx.fp as u64 + 25692, 104);
	v79 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(v77, v79), splat(0u32 as u32));
}


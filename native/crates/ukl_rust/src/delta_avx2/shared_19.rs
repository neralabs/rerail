//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b2e3033a7a089a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i075cee002572a8df(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `wv_xfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b3af60cefd3a051(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v34: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v21 = false;
	(v23, v24, v25, v26, v27, v28, v29) = (v2, 0u32, splat(v9 as u32), splat(v9 as u32), splat(if v21 { u32::MAX } else { 0 }), v10, splat(if v21 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v30 = any(&v23);
			if v30 {
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v23);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
				v43 = bsl_r(v23, v42, v25);
				v45 = clt_r(splat(v24 as u32), v43);
				v46 = and_r(v23, v45);
				v47 = any(&v46);
				if v47 {
					'b9: {
						v54 = bsl_r(v46, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v24))) as u32)), v26);
						v55 = lda_u64(v37, v46);
						v56 = cat_w(v54, R([vdupq_n_u32(0); 1]));
						v58 = lda_u32(add64(v55, v56), v46);
						v60 = ceq_r(v58, splat(3u32 as u32));
						v61 = and_r(v46, v60);
						v62 = bic_r(v46, v60);
						v63 = any(&v61);
						if v63 {
							v66 = add64(a0, splat64(184u64 as u64));
							v67 = lda_u64(v66, v61);
							v68 = if7db33d510f21a96(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v61, a0, v67, a2, a3, a4, splat(v24 as u32));
							v69 = lda_u64(v66, v61);
							v70 = lda_u64(v37, v61);
							v74 = lda_u32(add64(v70, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
							v77 = if7db33d510f21a96(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v61, a0, v69, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v79 = ne64(v68, v77);
							v80 = and_r(v61, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v27);
							v82 = orr_r(v28, v80);
							(v85, v86) = (v81, v82);
							break 'b9;
						} else {
							(v85, v86) = (v27, v28);
							break 'b9;
						}
					}
					'b14: {
						v87 = any(&v62);
						if v87 {
							'b15: {
								v89 = lda_u64(v37, v62);
								v91 = lda_u32(add64(v89, v56), v62);
								v92 = ceq_r(v91, splat(2u32 as u32));
								v94 = orr_r(v92, ceq_r(v91, splat(4u32 as u32)));
								v97 = bsl_r(v62, orr_r(v94, ceq_r(v91, splat(5u32 as u32))), v29);
								v98 = v97;
								v99 = and_r(v62, v98);
								v100 = any(&v99);
								if v100 {
									v110 = lda_u64(add64(a0, splat64(184u64 as u64)), v99);
									v111 = if7db33d510f21a96(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v99, a0, v110, a2, a3, a4, splat(v24 as u32));
									v112 = id4e499bbcaa4ab03(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v99, a0, v54);
									v114 = bsl_r(v99, ne64(v111, v112), v97);
									v117 = v114;
									break 'b15;
								} else {
									v117 = v97;
									break 'b15;
								}
							}
							v118 = v117;
							v119 = and_r(v62, v118);
							v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v85);
							v121 = orr_r(v86, v119);
							(v103, v104, v105) = (v121, v120, v97);
							break 'b14;
						} else {
							(v103, v104, v105) = (v86, v85, v29);
							break 'b14;
						}
					}
					v106 = bic_r(v46, v103);
					v107 = any(&v106);
					if v107 {
						v123 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28, v29) = (v106, v123, v43, v54, v104, v103, v105);
						continue 'l1;
					} else {
						(v32, v33) = (v103, v104);
						break 'b6;
					}
				} else {
					(v32, v33) = (v28, v27);
					break 'b6;
				}
			} else {
				(v32, v33) = (v28, v27);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4cd50f081eb864(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v262: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v259: u32;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v207: R<1>;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v307: u64;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: u64;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v336: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v340: R<1>;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u32;
	let mut v398: u32;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: u64;
	let mut v409: u64;
	let mut v412: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v228: u32;
	let mut v343: u32;
	let mut v416: u64;
	let mut v417: i64;
	let mut v418: i64;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v818: R<1>;
	let mut v819: u32;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v346: R<1>;
	let mut v350: R<1>;
	let mut v348: R<1>;
	let mut v422: i64;
	let mut v423: u64;
	let mut v424: i64;
	let mut v491: bool;
	let mut v808: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: u64;
	let mut v829: u64;
	let mut v830: u32;
	let mut v831: u32;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v836: u32;
	let mut v837: u64;
	let mut v839: u64;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: bool;
	let mut v220: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v430: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u32;
	let mut v446: u32;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v463: u64;
	let mut v465: u64;
	let mut v467: u64;
	let mut v469: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v860: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v862: bool;
	let mut v356: R<1>;
	let mut v493: R<2>;
	let mut v503: R<2>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: u64;
	let mut v501: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v870: u32;
	let mut v872: u32;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v877: u32;
	let mut v885: u64;
	let mut v887: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v796: u32;
	let mut v797: u32;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v926: u32;
	let mut v891: R<1>;
	let mut v508: bool;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v894: u32;
	let mut v896: u32;
	let mut v898: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v907: u32;
	let mut v908: R<1>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: bool;
	let mut v923: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v521: bool;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v652: u32;
	let mut v653: u32;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v661: u32;
	let mut v665: u32;
	let mut v666: bool;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v679: u64;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v702: u64;
	let mut v705: u64;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v716: u32;
	let mut v717: u32;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v733: u64;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v742: bool;
	let mut v743: u64;
	let mut v744: u64;
	let mut v555: u64;
	let mut v557: u32;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<1>;
	let mut v750: R<1>;
	let mut v751: u32;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v759: u32;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v609: u64;
	let mut v610: u32;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v643: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u64;
	let mut v591: u64;
	let mut v595: u32;
	let mut v616: R<2>;
	let mut v626: R<2>;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v634: u32;
	let mut v637: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i1086f1d22127f6bb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v220 = v172.wrapping_add(1u32);
								if v218 {
									if ((v220 < v61)) {
										(v172, v173) = (v220, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v228 = v153.wrapping_add(1u32);
					if v209 {
						if ((v228 < v59)) {
							(v153, v154) = (v228, v207);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v259 = v140.wrapping_add(v237.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v291 = v55.wrapping_add(v237);
								v292 = (cx.fp as u64).wrapping_add(13568);
								v293 = (cx.fp as u64).wrapping_add(57344);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v295 = (cx.fp as u64).wrapping_add(57384);
								v296 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v297 = (cx.fp as u64).wrapping_add(57440);
								v298 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v304 = v296.wrapping_add(v237.wrapping_mul(v298).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v305 = bsl_r(v236, splat(v304 as u32), v238);
								v306 = v304;
								v307 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v306);
								v309 = (cx.fp as u64).wrapping_add(60928);
								if any(&v236) { core::ptr::copy((v309 as u64) as *const u8, (v307 as u64) as *mut u8, 88); }
								v311 = v59.wrapping_add(v291);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v313 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v314 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = v313.wrapping_add(v311.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v321 = bsl_r(v236, splat(v320 as u32), v239);
								v322 = v320;
								v326 = (((base_on(&v236, (v51.wrapping_add(((v322.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v327 = (cx.fp as u64).wrapping_add(15616);
								i6b4967be4404386f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v307, v326);
								v329 = (cx.fp as u64).wrapping_add(80896);
								if any(&v236) { core::ptr::copy((v329 as u64) as *const u8, (v327 as u64) as *mut u8, 64); }
								if any(&v236) { core::ptr::copy((v327 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								v332 = v259.wrapping_add(8u32);
								v333 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v333 == 5u32)) {
									v338 = bsl_r(v236, splat(2u32 as u32), v240);
									v342 = v338;
									break 'b46;
								} else {
									v340 = bsl_r(v236, splat(0u32 as u32), v240);
									v342 = v340;
									break 'b46;
								}
							}
							'b67: {
								v343 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v343 == 5u32)) {
									v346 = bsl_r(v236, splat(v291 as u32), v241);
									v350 = v346;
									break 'b67;
								} else {
									v348 = bsl_r(v236, splat(0u32 as u32), v241);
									v350 = v348;
									break 'b67;
								}
							}
							v351 = (words1(v342)[first(&v236) & 7] as u32);
							v352 = (words1(v350)[first(&v236) & 7] as u32);
							v353 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a1, v50, v332, v292, v351, v237, v352, 0u32, a2);
							if ((!v353)) {
								v356 = orr_r(v242, v236);
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v356, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						} else {
							v336 = any(&v236);
							if v336 {
								'b59: {
									v359 = (cx.fp as u64).wrapping_add(13312);
									v360 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v362 = (cx.fp as u64).wrapping_add(57384);
									v363 = (((v362 as u64)) as *const u32).read_unaligned();
									v364 = (cx.fp as u64).wrapping_add(57440);
									v365 = (((v364 as u64)) as *const u32).read_unaligned();
									v371 = v363.wrapping_add(v237.wrapping_mul(v365).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v372 = bsl_r(v236, splat(v371 as u32), v243);
									v373 = v371;
									v374 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v51, v373);
									v376 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
									v378 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v374, 4294967295u32);
									v380 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
									v382 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v378);
									v384 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
									v386 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v388 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v386 as u64) as *const u8, (v388 as u64) as *mut u8, 64);
									core::ptr::copy((v388 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									v391 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v359 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
									v393 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v359 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v397 = (((v362 as u64)) as *const u32).read_unaligned();
									v398 = (((v364 as u64)) as *const u32).read_unaligned();
									v404 = v397.wrapping_add(v237.wrapping_mul(v398).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v405 = bsl_r(v236, splat(v404 as u32), v244);
									v406 = v404;
									v407 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v406);
									v409 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v409 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
									core::ptr::copy((v407 as u64) as *const u8, (v395 as u64) as *mut u8, 88);
									v412 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v49, v59, v237);
									if ((v63 > 16u32)) {
										v416 = (cx.fp as u64).wrapping_add(22536);
										v417 = (((v416 as u64)) as *const i64).read_unaligned();
										v418 = (((v395 as u64)) as *const i64).read_unaligned();
										if ((v417 >= v418)) {
											v422 = (((v416 as u64)) as *const i64).read_unaligned();
											v423 = (v422 as u64);
											v424 = (((v395 as u64)) as *const i64).read_unaligned();
											if ((v423.wrapping_sub(((v424 as u64))) >= 262144u64)) {
												'b91: {
													v430 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v430 as u64) as *mut u8, 0, 12);
													(((v430 as u64)) as *mut u32).write_unaligned(1u32);
													v433 = (cx.fp as u64).wrapping_add(28932);
													(((v433 as u64)) as *mut u32).write_unaligned(3u32);
													v435 = (cx.fp as u64).wrapping_add(28936);
													(((v435 as u64)) as *mut u32).write_unaligned(4u32);
													v437 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v437 as u64) as *mut u8, 0, 12);
													(((v437 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(29444);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29448);
													(((v442 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v445 = (((v362 as u64)) as *const u32).read_unaligned();
													v446 = (((v364 as u64)) as *const u32).read_unaligned();
													v452 = v445.wrapping_add(v237.wrapping_mul(v446).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v453 = bsl_r(v236, splat(v452 as u32), v245);
													v454 = v452;
													v455 = (cx.fp as u64).wrapping_add(40192);
													i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, 0u32, v63, v454);
													v457 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v457 as u64) as *const u8, (v455 as u64) as *mut u8, 88);
													v459 = (cx.fp as u64).wrapping_add(32256);
													id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v455, 4294967295u32);
													v461 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v461 as u64) as *const u8, (v459 as u64) as *mut u8, 248);
													v463 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v459);
													v465 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v465 as u64) as *const u8, (v463 as u64) as *mut u8, 64);
													v467 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v463 as u64) as *const u8, (v467 as u64) as *mut u8, 64);
													v469 = (((v467 as u64)) as *const u32).read_unaligned();
													if ((v469 == 0u32)) {
														v493 = bsl_w(v236, splat64(0u64 as u64), v246);
														v503 = v493;
														break 'b91;
													} else {
														v495 = (cx.fp as u64).wrapping_add(57392);
														v496 = (((v495 as u64)) as *const u64).read_unaligned();
														v497 = (cx.fp as u64).wrapping_add(57400);
														v498 = (((v497 as u64)) as *const u64).read_unaligned();
														v501 = bsl_w(v236, splat64(8u64.wrapping_mul(v496.wrapping_add(v498)) as u64), v246);
														v503 = v501;
														break 'b91;
													}
												}
												'b105: {
													v504 = bsl_w(v236, v503, v247);
													v505 = add64(v504, splat64(128u64 as u64));
													v506 = (v412 != 0u32);
													if v506 {
														v508 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, v63);
														v509 = bsl_r(v236, splat(if v508 { u32::MAX } else { 0 }), splat(if v506 { u32::MAX } else { 0 }));
														v512 = v509;
														break 'b105;
													} else {
														v512 = splat(if v506 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v336 {
														(v514, v515, v516, v517, v518, v519, v520) = (v236, 0u32, v248, v249, v250, v505, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v521 = (v515 > 0u32);
																if v521 {
																	v533 = bsl_r(v514, splat(if ((v412 == 0u32)) { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																	v536 = v533;
																	break 'b118;
																} else {
																	v536 = splat(if v521 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v537 = v536;
																v538 = bic_r(v514, v537);
																v539 = (v515 == 1u32);
																if v539 {
																	v542 = bsl_r(v538, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 }), splat(if v539 { u32::MAX } else { 0 }));
																	v545 = v542;
																	break 'b125;
																} else {
																	v545 = splat(if v539 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v548 = orr_r(v536, and_r(v545, v512));
																v549 = and_r(v514, v548);
																v550 = bic_r(v514, v549);
																v551 = bic_r(v550, v242);
																v552 = any(&v551);
																if v552 {
																	'b136: {
																		v555 = ((v515 as u64)).wrapping_mul(4u64);
																		v557 = (((v430.wrapping_add(v555) as u64)) as *const u32).read_unaligned();
																		if v552 {
																			v609 = v437.wrapping_add(v555);
																			v610 = (((v609 as u64)) as *const u32).read_unaligned();
																			if ((v557 < v610)) {
																				(v568, v569, v570, v571, v572, v573) = (v551, v557, v516, v517, v518, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v568) { core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104); }
																						v575 = (((base_on(&v568, (v362 as u64)) as u64)) as *const u32).read_unaligned();
																						v576 = (((base_on(&v568, (v364 as u64)) as u64)) as *const u32).read_unaligned();
																						v582 = v575.wrapping_add(v237.wrapping_mul(v576).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v569).wrapping_mul(128u32));
																						v583 = bsl_r(v568, splat(v582 as u32), v570);
																						v584 = v582;
																						v585 = (cx.fp as u64).wrapping_add(54016);
																						i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, a0, v237, v569, v63, v584);
																						if any(&v568) { core::ptr::copy((v457 as u64) as *const u8, (v585 as u64) as *mut u8, 88); }
																						v588 = (cx.fp as u64).wrapping_add(46080);
																						id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v585, 4294967295u32);
																						if any(&v568) { core::ptr::copy((v461 as u64) as *const u8, (v588 as u64) as *mut u8, 248); }
																						v591 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v588);
																						if any(&v568) { core::ptr::copy((v465 as u64) as *const u8, (v591 as u64) as *mut u8, 64); }
																						if any(&v568) { core::ptr::copy((v591 as u64) as *const u8, (v467 as u64) as *mut u8, 64); }
																						v595 = (((base_on(&v568, (v467 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v595 == 0u32)) {
																							v616 = bsl_w(v568, splat64(0u64 as u64), v571);
																							v626 = v616;
																							break 'b146;
																						} else {
																							v618 = (cx.fp as u64).wrapping_add(57392);
																							v619 = (((base_on(&v568, (v618 as u64)) as u64)) as *const u64).read_unaligned();
																							v620 = (cx.fp as u64).wrapping_add(57400);
																							v621 = (((base_on(&v568, (v620 as u64)) as u64)) as *const u64).read_unaligned();
																							v624 = bsl_w(v568, splat64(8u64.wrapping_mul(v619.wrapping_add(v621)) as u64), v571);
																							v626 = v624;
																							break 'b146;
																						}
																					}
																					v627 = bsl_w(v568, v626, v572);
																					v630 = bsl_w(v568, add64(v573, add64(v627, splat64(128u64 as u64))), v573);
																					v631 = bic_r(v568, v242);
																					v632 = any(&v631);
																					if v632 {
																						v634 = v569.wrapping_add(1u32);
																						if v632 {
																							v637 = (((v609 as u64)) as *const u32).read_unaligned();
																							if ((v634 < v637)) {
																								(v568, v569, v570, v571, v572, v573) = (v631, v634, v583, v626, v627, v630);
																								continue 'l139;
																							} else {
																								(v598, v599, v600, v601) = (v630, v583, v626, v627);
																								break 'b136;
																							}
																						} else {
																							(v598, v599, v600, v601) = (v630, v583, v626, v627);
																							break 'b136;
																						}
																					} else {
																						(v598, v599, v600, v601) = (v630, v583, v626, v627);
																						break 'b136;
																					}
																				}
																			} else {
																				(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																				break 'b136;
																			}
																		} else {
																			(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																			break 'b136;
																		}
																	}
																	v602 = bic_r(v551, v242);
																	v604 = lt64(v598, v519);
																	v605 = and_r(v602, v604);
																	v606 = bsl_w(v605, v598, v519);
																	v607 = bsl_r(v605, splat(v515 as u32), v520);
																	(v560, v561, v562, v563, v564) = (v599, v600, v601, v606, v607);
																	break 'b133;
																} else {
																	(v560, v561, v562, v563, v564) = (v516, v517, v518, v519, v520);
																	break 'b133;
																}
															}
															v565 = bic_r(v514, v242);
															v566 = any(&v565);
															if v566 {
																v643 = v515.wrapping_add(1u32);
																if v566 {
																	if ((v643 < 3u32)) {
																		(v514, v515, v516, v517, v518, v519, v520) = (v565, v643, v560, v561, v562, v563, v564);
																		continue 'l112;
																	} else {
																		(v523, v524, v525, v526) = (v564, v560, v561, v562);
																		break 'b113;
																	}
																} else {
																	(v523, v524, v525, v526) = (v564, v560, v561, v562);
																	break 'b113;
																}
															} else {
																(v523, v524, v525, v526) = (v564, v560, v561, v562);
																break 'b113;
															}
														}
													} else {
														(v523, v524, v525, v526) = (splat(3u32 as u32), v248, v249, v250);
														break 'b113;
													}
												}
												v527 = bic_r(v236, v242);
												v528 = any(&v527);
												if v528 {
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v652 = (((v362 as u64)) as *const u32).read_unaligned();
													v653 = (((v364 as u64)) as *const u32).read_unaligned();
													v659 = v652.wrapping_add(v237.wrapping_mul(v653).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v660 = bsl_r(v527, splat(v659 as u32), v251);
													v661 = v659;
													v665 = (((v51.wrapping_add(((v661.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v666 = (v665 != 0u32);
													v667 = clt_r(v523, splat(3u32 as u32));
													v668 = ceq_r(v523, splat(1u32 as u32));
													v674 = and_r(v667, ceq_r(and_r(and_r(v668, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 })), splat(if v666 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v675 = and_r(v527, v674);
													v676 = any(&v675);
													if v676 {
														'b126: {
															v679 = (cx.fp as u64).wrapping_add(43520);
															v682 = add64(splat64(v430 as u64), mul64(cat_w(v523, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v683 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
															v685 = (((v362 as u64)) as *const u32).read_unaligned();
															v686 = (((v364 as u64)) as *const u32).read_unaligned();
															v693 = bsl_r(v675, add_r(splat(v685 as u32), mul_r(add_r(splat(v237.wrapping_mul(v686).wrapping_add(0u32).wrapping_mul(6u32) as u32), v683), splat(128u32 as u32))), v252);
															v694 = (words1(v693)[first(&v675) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v51, v694);
															core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
															id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v374, 4294967295u32);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v378);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
															core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															v702 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v386 as u64) as *const u8, (v702 as u64) as *mut u8, 64);
															core::ptr::copy((v702 as u64) as *const u8, (v679 as u64) as *mut u8, 64);
															v705 = (cx.fp as u64).wrapping_add(47616);
															v706 = v668;
															v707 = and_r(v675, v706);
															v708 = bic_r(v675, v706);
															v709 = bsl_w(v707, splat64(v679 as u64), v253);
															v710 = any(&v708);
															if v710 {
																v713 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v708, v523), 4);
																v714 = add_r(v713, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
																v716 = (((v362 as u64)) as *const u32).read_unaligned();
																v717 = (((v364 as u64)) as *const u32).read_unaligned();
																v724 = bsl_r(v708, add_r(splat(v716 as u32), mul_r(add_r(splat(v237.wrapping_mul(v717).wrapping_add(0u32).wrapping_mul(6u32) as u32), v714), splat(128u32 as u32))), v254);
																v725 = (words1(v724)[first(&v708) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v51, v725);
																core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
																id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v374, 4294967295u32);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v378);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
																core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																v733 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v386 as u64) as *const u8, (v733 as u64) as *mut u8, 64);
																v735 = bsl_w(v708, splat64(v733 as u64), v709);
																(v738, v739) = (v735, v724);
																break 'b126;
															} else {
																(v738, v739) = (v709, v254);
																break 'b126;
															}
														}
														{ let f = l64(v738); core::ptr::copy(f[first(&v675) & 7] as *const u8, (v705 as u64) as *mut u8, 64); }
														v742 = (words1(cne_r(v523, splat(1u32 as u32)))[first(&v675) & 7] != 0);
														v743 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v679, v705, v742);
														v744 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v359, v359, false);
														if ((v743 < v744)) {
															core::ptr::copy((v679 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
															core::ptr::copy((v705 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
															v750 = bsl_r(v708, splat(18u32 as u32), bsl_r(v707, splat(0u32 as u32), v255));
															v751 = (words1(v750)[first(&v675) & 7] as u32);
															v752 = bsl_r(v675, splat(v751 as u32), splat(0u32 as u32));
															v754 = ceq_r(v523, splat(0u32 as u32));
															v755 = and_r(v675, v754);
															v756 = bic_r(v675, v754);
															v758 = bsl_r(v756, splat(1u32 as u32), bsl_r(v755, splat(0u32 as u32), v256));
															v759 = (words1(v758)[first(&v675) & 7] as u32);
															v760 = bsl_r(v675, splat(v759 as u32), splat(0u32 as u32));
															v761 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															v762 = bsl_r(v675, v761, splat(0u32 as u32));
															v763 = bsl_r(v707, splat(0u32 as u32), v257);
															v764 = ld_u32(base_on(&v708, 0u64.wrapping_add((v430 as u64))), ix_on(v708, v523), 4);
															v766 = bsl_r(v708, add_r(v764, splat(1u32 as u32)), v763);
															v767 = (words1(v766)[first(&v675) & 7] as u32);
															v768 = bsl_r(v675, splat(v767 as u32), splat(0u32 as u32));
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, v752, v760, v762, v768, v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v750, v758, v766);
															break 'b59;
														} else {
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v255, v256, v257);
															break 'b59;
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v252, v253, v254, v255, v256, v257);
														break 'b59;
													}
												} else {
													(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v251, v252, v253, v254, v255, v256, v257);
													break 'b59;
												}
											} else {
												(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
												break 'b59;
											}
										} else {
											(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
											break 'b59;
										}
									} else {
										(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
										break 'b59;
									}
								}
								v491 = any(&v473);
								if v491 {
									(((a1.wrapping_add(((v259.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v474)[last(&v473)] as u32));
									(((a1.wrapping_add(((v259.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v475)[last(&v473)] as u32));
									v779 = v259.wrapping_add(8u32);
									v780 = (words1(v476)[first(&v473) & 7] as u32);
									v781 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v473, a1, v50, v779, v391, 0u32, v237, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 1]));
									v784 = and_r(v473, v783);
									v785 = orr_r(v242, v784);
									v786 = bic_r(v473, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v474, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v796 = v259.wrapping_add(72u32);
												v797 = (words1(v477)[first(&v792) & 7] as u32);
												v798 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v796, v393, 0u32, v237, v797, 0u32, a2);
												v800 = bsl_r(v792, ceq_r(v798, R([vdupq_n_u32(0); 1])), v790);
												v803 = v800;
												break 'b100;
											} else {
												v803 = v790;
												break 'b100;
											}
										}
										v804 = v803;
										v805 = and_r(v786, v804);
										v806 = orr_r(v785, v805);
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v806, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									} else {
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v785, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									}
								} else {
									(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
									break 'b49;
								}
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						}
					}
					v288 = bic_r(v236, v268);
					v289 = any(&v288);
					if v289 {
						v808 = v237.wrapping_add(1u32);
						if v289 {
							if ((v808 < v59)) {
								(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v288, v808, v269, v270, v271, v272, v268, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287);
								continue 'l18;
							} else {
								v262 = v268;
								break 'b19;
							}
						} else {
							v262 = v268;
							break 'b19;
						}
					} else {
						v262 = v268;
						break 'b19;
					}
				}
			} else {
				v262 = v20;
				break 'b19;
			}
		}
		v263 = bic_r(v9, v262);
		v264 = any(&v263);
		if v264 {
			if v264 {
				if v73 {
					(v818, v819, v820, v821, v822, v823) = (v263, 0u32, splat(v19 as u32), v262, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v825 = v150.wrapping_add(v819.wrapping_mul(200u32));
							v826 = v825.wrapping_add(8u32);
							v827 = (cx.fp as u64).wrapping_add(57344);
							if any(&v818) { core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104); }
							v829 = (cx.fp as u64).wrapping_add(57392);
							v830 = (((base_on(&v818, (v829 as u64)) as u64)) as *const u32).read_unaligned();
							v831 = 2u32.wrapping_mul(v819);
							v834 = v830.wrapping_add(v831.wrapping_add(0u32).wrapping_mul(128u32));
							v835 = bsl_r(v818, splat(v834 as u32), v820);
							v836 = v834;
							v837 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v836);
							v839 = (cx.fp as u64).wrapping_add(76288);
							if any(&v818) { core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88); }
							v841 = (cx.fp as u64).wrapping_add(59904);
							id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
							v843 = (cx.fp as u64).wrapping_add(88064);
							if any(&v818) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248); }
							v845 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
							v847 = (cx.fp as u64).wrapping_add(85504);
							if any(&v818) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64); }
							v849 = (cx.fp as u64).wrapping_add(70656);
							if any(&v818) { core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v851 = (cx.fp as u64).wrapping_add(13312);
							if any(&v818) { core::ptr::copy((v849 as u64) as *const u8, (v851 as u64) as *mut u8, 64); }
							v853 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v826, v851, 1u32, v819, 0u32, 0u32, a2);
							if ((!v853)) {
								v860 = orr_r(v821, v818);
								(v864, v865, v866) = (v860, v822, v823);
								break 'b86;
							} else {
								v862 = any(&v818);
								if v862 {
									v870 = v825.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
									v872 = (((v829 as u64)) as *const u32).read_unaligned();
									v875 = v872.wrapping_add(v831.wrapping_add(1u32).wrapping_mul(128u32));
									v876 = bsl_r(v818, splat(v875 as u32), v822);
									v877 = v875;
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v877);
									core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
									core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									v885 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v849 as u64) as *const u8, (v885 as u64) as *mut u8, 64);
									v887 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v870, v885, 1u32, v819, 1u32, 0u32, a2);
									if ((!v887)) {
										v891 = orr_r(v821, v818);
										(v864, v865, v866) = (v891, v876, v823);
										break 'b86;
									} else {
										if v862 {
											v894 = v825.wrapping_add(136u32);
											v896 = v59.wrapping_add(v65).wrapping_add(v819);
											core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
											v898 = (cx.fp as u64).wrapping_add(57384);
											v899 = (((v898 as u64)) as *const u32).read_unaligned();
											v900 = (cx.fp as u64).wrapping_add(57440);
											v901 = (((v900 as u64)) as *const u32).read_unaligned();
											v907 = v899.wrapping_add(v896.wrapping_mul(v901).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v908 = bsl_r(v818, splat(v907 as u32), v823);
											v909 = v907;
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v909);
											core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
											id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
											core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											v917 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v849 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
											v919 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v894, v917, 0u32, v896, 0u32, 0u32, a2);
											if ((!v919)) {
												v923 = orr_r(v821, v818);
												(v864, v865, v866) = (v923, v876, v908);
												break 'b86;
											} else {
												(v864, v865, v866) = (v821, v876, v908);
												break 'b86;
											}
										} else {
											(v864, v865, v866) = (v821, v876, v823);
											break 'b86;
										}
									}
								} else {
									(v864, v865, v866) = (v821, v822, v823);
									break 'b86;
								}
							}
						}
						v867 = bic_r(v818, v864);
						v868 = any(&v867);
						if v868 {
							v926 = v819.wrapping_add(1u32);
							if v868 {
								if ((v926 < v55)) {
									(v818, v819, v820, v821, v822, v823) = (v867, v926, v835, v864, v865, v866);
									continue 'l62;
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
	}
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7a738cacba2d8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v66: i64;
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
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: i64;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v241: R<1>;
	let mut v238: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v262: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v274: u32;
	let mut v216: u32;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v288: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v254: u32;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v301: R<1>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v338: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v326: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v365: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: u32;
	let mut v393: u32;
	let mut v398: bool;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v652: u64;
	let mut v653: u64;
	let mut v438: R<1>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v511: u64;
	let mut v512: u64;
	let mut v513: u32;
	let mut v522: u32;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v529: u32;
	let mut v580: R<2>;
	let mut v582: u64;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v597: bool;
	let mut v644: u32;
	let mut v601: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v612: u32;
	let mut v613: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v624: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v633: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 1]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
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
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						if v106 {
							v191 = v158.wrapping_add(328u64);
							v192 = (((v191 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v192 as u32)))) {
								(v164, v165, v166, v167) = (0u32, splat64(v66 as u64), splat(v50 as u32), splat(v50 as u32));
								'l25: loop {
									'b32: {
										v172 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v173 = bsl_w(v105, splat64(v172 as u64), v165);
										v175 = (words1((lo::<1, 2>(v173)))[first(&v105) & 7] as u32);
										v176 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v105, 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v179 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v181 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v183 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = (l64(v176)[first(&v105) & 7] as u64);
										v186 = i1c7243f7690ec0d3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v105, v155, v175, 0u32, v185);
										v187 = bsl_r(v105, splat(v186 as u32), v166);
										v188 = v186;
										if ((v188 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v188 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v207 = v155.wrapping_add(((v188.wrapping_add(8u32) as u64)));
												v208 = v155.wrapping_add(376u64);
												v209 = (((v208 as u64)) as *const u64).read_unaligned();
												(((v207 as u64)) as *mut u32).write_unaligned(((v209 as u32)));
												(((v208 as u64)) as *mut u64).write_unaligned(((v188 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v216 = v164.wrapping_add(1u32);
										if v106 {
											v219 = (((v191 as u64)) as *const u64).read_unaligned();
											v220 = (v219 as u32);
											v221 = bsl_r(v105, splat(v220 as u32), v167);
											v222 = v220;
											if ((v216 < v222)) {
												(v164, v165, v166, v167) = (v216, v173, v187, v221);
												continue 'l25;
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
				v162 = any(&v17);
				if v162 {
					'b31: {
						if v162 {
							(v231, v232, v233) = (v17, 0u32, v52);
							'l30: loop {
								'b41: {
									v238 = (((base_on(&v231, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v232)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v238 == 4294967295u32)) {
										v247 = orr_r(v233, v231);
										v250 = v247;
										break 'b41;
									} else {
										v250 = v233;
										break 'b41;
									}
								}
								v251 = bic_r(v231, v250);
								v252 = any(&v251);
								if v252 {
									v254 = v232.wrapping_add(1u32);
									if v252 {
										if ((v254 < 8u32)) {
											(v231, v232, v233) = (v251, v254, v250);
											continue 'l30;
										} else {
											v241 = v250;
											break 'b31;
										}
									} else {
										v241 = v250;
										break 'b31;
									}
								} else {
									v241 = v250;
									break 'b31;
								}
							}
						} else {
							v241 = v52;
							break 'b31;
						}
					}
					v242 = bic_r(v17, v241);
					v243 = any(&v242);
					if v243 {
						'b50: {
							v262 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v262 as u64) as *mut u8, 176);
							v264 = (((v93 as u64)) as *const u64).read_unaligned();
							v266 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v242, v262, ((v264 as u32)));
							v268 = (((v266.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v269 = (v268 as u32);
							v274 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v269)) as u64))) as u64)) as *const u32).read_unaligned();
							if v243 {
								if ((0u32 < v269)) {
									(v277, v278, v279, v280, v281) = (v242, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
									'l55: loop {
										'b63: {
											v282 = add_r(splat(v278 as u32), a30);
											v283 = clt_r(v282, splat(v269 as u32));
											v284 = v283;
											v285 = and_r(v277, v284);
											v286 = any(&v285);
											if v286 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v282), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v285, v301), 1);
												v306 = bsl_w(v285, v304, v279);
												v308 = i3d41df3ed348ff30(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v155, (lo::<1, 2>(v306)));
												v310 = bsl_r(v285, ceq_r(v308, splat(4294967295u32 as u32)), v283);
												(v313, v314) = (v310, v306);
												break 'b63;
											} else {
												(v313, v314) = (v283, v279);
												break 'b63;
											}
										}
										v315 = v313;
										v316 = and_r(v277, v315);
										v317 = bic_r(v277, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v280));
										v320 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v277, v319, a30, a31, a27);
										v322 = if any(&v277) { v281.wrapping_add(v320) } else { v281 };
										v323 = bic_r(v277, v241);
										v324 = any(&v323);
										if v324 {
											v326 = v278.wrapping_add(a31);
											if v324 {
												if ((v326 < v269)) {
													(v277, v278, v279, v280, v281) = (v323, v326, v314, v319, v322);
													continue 'l55;
												} else {
													v288 = v322;
													break 'b50;
												}
											} else {
												v288 = v322;
												break 'b50;
											}
										} else {
											v288 = v322;
											break 'b50;
										}
									}
								} else {
									v288 = 0u32;
									break 'b50;
								}
							} else {
								v288 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v289 = bic_r(v242, v241);
							v290 = and_r(v289, v104);
							v291 = any(&v290);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v288);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v338 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							if v291 {
								v341 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v290, v155, v338);
								v342 = bsl_r(v290, splat(v341 as u32), splat(0u32 as u32));
								v345 = v342;
								break 'b68;
							} else {
								v345 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v290)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v351 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							v353 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v338);
							v355 = (((base_on(&v289, (v155.wrapping_add(360u64) as u64)) as u64)) as *const u64).read_unaligned();
							v356 = (v355 as u32);
							if ((v356 == 0u32)) {
								v365 = 0u32;
								break 'b78;
							} else {
								v363 = (((base_on(&v289, (v155.wrapping_add(((v356.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v365 = v363;
								break 'b78;
							}
						}
						'b81: {
							if ((v353 != v365)) {
								v369 = 32u32.wrapping_add(4u32.wrapping_mul(v353));
								v372 = v369;
								break 'b81;
							} else {
								v372 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v373 = v155.wrapping_add(352u64);
							v374 = (((base_on(&v289, (v373 as u64)) as u64)) as *const u64).read_unaligned();
							v375 = 384u64.wrapping_add(v374);
							v377 = v375.wrapping_add(((v372 as u64)));
							v378 = v338.wrapping_sub(v351);
							v382 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v101, 12u32, v377.wrapping_add((((v378 as u64)).wrapping_mul(64u64))));
							if v382 {
								v386 = 1u32;
								break 'b84;
							} else {
								v386 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v387 = ie50a4205d2621137(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v386, a30, a31, a27);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v387);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v393 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
						if ((v393 == 0u32)) {
							return ;
						} else {
							v398 = any(&v289);
							if v398 {
								'b94: {
									if ((v372 != 0u32)) {
										ibcb25e30945c8ec0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v353, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v406 = (((v373 as u64)) as *const u64).read_unaligned();
									v408 = 384u32.wrapping_add(((v406 as u32)));
									if v398 {
										if ((0u32 < v269)) {
											(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v289, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v420 = add_r(splat(v411 as u32), a30);
													v421 = clt_r(v420, splat(v269 as u32));
													v422 = v421;
													v423 = and_r(v410, v422);
													v424 = any(&v423);
													if v424 {
														v438 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v420), splat(0u32 as u32))));
														v441 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v423, v438), 1);
														v443 = bsl_w(v423, v441, v412);
														v445 = bsl_r(v423, (lo::<1, 2>(v443)), splat(0u32 as u32));
														v446 = i3d41df3ed348ff30(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v423, v155, v445);
														v447 = bsl_r(v423, v446, splat(4294967295u32 as u32));
														v449 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v420));
														v452 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v423, v449), 1);
														v453 = bsl_r(v423, v452, splat(0u32 as u32));
														(v456, v457, v458, v459) = (v447, v453, v445, v443);
														break 'b107;
													} else {
														(v456, v457, v458, v459) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v412);
														break 'b107;
													}
												}
												'b111: {
													v461 = and_r(v421, ceq_r(v456, splat(4294967295u32 as u32)));
													v462 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v463 = v461;
													v464 = and_r(v410, v463);
													v465 = bic_r(v410, v463);
													v467 = bsl_r(v465, splat(0u32 as u32), bsl_r(v464, splat(1u32 as u32), v413));
													v468 = fla((cx.fp as u64).wrapping_add(26880), 8);
													ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v467, a30, a31, a27);
													v470 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v410, 8);
													v473 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v474 = fla((cx.fp as u64).wrapping_add(27392), 8);
													ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v457, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v410, 8);
													v479 = clt_r(v414, splat(v351 as u32));
													v480 = and_r(v410, v479);
													v481 = bic_r(v410, v479);
													v482 = sub_r(splat(v351 as u32), v414);
													v483 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v484 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v486 = clt_r(v482, v484);
													v487 = and_r(v480, v486);
													v488 = bic_r(v480, v486);
													v489 = bsl_r(v487, v482, v415);
													v490 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v491 = bsl_r(v488, v490, v489);
													v493 = bsl_r(v481, splat(0u32 as u32), bsl_r(v480, v491, v416));
													v494 = and_r(v410, v104);
													v495 = any(&v494);
													if v495 {
														(v501, v502) = (v494, 0u32);
														'l110: loop {
															v503 = any(&v501);
															if v503 {
																v506 = clt_r(splat(v502 as u32), v493);
																v507 = and_r(v501, v506);
																v508 = any(&v507);
																if v508 {
																	v511 = v155.wrapping_add(376u64);
																	v512 = (((v511 as u64)) as *const u64).read_unaligned();
																	v513 = (v512 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v502) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v513);
																	v522 = (((v155.wrapping_add(((v513.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v511 as u64)) as *mut u64).write_unaligned(((v522 as u64)));
																	v525 = bic_r(v507, v241);
																	v526 = any(&v525);
																	if v526 {
																		v529 = v502.wrapping_add(1u32);
																		(v501, v502) = (v525, v529);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v424 {
														'b124: {
															v532 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v533 = add_r(v414, v532);
															v535 = cne_r(v456, splat(4294967295u32 as u32));
															v536 = and_r(v423, v535);
															v537 = bic_r(v423, v535);
															v538 = bsl_r(v536, v456, v417);
															v540 = clt_r(v533, splat(v351 as u32));
															v541 = and_r(v537, v540);
															v542 = bic_r(v537, v540);
															v543 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v544 = add_r(splat(1u32 as u32), v543);
															v548 = ld_u32(base_on(&v541, 0u64.wrapping_add((a28 as u64))), ix_on(v541, v544), 4);
															v549 = bsl_r(v541, v548, v418);
															v553 = bsl_r(v542, add_r(splat(v408 as u32), mul_r(sub_r(v533, splat(v351 as u32)), splat(64u32 as u32))), v549);
															v554 = bsl_r(v537, v553, v538);
															v555 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v556 = add_r(v419, v555);
															v557 = add_r(v554, splat(4u32 as u32));
															{ let i = words1(v557); stj_u32(v423, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v424 {
																(v576, v577) = (v423, 0u32);
																'l123: loop {
																	v580 = add64(add64(splat64(v155 as u64), cat_w(v554, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v582 = (2u32.wrapping_mul(v577) as u64);
																	{ let i = words1(v554); stj_u16(v576, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v582 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = bic_r(v576, v241);
																	v586 = any(&v585);
																	if v586 {
																		v601 = v577.wrapping_add(1u32);
																		if v586 {
																			if ((v601 < 4u32)) {
																				(v576, v577) = (v585, v601);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v588 = bic_r(v423, v241);
															v589 = add_r(v554, splat(24u32 as u32));
															{ let i = words1(v589); stj_u32(v588, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v593 = add_r(v554, splat(28u32 as u32));
															{ let i = words1(v593); stj_u32(v588, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v597 = any(&v588);
															if v597 {
																(v609, v610) = (v588, 0u32);
																'l135: loop {
																	v611 = add_r(v554, splat(32u32 as u32));
																	v612 = 4u32.wrapping_mul(v610);
																	v613 = add_r(v611, splat(v612 as u32));
																	v615 = add64(splat64(v155 as u64), cat_w(v613, R([vdupq_n_u32(0); 1])));
																	v617 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, add_r(v556, v457), v610);
																	v618 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, v556, v610);
																	{ let i = words1(v613); stj_u32(v609, sub_r(v617, v618), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v621 = bic_r(v609, v241);
																	v622 = any(&v621);
																	if v622 {
																		v633 = v610.wrapping_add(1u32);
																		if v622 {
																			if ((v633 < 8u32)) {
																				(v609, v610) = (v621, v633);
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														v624 = bic_r(v588, v241);
														{ let i = words1(v554); stj_u32(v624, v458, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v628 = and_r(v624, v463);
														v629 = any(&v628);
														if v629 {
															ib87656e119cfe087(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v628, v155, v554);
															(v563, v564) = (v554, v553);
															break 'b120;
														} else {
															(v563, v564) = (v554, v553);
															break 'b120;
														}
													} else {
														(v563, v564) = (v417, v418);
														break 'b120;
													}
												}
												v565 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v567 = bsl_r(v410, add_r(v414, v565), v414);
												v568 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v569 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v571 = bsl_r(v410, add_r(v419, v569), v419);
												v573 = bic_r(v410, v241);
												v574 = any(&v573);
												if v574 {
													v644 = v411.wrapping_add(a31);
													if v574 {
														if ((v644 < v269)) {
															(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v573, v644, v459, v467, v567, v491, v493, v563, v564, v571);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								v426 = bic_r(v289, v241);
								v427 = and_r(v426, v104);
								v428 = any(&v427);
								if v428 {
									v652 = v155.wrapping_add(368u64);
									v653 = (((v652 as u64)) as *const u64).read_unaligned();
									(((v652 as u64)) as *mut u64).write_unaligned(v653.wrapping_add(((v338 as u64))));
									if ((v338 > v351)) {
										(((v373 as u64)) as *mut u64).write_unaligned(((v408.wrapping_add(v378.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b91373c10531201(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i5a9f8b0602ad00a1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ieb96187148694f99(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i95ed6c19e1e33802(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ba085f6777204e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i81dfa5c31c2069ad(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbd5bd2ace322ac(cx: Cx) {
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
	i6c6a0af7306986f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be9c668b532b881(cx: Cx) {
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
	iaf5a47e791aac97a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}


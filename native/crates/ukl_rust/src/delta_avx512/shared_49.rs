//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a82571221c34b0(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i4cbf9e5a828a700a(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(34816);
								id11e73bba8df579b(cx, fp.wrapping_add(46592), v114, v145, v141, v144, true);
								v149 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 216);
								v152 = (((v147.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v114, splat(v152 as u32), v84);
								v154 = fla((fp as u64).wrapping_add(41728), 64);
								v155 = v141.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = if157af20bb01d583(cx, fp.wrapping_add(46592), v114, v145, v156);
								v158 = v152;
								v159 = (fp as u64).wrapping_add(43776);
								ied4c8e84d0501ad2(cx, fp.wrapping_add(46592), v114, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								cpy(at((fp as u64).wrapping_add(41728), iota(0), 64), [(v159 as u64); 16], &v114, 64);
								v164 = (((v155 as u64)) as *const u32).read_unaligned();
								v165 = if157af20bb01d583(cx, fp.wrapping_add(46592), v114, v145, v164);
								(v168, v169) = (v158, v153);
								break 'b25;
							} else {
								(v168, v169) = (v45, v84);
								break 'b25;
							}
						}
						v171 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v168 as u32)))[first(&v62) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v62, v91, v171);
						if v63 {
							v174 = v83.wrapping_add(1u32);
							if v63 {
								if ((v174 < v48)) {
									(v83, v84) = (v174, v169);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1bec80af5f08ef6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, v8);
			'l3: loop {
				'b7: {
					v14 = v11.wrapping_add(v12).checked_div(2u32).unwrap_or(0);
					v15 = i49248f2e81c212a7(cx, fp.wrapping_add(2048), v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v12);
						break 'b7;
					} else {
						(v25, v26) = (v11, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v11, v12) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1cbd780e33560d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v178: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v180: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v181: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v199: R<1>;
	let mut v206: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v208: R<1>;
	let mut v315: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v285: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i3130ba343f345636(cx, fp.wrapping_add(37376), v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 368);
						v144 = fla((fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 15] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							iddb55847c29fc08b(cx, fp.wrapping_add(37376), v28, a0, a5);
							v153 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						} else {
							i75147776b7ae9912(cx, fp.wrapping_add(37376), v28, v145, a5);
							v157 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v28, 368);
					v161 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 368);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v173 = i5690adb4d65f4322(cx, fp.wrapping_add(37376), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 1]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
																	v252 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v236, a0, v244, a2, a5, v176, and_r(R([{ let r = 0usize; vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 1]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = iefc0b7f40ad5766a(cx, fp.wrapping_add(37376), v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = i5690adb4d65f4322(cx, fp.wrapping_add(37376), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1e4304c29e628e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: i64;
	let mut v68: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	'b3: {
		v1 = k;
		v14 = add64(a0, splat64(180u64 as u64));
		v15 = lda_u32(v14, v1);
		v16 = iff9d6ef898d97130(cx, fp.wrapping_add(27136), v1, a0, v15, a4);
		v17 = fla((fp as u64).wrapping_add(23808), 80);
		v18 = (l64(a0)[first(&v1) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i1d472cdadba40591(cx, fp.wrapping_add(27136), v1, a0, v16);
			v25 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b3;
		} else {
			i2396c7b44d56350e(cx, fp.wrapping_add(27136), v1, v18, v16);
			v29 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b3;
		}
	}
	'b6: {
		v32 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(27136), v1, v17, a4, splat(2u32 as u32));
		v33 = lda_u32(v14, v1);
		v34 = iff9d6ef898d97130(cx, fp.wrapping_add(27136), v1, a0, v33, a4);
		if v22 {
			i1d472cdadba40591(cx, fp.wrapping_add(27136), v1, a0, v34);
			v37 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b6;
		} else {
			i2396c7b44d56350e(cx, fp.wrapping_add(27136), v1, v18, v34);
			v41 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b6;
		}
	}
	'b11: {
		v44 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(27136), v1, v17, a4, splat(3u32 as u32));
		v45 = add_r(a5, splat(1u32 as u32));
		v46 = icc28323ecb52073e(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v32, v44);
		v47 = ceq_r(v45, v46);
		v48 = v47;
		v49 = and_r(v1, v48);
		v50 = any(&v49);
		if v50 {
			'b12: {
				v52 = lda_u32(v14, v49);
				v53 = iff9d6ef898d97130(cx, fp.wrapping_add(19456), v49, a0, v52, a4);
				v54 = fla((fp as u64).wrapping_add(16128), 80);
				v55 = (l64(a0)[first(&v49) & 15] as u64);
				v57 = eq64(a0, splat64(v55 as u64));
				v58 = bic_r(v49, v57);
				v59 = any(&v58);
				if v59 {
					i1d472cdadba40591(cx, fp.wrapping_add(19456), v49, a0, v53);
					v71 = fla((fp as u64).wrapping_add(28160), 80);
					cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v49, 80);
					break 'b12;
				} else {
					i2396c7b44d56350e(cx, fp.wrapping_add(19456), v49, v55, v53);
					v75 = fla((fp as u64).wrapping_add(28160), 80);
					cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v49, 80);
					break 'b12;
				}
			}
			v78 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(19456), v49, v54, a4, splat(4u32 as u32));
			v80 = lda_u32_o(add64(a1, splat64(440u64 as u64)), v49);
			v83 = bsl_r(v49, eq64(v78, cat_w(v80, R([vdupq_n_u32(0); 1]))), v47);
			v62 = v83;
			break 'b11;
		} else {
			v62 = v47;
			break 'b11;
		}
	}
	v63 = v62;
	v64 = bic_r(v1, v63);
	v65 = ((-1i64 as i32) as i64);
	v68 = i8d8fc4ebc4c5ce5c(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v32, v44, bsl_w(v64, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v65 as u64)));
	return v68;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1f900911c583390(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v97: u32;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<1>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = if157af20bb01d583(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = i5221bb426dddd886(cx, fp.wrapping_add(4096), v88, a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = i5221bb426dddd886(cx, fp.wrapping_add(4096), v88, a0, v134);
													v137 = if2b98c307ce79191(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = if2b98c307ce79191(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = ia52996a63c6bf5dc(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, ((v126 as u64)));
							v130 = idbbfc90c15da6bff(cx, fp.wrapping_add(4096), v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `po_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22c16308ef82e01(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v22: R<1>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v12 = i06a9f006513ed901(cx, fp.wrapping_add(10752), v3, a0, a1, splat(a2 as u32));
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((fp as u64).wrapping_add(9984) as u64); st64n((fp as u64).wrapping_add(9984) as u64, bsl_w(v27, splat64((0i64 as i64) as u64), o)); }
					v33 = i8aa2a3e2a2e04bec(cx, fp.wrapping_add(10752), v27, a0, a1, splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(9984) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `pl_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia23f9a911fc59e77(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	v0 = k;
	v23 = fla((fp as u64).wrapping_add(8192), 216);
	cpy(at((fp as u64).wrapping_add(8192), iota(0), 216), l64(a0), &v0, 176);
	v25 = lda_u64(a1, v0);
	v27 = eq64(v25, splat64(18446744073709551615u64 as u64));
	v28 = bic_r(v0, v27);
	v30 = bsl_r(v28, (lo::<1, 2>(v25)), splat(4294967295u32 as u32));
	v32 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
	v35 = bic_r(v0, v34);
	v37 = bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32));
	v39 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v41 = eq64(v39, splat64(18446744073709551615u64 as u64));
	v42 = bic_r(v0, v41);
	v44 = bsl_r(v42, (lo::<1, 2>(v39)), splat(4294967295u32 as u32));
	v46 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v48 = eq64(v46, splat64(18446744073709551615u64 as u64));
	v49 = bic_r(v0, v48);
	v51 = bsl_r(v49, (lo::<1, 2>(v46)), splat(4294967295u32 as u32));
	v53 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v55 = eq64(v53, splat64(18446744073709551615u64 as u64));
	v56 = bic_r(v0, v55);
	v58 = bsl_r(v56, (lo::<1, 2>(v53)), splat(4294967295u32 as u32));
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	v65 = bsl_r(v63, (lo::<1, 2>(v60)), splat(4294967295u32 as u32));
	v67 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v69 = eq64(v67, splat64(18446744073709551615u64 as u64));
	v70 = bic_r(v0, v69);
	v72 = bsl_r(v70, (lo::<1, 2>(v67)), splat(4294967295u32 as u32));
	v74 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v76 = eq64(v74, splat64(18446744073709551615u64 as u64));
	v77 = bic_r(v0, v76);
	v79 = bsl_r(v77, (lo::<1, 2>(v74)), splat(4294967295u32 as u32));
	v81 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v83 = eq64(v81, splat64(18446744073709551615u64 as u64));
	v84 = bic_r(v0, v83);
	v86 = bsl_r(v84, (lo::<1, 2>(v81)), splat(4294967295u32 as u32));
	v87 = fla((fp as u64).wrapping_add(15360), 216);
	v88 = add64(v87, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(8192).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, v30, |j| (((fp as u64).wrapping_add(15360).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v37, |j| (((fp as u64).wrapping_add(15360).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v44, |j| (((fp as u64).wrapping_add(15360).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v51, |j| (((fp as u64).wrapping_add(15360).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(15360).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v65, |j| (((fp as u64).wrapping_add(15360).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v72, |j| (((fp as u64).wrapping_add(15360).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v79, |j| (((fp as u64).wrapping_add(15360).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v86, |j| (((fp as u64).wrapping_add(15360).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24cf668cc40d517(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v194: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<2>;
	let mut v197: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v175: R<1>;
	v4 = k;
	v182 = fla((fp as u64).wrapping_add(0), 4);
	v183 = (fp as u64).wrapping_add(0);
	v184 = a2.wrapping_sub(v183);
	v185 = add64(v182, splat64(v184 as u64));
	v186 = fla((fp as u64).wrapping_add(0), 4);
	v187 = (fp as u64).wrapping_add(0);
	v188 = a3.wrapping_sub(v187);
	v189 = add64(v186, splat64(v188 as u64));
	v190 = fla((fp as u64).wrapping_add(0), 4);
	v191 = (fp as u64).wrapping_add(0);
	v192 = a4.wrapping_sub(v191);
	v193 = add64(v190, splat64(v192 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v194 = (fp as u64).wrapping_add(10240);
									v73 = i66905f74ae1b0d38(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = ife980c94e07b2e81(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									'b22: {
										v103 = fla((fp as u64).wrapping_add(10496), 4);
										v197 = (fp as u64).wrapping_add(10496);
										v104 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v105 = fla((fp as u64).wrapping_add(12032), 4);
										v106 = (l64(a0)[first(&v100) & 15] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 15] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											i74944e976210862d(cx, fp.wrapping_add(14336), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											i65c95b853f33ec93(cx, fp.wrapping_add(14336), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(12032), &v100, 48);
									v128 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v130 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v131 = bsl_w(v100, v128, v31);
									v132 = bsl_r(v100, v130, v32);
									v134 = ceq_r(v132, splat(0u32 as u32));
									v135 = and_r(v100, v134);
									v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v33);
									v137 = orr_r(v30, v135);
									v138 = bic_r(v100, v98);
									v139 = bic_r(v138, v137);
									v140 = any(&v139);
									if v140 {
										'b27: {
											v142 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v143 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v144 = ie3fe82118edbd552(cx, fp.wrapping_add(14336), v139, v197, v142, v143);
											{ let v: R<2> = v144; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v146 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v147 = ge64(splat64(4294967295u64 as u64), v146);
											v150 = and_r(v147, ge64(splat64(4294967295u64 as u64), v131));
											v151 = and_r(v139, v150);
											v153 = shr64(mul64(v146, v131), (16u64 as u32) % 64);
											v154 = bic_r(v139, v98);
											v155 = bic_r(v154, v151);
											v156 = any(&v155);
											if v156 {
												v160 = ge64(v146, v131);
												v161 = bic_r(v155, v160);
												v162 = bsl_w(v161, v131, v146);
												v163 = bsl_w(v161, v146, v131);
												v165 = ibf4c80cc9448a805(cx, fp.wrapping_add(15872), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<2> = v169; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v172, splat64(v171 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v175 = bsl_r(v139, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v175);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v177 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v177, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia27da218afa60375(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = id7c6666eee1f38fe(cx, fp.wrapping_add(7168), v18, a0, a1, v25);
				v27 = id7c6666eee1f38fe(cx, fp.wrapping_add(7168), v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2850aa507ff33ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: i32;
	let mut v21: bool;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = true;
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = i65118069ad67b7a2(cx, fp.wrapping_add(3584), v1, v11, v15);
			if v16 {
				v20 = i0bf275b01476bd98(cx, fp.wrapping_add(3584), v1, v11, v15);
				v21 = (v20 > (0i64 as i32));
				v18 = v21;
				break 'b3;
			} else {
				v18 = v16;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2c748a6a609db66(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v745: R<2>;
	let mut v746: u64;
	let mut v747: u64;
	let mut v748: R<2>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v200: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v158: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v258: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v270: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v234: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v591: R<2>;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<2>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v272: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v450: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v306: bool;
	let mut v472: bool;
	let mut v451: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v638: bool;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v308: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v640: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v327: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v641: R<1>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v689: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v501: R<1>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v667: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v691: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v533: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v425: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v535: R<2>;
	let mut v708: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v400: bool;
	let mut v581: R<1>;
	let mut v726: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v710: R<1>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v742: R<1>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v422: R<1>;
	'b5: {
		v7 = k;
		v745 = fla((fp as u64).wrapping_add(0), 4);
		v746 = (fp as u64).wrapping_add(0);
		v747 = a3.wrapping_sub(v746);
		v748 = add64(v745, splat64(v747 as u64));
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(({ let w0 = l64(v91); let w1 = l64(v92); let mut _o = [0u64; 16]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(({ let w0 = l64(v95); let w1 = l64(v92); let mut _o = [0u64; 16]; let mut _m = bits(&v80); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i65c55e3d3a461c0d(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v152 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v117, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92), v45, v149, a6);
								v154 = bsl_w(v117, orr_r(v108, v152), v108);
								v155 = bic_r(v117, v79);
								v156 = any(&v155);
								if v156 {
									v158 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v155, v158, v154);
									continue 'l6;
								} else {
									v111 = v154;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v162 = ceq_r(v41, splat(2u32 as u32));
				v163 = and_r(v87, v162);
				v164 = any(&v163);
				if v164 {
					v170 = ceq_r(a4, splat(0u32 as u32));
					v171 = bic_r(v163, v170);
					v172 = bsl_r(v171, v53, v45);
					v174 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v175 = cat_w(v172, R([vdupq_n_u32(0); 1]));
					v177 = lo::<1, 2>(({ let w0 = l64(v174); let w1 = l64(v175); let mut _o = [0u64; 16]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
					v178 = add64(v174, splat64(63u64 as u64));
					v180 = add64(({ let w0 = l64(v178); let w1 = l64(v175); let mut _o = [0u64; 16]; let mut _m = bits(&v163); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
					v183 = lt64(v180, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v184 = bic_r(v163, v183);
					v186 = bsl_r(v184, v57, (lo::<1, 2>(v180)));
					(v195, v196, v197) = (v163, v177, v85);
					'l17: loop {
						'b28: {
							v198 = any(&v195);
							if v198 {
								v206 = clt_r(v196, v186);
								v207 = and_r(v195, v206);
								v208 = any(&v207);
								if v208 {
									'b38: {
										v211 = i601cf7d07142c51a(cx, fp.wrapping_add(20480), v207, a0, a3, v196);
										v212 = and_r(v207, v170);
										v213 = bic_r(v207, v170);
										v214 = any(&v212);
										if v214 {
											v217 = i65c55e3d3a461c0d(cx, fp.wrapping_add(20480), v212, a0, a3, v211);
											v218 = v217;
											v220 = sub64(v218, v61);
											v223 = v220;
											break 'b38;
										} else {
											v223 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v225 = bsl_w(v213, cat_w(v211, R([vdupq_n_u32(0); 1])), v223);
									v228 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v207, mul64(cat_w(v196, R([vdupq_n_u32(0); 1])), v175), v172, v225, a6);
									v230 = bsl_w(v207, orr_r(v197, v228), v197);
									v231 = bic_r(v207, v84);
									v232 = any(&v231);
									if v232 {
										v234 = add_r(v196, splat(1u32 as u32));
										(v195, v196, v197) = (v231, v234, v230);
										continue 'l17;
									} else {
										v200 = v230;
										break 'b28;
									}
								} else {
									v200 = v197;
									break 'b28;
								}
							} else {
								v200 = v197;
								break 'b28;
							}
						}
						v201 = bic_r(v163, v84);
						v202 = bsl_w(v201, v200, v86);
						v203 = orr_r(v84, v201);
						(v189, v190, v191) = (v203, v200, v202);
						break 'b18;
					}
				} else {
					(v189, v190, v191) = (v84, v85, v86);
					break 'b18;
				}
			}
			v192 = bic_r(v87, v189);
			v193 = any(&v192);
			if v193 {
				'b37: {
					v238 = ceq_r(v41, splat(4u32 as u32));
					v239 = and_r(v192, v238);
					v240 = any(&v239);
					if v240 {
						'b40: {
							v244 = lda_u64(add64(a0, splat64(248u64 as u64)), v239);
							v246 = ceq_r(a4, splat(0u32 as u32));
							v247 = and_r(v239, v246);
							v248 = any(&v247);
							if v248 {
								v258 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v267, v268, v269) = (v247, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v270 = any(&v267);
										if v270 {
											v276 = cgt_r(sub_r(v268, v269), splat(1u32 as u32));
											v277 = and_r(v267, v276);
											v278 = any(&v277);
											if v278 {
												v282 = R([{ let r = 0usize; vshlq_u32(add_r(v269, v268).0[r], vdupq_n_s32(-1)) }]);
												v284 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v286 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v292 = lda_u64(add64(v244, cat_w(add_r(add_r(v284, mul_r(v282, v286)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v277);
												v294 = ge64(v258, v292);
												v295 = and_r(v277, v294);
												v296 = bic_r(v277, v294);
												v297 = bsl_r(v295, v282, v269);
												v298 = bsl_r(v296, v282, v268);
												v299 = bic_r(v277, v189);
												(v267, v268, v269) = (v299, v298, v297);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v272 = bic_r(v247, v189);
									(v302, v303, v304, v305) = (v272, v269, v24, v190);
									'l59: loop {
										'b76: {
											v306 = any(&v302);
											if v306 {
												v313 = clt_r(v303, v57);
												v314 = and_r(v302, v313);
												v315 = any(&v314);
												if v315 {
													'b96: {
														v319 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v321 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v323 = add_r(v319, mul_r(v303, v321));
														v327 = lda_u64(add64(v244, cat_w(add_r(v323, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v314);
														v330 = ge64(v327, add64(v258, splat64(64u64 as u64)));
														v331 = and_r(v314, v330);
														v332 = orr_r(v304, v331);
														v333 = bic_r(v314, v332);
														v334 = bic_r(v333, v189);
														v335 = any(&v334);
														if v335 {
															v340 = lda_u64(add64(v244, cat_w(v323, R([vdupq_n_u32(0); 1]))), v334);
															v344 = lda_u64(add64(v244, cat_w(add_r(v323, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v334);
															v345 = v344;
															v346 = v340;
															v347 = sub64(v345, v346);
															v348 = { let w0 = l64(v347); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v350 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v348)));
															v351 = mul_r(v303, splat(128u32 as u32));
															v352 = sub_r(v49, v351);
															v354 = clt_r(splat(128u32 as u32), v352);
															v355 = bic_r(v334, v354);
															v356 = bsl_r(v355, v352, splat(128u32 as u32));
															v358 = ceq_r(v350, splat(0u32 as u32));
															v359 = and_r(v334, v358);
															v360 = bic_r(v334, v332);
															v361 = bic_r(v360, v359);
															v362 = bic_r(v361, v189);
															v363 = any(&v362);
															if v363 {
																'b108: {
																	v369 = ge64(v327, v258);
																	v370 = bic_r(v362, v369);
																	v371 = any(&v370);
																	if v371 {
																		v374 = sub64(v258, v327);
																		v375 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																		v378 = bsl_r(v370, (lo::<1, 2>(({ let w0 = l64(v374); let w1 = l64(v375); let mut _o = [0u64; 16]; let mut _m = bits(&v370); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(0u32 as u32));
																		v381 = v378;
																		break 'b108;
																	} else {
																		v381 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v382 = add64(v258, splat64(63u64 as u64));
																v383 = sub64(v382, v327);
																v384 = cat_w(v350, R([vdupq_n_u32(0); 1]));
																v387 = add_r((lo::<1, 2>(({ let w0 = l64(v383); let w1 = l64(v384); let mut _o = [0u64; 16]; let mut _m = bits(&v362); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
																v389 = clt_r(v356, v387);
																v390 = bic_r(v362, v389);
																v391 = bsl_r(v390, v387, v356);
																v393 = lt64(v382, v327);
																v394 = and_r(v362, v393);
																v395 = bsl_r(v394, splat(0u32 as u32), v391);
																(v397, v398, v399) = (v362, v381, v305);
																'l114: loop {
																	v400 = any(&v397);
																	if v400 {
																		v403 = clt_r(v398, v395);
																		v404 = and_r(v397, v403);
																		v405 = any(&v404);
																		if v405 {
																			v409 = i65c55e3d3a461c0d(cx, fp.wrapping_add(20480), v404, a0, a3, add_r(v351, v398));
																			v411 = sub64(v409, v346);
																			v415 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v404, add64(v327, mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), v384)), v350, v411, a6);
																			v417 = bsl_w(v404, orr_r(v399, v415), v399);
																			v418 = bic_r(v404, v189);
																			v419 = any(&v418);
																			if v419 {
																				v422 = add_r(v398, splat(1u32 as u32));
																				(v397, v398, v399) = (v418, v422, v417);
																				continue 'l114;
																			} else {
																				v366 = v417;
																				break 'b96;
																			}
																		} else {
																			v366 = v399;
																			break 'b96;
																		}
																	} else {
																		v366 = v399;
																		break 'b96;
																	}
																}
															} else {
																v366 = v305;
																break 'b96;
															}
														} else {
															v366 = v305;
															break 'b96;
														}
													}
													if v335 {
														v425 = add_r(v303, splat(1u32 as u32));
														(v302, v303, v304, v305) = (v334, v425, v332, v366);
														continue 'l59;
													} else {
														v308 = v366;
														break 'b76;
													}
												} else {
													v308 = v305;
													break 'b76;
												}
											} else {
												v308 = v305;
												break 'b76;
											}
										}
										v309 = bsl_w(v272, v308, v191);
										v310 = orr_r(v189, v272);
										(v261, v262, v263) = (v310, v308, v309);
										break 'b40;
									}
								}
							} else {
								(v261, v262, v263) = (v189, v190, v191);
								break 'b40;
							}
						}
						v264 = bic_r(v239, v261);
						v265 = any(&v264);
						if v265 {
							'b61: {
								v429 = cgt_r(v45, splat(0u32 as u32));
								v430 = and_r(v264, v429);
								v431 = any(&v430);
								if v431 {
									v435 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v436 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v438 = lo::<1, 2>(({ let w0 = l64(v435); let w1 = l64(v436); let mut _o = [0u64; 16]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v439 = add64(v435, splat64(63u64 as u64));
									v441 = add64(({ let w0 = l64(v439); let w1 = l64(v436); let mut _o = [0u64; 16]; let mut _m = bits(&v430); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v444 = lt64(v441, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v445 = bic_r(v430, v444);
									v447 = bsl_r(v445, v57, (lo::<1, 2>(v441)));
									(v469, v470, v471) = (v430, v438, v262);
									'l60: loop {
										v472 = any(&v469);
										if v472 {
											v475 = clt_r(v470, v447);
											v476 = and_r(v469, v475);
											v477 = any(&v476);
											if v477 {
												v481 = mul64(cat_w(v470, R([vdupq_n_u32(0); 1])), v436);
												v483 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v485 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v490 = lda_u64(add64(v244, cat_w(add_r(v483, mul_r(v470, v485)), R([vdupq_n_u32(0); 1]))), v476);
												v491 = v490;
												v494 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v476, v481, v45, sub64(v491, v61), a6);
												v496 = bsl_w(v476, orr_r(v471, v494), v471);
												v497 = bic_r(v476, v261);
												v498 = any(&v497);
												if v498 {
													v501 = add_r(v470, splat(1u32 as u32));
													(v469, v470, v471) = (v497, v501, v496);
													continue 'l60;
												} else {
													v450 = v496;
													break 'b61;
												}
											} else {
												v450 = v471;
												break 'b61;
											}
										} else {
											v450 = v471;
											break 'b61;
										}
									}
								} else {
									v450 = v262;
									break 'b61;
								}
							}
							v451 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v457 = mul64(add64(shr64(add64(mul64(v451, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v459 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v462 = ge64(v457, add64(v459, splat64(64u64 as u64)));
							v463 = and_r(v264, v462);
							v464 = bsl_w(v463, v450, v263);
							v465 = orr_r(v261, v463);
							v466 = bic_r(v264, v465);
							v467 = any(&v466);
							if v467 {
								'b89: {
									v505 = lt64(v457, v459);
									v506 = and_r(v466, v505);
									v507 = bic_r(v466, v505);
									v508 = any(&v506);
									if v508 {
										v511 = sub64(v459, v457);
										v512 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v514 = lo::<1, 2>(({ let w0 = l64(v511); let w1 = l64(v512); let mut _o = [0u64; 16]; let mut _m = bits(&v506); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
										v517 = v514;
										break 'b89;
									} else {
										v517 = splat(v28 as u32);
										break 'b89;
									}
								}
								v518 = bsl_r(v507, splat(0u32 as u32), v517);
								v520 = sub64(add64(v459, splat64(63u64 as u64)), v457);
								v521 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v524 = add_r((lo::<1, 2>(({ let w0 = l64(v520); let w1 = l64(v521); let mut _o = [0u64; 16]; let mut _m = bits(&v466); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }))), splat(1u32 as u32));
								v526 = clt_r(v57, v524);
								v527 = bic_r(v466, v526);
								v528 = bsl_r(v527, v524, v57);
								(v530, v531, v532) = (v466, v518, v450);
								'l97: loop {
									'b111: {
										v533 = any(&v530);
										if v533 {
											v540 = clt_r(v531, v528);
											v541 = and_r(v530, v540);
											v542 = any(&v541);
											if v542 {
												v546 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v548 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v747 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v550 = add_r(v546, mul_r(v531, v548));
												v554 = lda_u64(add64(v244, cat_w(add_r(v550, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v555 = v554;
												v558 = lda_u64(add64(v244, cat_w(v550, R([vdupq_n_u32(0); 1]))), v541);
												v560 = sub64(v555, v558);
												v561 = { let w0 = l64(v560); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v563 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v561)));
												v567 = lda_u64(add64(v244, cat_w(add_r(v550, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v541);
												v568 = shl64(v567, (7u64 as u32) % 64);
												v570 = orr_r(v568, cat_w(v563, R([vdupq_n_u32(0); 1])));
												v574 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v541, add64(v457, mul64(cat_w(v531, R([vdupq_n_u32(0); 1])), v521)), v53, v570, a6);
												v576 = bsl_w(v541, orr_r(v532, v574), v532);
												v577 = bic_r(v541, v465);
												v578 = any(&v577);
												if v578 {
													v581 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v577, v581, v576);
													continue 'l97;
												} else {
													v535 = v576;
													break 'b111;
												}
											} else {
												v535 = v532;
												break 'b111;
											}
										} else {
											v535 = v532;
											break 'b111;
										}
									}
									v536 = bsl_w(v466, v535, v464);
									v537 = orr_r(v465, v466);
									(v251, v252, v253) = (v537, v535, v536);
									break 'b37;
								}
							} else {
								(v251, v252, v253) = (v465, v450, v464);
								break 'b37;
							}
						} else {
							(v251, v252, v253) = (v261, v262, v263);
							break 'b37;
						}
					} else {
						(v251, v252, v253) = (v189, v190, v191);
						break 'b37;
					}
				}
				v254 = bic_r(v192, v251);
				v255 = any(&v254);
				if v255 {
					'b58: {
						v585 = ceq_r(v41, splat(5u32 as u32));
						v586 = and_r(v254, v585);
						v587 = any(&v586);
						if v587 {
							'b63: {
								v591 = lda_u64(add64(a0, splat64(248u64 as u64)), v586);
								v593 = lda_u32(add64(a0, splat64(304u64 as u64)), v586);
								v595 = add64(v591, cat_w(v593, R([vdupq_n_u32(0); 1])));
								v596 = mul_r(splat(8u32 as u32), a5);
								v598 = lda_u32(add64(a0, splat64(312u64 as u64)), v586);
								v601 = add64(v595, cat_w(mul_r(v596, v598), R([vdupq_n_u32(0); 1])));
								v603 = ceq_r(a4, splat(1u32 as u32));
								v604 = and_r(v586, v603);
								v605 = any(&v604);
								if v605 {
									v614 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v615 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v617 = lo::<1, 2>(({ let w0 = l64(v614); let w1 = l64(v615); let mut _o = [0u64; 16]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
									v618 = add64(v614, splat64(63u64 as u64));
									v620 = add64(({ let w0 = l64(v618); let w1 = l64(v615); let mut _o = [0u64; 16]; let mut _m = bits(&v604); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
									v623 = lt64(v620, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v624 = bic_r(v604, v623);
									v626 = bsl_r(v624, v57, (lo::<1, 2>(v620)));
									(v635, v636, v637) = (v604, v617, v252);
									'l62: loop {
										'b83: {
											v638 = any(&v635);
											if v638 {
												v646 = clt_r(v636, v626);
												v647 = and_r(v635, v646);
												v648 = any(&v647);
												if v648 {
													v652 = mul64(cat_w(v636, R([vdupq_n_u32(0); 1])), v615);
													v656 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v636), R([vdupq_n_u32(0); 1]))), v647);
													v657 = v656;
													v660 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v647, v652, v45, sub64(v657, v61), a6);
													v662 = bsl_w(v647, orr_r(v637, v660), v637);
													v663 = bic_r(v647, v251);
													v664 = any(&v663);
													if v664 {
														v667 = add_r(v636, splat(1u32 as u32));
														(v635, v636, v637) = (v663, v667, v662);
														continue 'l62;
													} else {
														v640 = v662;
														break 'b83;
													}
												} else {
													v640 = v637;
													break 'b83;
												}
											} else {
												v640 = v637;
												break 'b83;
											}
										}
										v641 = bic_r(v604, v251);
										v642 = bsl_w(v641, v640, v253);
										v643 = orr_r(v251, v641);
										(v629, v630, v631) = (v643, v640, v642);
										break 'b63;
									}
								} else {
									(v629, v630, v631) = (v251, v252, v253);
									break 'b63;
								}
							}
							v632 = bic_r(v586, v629);
							v633 = any(&v632);
							if v633 {
								v671 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v672 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v674 = lo::<1, 2>(({ let w0 = l64(v671); let w1 = l64(v672); let mut _o = [0u64; 16]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
								v675 = add64(v671, splat64(63u64 as u64));
								v677 = add64(({ let w0 = l64(v675); let w1 = l64(v672); let mut _o = [0u64; 16]; let mut _m = bits(&v632); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), splat64(1u64 as u64));
								v680 = lt64(v677, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v681 = bic_r(v632, v680);
								v683 = bsl_r(v681, v49, (lo::<1, 2>(v677)));
								(v686, v687, v688) = (v632, v674, v630);
								'l84: loop {
									'b100: {
										v689 = any(&v686);
										if v689 {
											v696 = clt_r(v687, v683);
											v697 = and_r(v686, v696);
											v698 = any(&v697);
											if v698 {
												v701 = i65c55e3d3a461c0d(cx, fp.wrapping_add(20480), v697, a0, a3, v687);
												v702 = v701;
												(v705, v706, v707) = (v697, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v708 = any(&v705);
														if v708 {
															v720 = clt_r(v706, v707);
															v721 = and_r(v705, v720);
															v722 = any(&v721);
															if v722 {
																v726 = R([{ let r = 0usize; vshlq_u32(add_r(v706, v707).0[r], vdupq_n_s32(-1)) }]);
																v730 = lda_u64(add64(v601, cat_w(mul_r(splat(8u32 as u32), v726), R([vdupq_n_u32(0); 1]))), v721);
																v733 = lt64s(v730, v702);
																v734 = and_r(v721, v733);
																v735 = bic_r(v721, v733);
																v737 = bsl_r(v734, add_r(v726, splat(1u32 as u32)), v706);
																v738 = bsl_r(v735, v726, v707);
																v739 = bic_r(v721, v629);
																(v705, v706, v707) = (v739, v737, v738);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v710 = bic_r(v697, v629);
													v712 = mul64(cat_w(v687, R([vdupq_n_u32(0); 1])), v672);
													v714 = i3aea57f5899e6e5a(cx, fp.wrapping_add(20480), v710, v712, v53, cat_w(v706, R([vdupq_n_u32(0); 1])), a6);
													v716 = bsl_w(v710, orr_r(v688, v714), v688);
													v717 = any(&v710);
													if v717 {
														v742 = add_r(v687, splat(1u32 as u32));
														(v686, v687, v688) = (v710, v742, v716);
														continue 'l84;
													} else {
														v691 = v716;
														break 'b100;
													}
												}
											} else {
												v691 = v688;
												break 'b100;
											}
										} else {
											v691 = v688;
											break 'b100;
										}
									}
									v692 = bsl_w(v632, v691, v631);
									v693 = orr_r(v629, v632);
									(v608, v609) = (v693, v692);
									break 'b58;
								}
							} else {
								(v608, v609) = (v629, v631);
								break 'b58;
							}
						} else {
							(v608, v609) = (v251, v253);
							break 'b58;
						}
					}
					v610 = bic_r(v254, v608);
					v611 = bsl_w(v610, splat64(0u64 as u64), v609);
					v167 = v611;
					break 'b13;
				} else {
					v167 = v253;
					break 'b13;
				}
			} else {
				v167 = v191;
				break 'b13;
			}
		} else {
			v167 = v86;
			break 'b13;
		}
	}
	return v167;
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2d3ab6e09e34910(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i7327b663bccee9be(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = ia1004872f846412e(cx, fp.wrapping_add(26112), v34, a0, splat(v15 as u32), v20);
					v38 = fla((fp as u64).wrapping_add(22784), 80);
					i2396c7b44d56350e(cx, fp.wrapping_add(26112), v34, a0, v37);
					v40 = fla((fp as u64).wrapping_add(34816), 80);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v42 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(26112), v34, v38, v20, splat(2u32 as u32));
					v43 = ia1004872f846412e(cx, fp.wrapping_add(26112), v34, a0, splat(v15 as u32), v20);
					i2396c7b44d56350e(cx, fp.wrapping_add(26112), v34, a0, v43);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v46 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(26112), v34, v38, v20, splat(3u32 as u32));
					v47 = i20c4c12242c0f36a(cx, fp.wrapping_add(8704), v34, a0, a1, a2, false, v42, v46);
					v48 = bsl_r(v34, v47, v20);
					if v35 {
						v51 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v51, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2f25754e62683e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v26 = i4a535021e0603e61(cx, fp.wrapping_add(2048), v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30a262c6d4a72e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v53: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i38a0b7ffb7640063(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia394db270d063c49(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4cbf9e5a828a700a(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia39810d5a13cbaaf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(38912), v5);
	v51 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = iaa5f307f01ec3341(cx, fp.wrapping_add(38912), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id1ba8af78dbc54b1(cx, fp.wrapping_add(38912), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ic6a5475b0c9c1c51(cx, fp.wrapping_add(38912), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if157af20bb01d583(cx, fp.wrapping_add(38912), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i1219f4e163914fc0(cx, fp.wrapping_add(38912), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if157af20bb01d583(cx, fp.wrapping_add(38912), v97, v48, v117);
				i38e11c44f703a6f9(cx, fp.wrapping_add(38912), v97, v100, v108, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a07b4ed05a358b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i52c18c6c4879dc95(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 16]; if b != 0 { let _ix = words1(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


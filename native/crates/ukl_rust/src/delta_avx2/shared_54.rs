//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7a5753848e48551(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i8c7c74f95a890597(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i0c70c9f7e9c7cb8f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 7] as u32);
											iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7cdf49ead116a37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i3b23b8233d50ec74(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i34f41e073d7fbb5f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie832a6bf7020a994(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = iaa9fa80e6286badc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = iaa9fa80e6286badc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie87a30bf7708582b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v57: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v55: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i4a7d4bb344adb98d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25188);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (cx.fp as u64).wrapping_add(25184);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v55 = v51.wrapping_mul(v53).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie87f03966e46bdbc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v18: R<1>;
	let mut v24: bool;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v67: u8;
	let mut v59: u64;
	let mut v60: u32;
	let mut v65: u8;
	let mut v76: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v89: u8;
	let mut v81: u64;
	let mut v82: u32;
	let mut v87: u8;
	let mut v90: u32;
	let mut v92: u64;
	let mut v95: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u32;
	let mut v114: u8;
	let mut v106: u64;
	let mut v107: u32;
	let mut v112: u8;
	let mut v116: bool;
	let mut v118: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: i64;
	let mut v147: u32;
	let mut v143: u64;
	let mut v144: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v203: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: i64;
	let mut v164: bool;
	let mut v169: u32;
	let mut v226: u32;
	let mut v300: u64;
	let mut v302: bool;
	let mut v452: u32;
	let mut v454: bool;
	let mut v457: bool;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: i64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v227: u64;
	let mut v220: u64;
	let mut v221: u64;
	let mut v306: bool;
	let mut v307: R<1>;
	let mut v308: u64;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v458: bool;
	let mut v233: u32;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v309: u64;
	let mut v310: i64;
	let mut v311: u64;
	let mut v313: i64;
	let mut v314: bool;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v385: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v386: u64;
	let mut v352: bool;
	let mut v392: u32;
	let mut v400: u64;
	let mut v401: u64;
	let mut v402: bool;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v349: bool;
	let mut v404: u64;
	let mut v405: u64;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v256: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v273: u64;
	let mut v276: u64;
	let mut v277: u64;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v338: u64;
	let mut v286: u64;
	let mut v360: u64;
	let mut v415: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: u64;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v370: u64;
	let mut v438: u64;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = false;
		v41 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v41 as u64) as *mut u8, 0, 24);
		(((v41 as u64)) as *mut u64).write_unaligned(a1);
		v44 = (cx.fp as u64).wrapping_add(1288);
		(((v44 as u64)) as *mut u32).write_unaligned(a2);
		v46 = (cx.fp as u64).wrapping_add(1292);
		(((v46 as u64)) as *mut u32).write_unaligned(a3);
		v48 = (cx.fp as u64).wrapping_add(1296);
		(((v48 as u64)) as *mut u8).write_unaligned((true as u8));
		v50 = v41.wrapping_add(8u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = v41.wrapping_add(12u64);
		v53 = (((v52 as u64)) as *const u32).read_unaligned();
		if ((v51 >= v53)) {
			(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v67 = 0u8;
			break 'b3;
		} else {
			v59 = (((v41 as u64)) as *const u64).read_unaligned();
			v60 = (((v50 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v60.wrapping_add(1u32));
			v65 = (((v59.wrapping_add(((v60 as u64))) as u64)) as *const u8).read_unaligned();
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		if ((((v67 as u32)) != 1u32)) {
			v76 = false;
			break 'b6;
		} else {
			'b9: {
				v72 = (((v50 as u64)) as *const u32).read_unaligned();
				v73 = (((v52 as u64)) as *const u32).read_unaligned();
				if ((v72 >= v73)) {
					(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v89 = 0u8;
					break 'b9;
				} else {
					v81 = (((v41 as u64)) as *const u64).read_unaligned();
					v82 = (((v50 as u64)) as *const u32).read_unaligned();
					(((v50 as u64)) as *mut u32).write_unaligned(v82.wrapping_add(1u32));
					v87 = (((v81.wrapping_add(((v82 as u64))) as u64)) as *const u8).read_unaligned();
					v89 = v87;
					break 'b9;
				}
			}
			v90 = (v89 as u32);
			icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, a0);
			v92 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
			(((a0 as u64)) as *mut u64).write_unaligned(v92);
			v95 = 0u32;
			'l10: loop {
				'b13: {
					v96 = a0.wrapping_add(80u64);
					v98 = v96.wrapping_add(((v95 as u64)));
					v99 = (((v50 as u64)) as *const u32).read_unaligned();
					v100 = (((v52 as u64)) as *const u32).read_unaligned();
					if ((v99 >= v100)) {
						(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
						v114 = 0u8;
						break 'b13;
					} else {
						v106 = (((v41 as u64)) as *const u64).read_unaligned();
						v107 = (((v50 as u64)) as *const u32).read_unaligned();
						(((v50 as u64)) as *mut u32).write_unaligned(v107.wrapping_add(1u32));
						v112 = (((v106.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
						v114 = v112;
						break 'b13;
					}
				}
				'b18: {
					(((v98 as u64)) as *mut u8).write_unaligned(v114);
					v116 = any(&v12);
					if v116 {
						v118 = v95.wrapping_add(1u32);
						if v116 {
							if ((v118 < 256u32)) {
								v95 = v118;
								continue 'l10;
							} else {
								v126 = 0u32;
								break 'b18;
							}
						} else {
							v126 = 0u32;
							break 'b18;
						}
					} else {
						v126 = 0u32;
						break 'b18;
					}
				}
				'l18: loop {
					'b25: {
						v127 = a0.wrapping_add(336u64);
						v130 = v127.wrapping_add((((v126 as u64)).wrapping_mul(4u64)));
						v131 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
						v133 = (((v131 as u64)) as u64);
						v135 = (v133.wrapping_shr(1u64 as u32) as i64);
						(((v130 as u64)) as *mut i32).write_unaligned(((((v135 ^ (((((v133 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v116 {
							v147 = v126.wrapping_add(1u32);
							if v116 {
								if ((v147 < 256u32)) {
									v126 = v147;
									continue 'l18;
								} else {
									break 'b25;
								}
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v143 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
					v144 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v144)) {
						v76 = false;
						break 'b6;
					} else {
						'b36: {
							if ((v90 == 0u32)) {
								if ((v143 > 64u64)) {
									(v162, v163) = (v18, false);
									break 'b36;
								} else {
									if ((0u64 < v143)) {
										v169 = 0u32;
										'l45: loop {
											v170 = a0.wrapping_add(1360u64);
											v173 = v170.wrapping_add((((v169 as u64)).wrapping_mul(16u64)));
											v174 = v173.wrapping_add(0u64);
											v175 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
											v177 = (((v175 as u64)) as u64);
											v179 = (v177.wrapping_shr(1u64 as u32) as i64);
											(((v174 as u64)) as *mut i64).write_unaligned(((v179 ^ (((((v177 & 1u64)) as i64)).wrapping_neg()))));
											v185 = v173.wrapping_add(8u64);
											v186 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
											(((v185 as u64)) as *mut i64).write_unaligned(((v186 as i64)));
											v189 = a0.wrapping_add(16u64);
											v190 = v169.wrapping_add(1u32);
											v191 = (v190 as u64);
											(((v189 as u64)) as *mut u64).write_unaligned(v191);
											if v116 {
												if v116 {
													if ((v191 < v143)) {
														v169 = v190;
														continue 'l45;
													} else {
														(v162, v163) = (v12, v24);
														break 'b36;
													}
												} else {
													(v162, v163) = (v12, v24);
													break 'b36;
												}
											} else {
												(v162, v163) = (v12, v24);
												break 'b36;
											}
										}
									} else {
										(v162, v163) = (v12, v24);
										break 'b36;
									}
								}
							} else {
								if ((v90 == 1u32)) {
									'b47: {
										v203 = a0.wrapping_add(24u64);
										v204 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
										v206 = (((v204 as u64)) as u64);
										v208 = (v206.wrapping_shr(1u64 as u32) as i64);
										(((v203 as u64)) as *mut i64).write_unaligned(((v208 ^ (((((v206 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v226 = 0u32;
											'l46: loop {
												v227 = a0.wrapping_add(2384u64);
												(((v227.wrapping_add((((v226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v116 {
													v233 = v226.wrapping_add(1u32);
													if v116 {
														if ((v233 < 4096u32)) {
															v226 = v233;
															continue 'l46;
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
										} else {
											break 'b47;
										}
									}
									'b68: {
										v220 = a0.wrapping_add(32u64);
										v221 = a0.wrapping_add(40u64);
										(((v221 as u64)) as *mut u64).write_unaligned(0u64);
										(((v220 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v143)) {
											(v241, v242, v243, v244) = (0u64, 0u64, v24, v18);
											'l67: loop {
												'b114: {
													'b102: {
														'b92: {
															v245 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
															v246 = v241.wrapping_add(v245);
															if ((v242 > 0u64)) {
																if ((v245 == 0u64)) {
																	break 'b102;
																} else {
																	break 'b92;
																}
															} else {
																break 'b92;
															}
														}
														if ((v246 >= 4096u64)) {
															break 'b102;
														} else {
															v266 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
															v267 = a0.wrapping_add(2384u64);
															v270 = v267.wrapping_add((((v246 as u64)).wrapping_mul(4u64)));
															(((v270 as u64)) as *mut u32).write_unaligned(((v266 as u32)));
															v273 = (((v220 as u64)) as *const u64).read_unaligned();
															(((v220 as u64)) as *mut u64).write_unaligned(v273.wrapping_add(1u64));
															v276 = v266.wrapping_mul(v266);
															v277 = (((v221 as u64)) as *const u64).read_unaligned();
															(((v221 as u64)) as *mut u64).write_unaligned(v277.wrapping_add(v276));
															(v281, v282) = (v244, v243);
															break 'b114;
														}
													}
													v256 = orr_r(v244, v12);
													(v281, v282) = (v256, false);
													break 'b114;
												}
												v283 = bic_r(v12, v281);
												v284 = any(&v283);
												if v284 {
													v286 = v242.wrapping_add(1u64);
													if v284 {
														if ((v286 < v143)) {
															(v241, v242, v243, v244) = (v246, v286, v282, v281);
															continue 'l67;
														} else {
															(v249, v250) = (v281, v282);
															break 'b68;
														}
													} else {
														(v249, v250) = (v281, v282);
														break 'b68;
													}
												} else {
													(v249, v250) = (v281, v282);
													break 'b68;
												}
											}
										} else {
											(v249, v250) = (v18, v24);
											break 'b68;
										}
									}
									v251 = bic_r(v12, v249);
									v252 = any(&v251);
									if v252 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v162, v163) = (v251, v250);
										break 'b36;
									} else {
										(v162, v163) = (v251, v250);
										break 'b36;
									}
								} else {
									if ((v90 == 2u32)) {
										'b60: {
											v300 = (cx.fp as u64).wrapping_add(2560);
											core::ptr::copy((v41 as u64) as *const u8, (v300 as u64) as *mut u8, 24);
											v302 = (0u64 < v143);
											if v302 {
												(v306, v307, v308) = (v24, v18, 0u64);
												'l59: loop {
													'b83: {
														v309 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
														v310 = (v309 as i64);
														v311 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
														v313 = (((v310 as u64)) as i64);
														v314 = (v313 >= (0i64 as i64));
														if v314 {
															v324 = (((v313 as u64)) < 4294967296u64);
															v327 = v324;
															break 'b83;
														} else {
															v327 = v314;
															break 'b83;
														}
													}
													'b105: {
														if ((!v327)) {
															v330 = orr_r(v307, v12);
															(v333, v334) = (v330, false);
															break 'b105;
														} else {
															(v333, v334) = (v307, v306);
															break 'b105;
														}
													}
													v335 = bic_r(v12, v333);
													v336 = any(&v335);
													if v336 {
														v338 = v308.wrapping_add(1u64);
														if v336 {
															if ((v338 < v143)) {
																(v306, v307, v308) = (v334, v333, v338);
																continue 'l59;
															} else {
																(v316, v317) = (v333, v334);
																break 'b60;
															}
														} else {
															(v316, v317) = (v333, v334);
															break 'b60;
														}
													} else {
														(v316, v317) = (v333, v334);
														break 'b60;
													}
												}
											} else {
												(v316, v317) = (v18, v24);
												break 'b60;
											}
										}
										v318 = bic_r(v12, v316);
										v319 = any(&v318);
										if v319 {
											'b95: {
												if ((v143 > 1024u64)) {
													break 'b95;
												} else {
													v352 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v352)) {
														break 'b95;
													} else {
														if v319 {
															i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v318, a0);
															if v319 {
																if v302 {
																	v360 = 0u64;
																	'l135: loop {
																		v361 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v318, v300);
																		v362 = (v361 as i64);
																		v363 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v318, v300);
																		i9b72ac0fac2942ea(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v318, a0, v362, v363);
																		if v319 {
																			v370 = v360.wrapping_add(1u64);
																			if v319 {
																				if ((v370 < v143)) {
																					v360 = v370;
																					continue 'l135;
																				} else {
																					(v162, v163) = (v318, v317);
																					break 'b36;
																				}
																			} else {
																				(v162, v163) = (v318, v317);
																				break 'b36;
																			}
																		} else {
																			(v162, v163) = (v318, v317);
																			break 'b36;
																		}
																	}
																} else {
																	(v162, v163) = (v318, v317);
																	break 'b36;
																}
															} else {
																(v162, v163) = (v318, v317);
																break 'b36;
															}
														} else {
															(v162, v163) = (v318, v317);
															break 'b36;
														}
													}
												}
											}
											v349 = if any(&v318) { false } else { v317 };
											(v162, v163) = (v18, v349);
											break 'b36;
										} else {
											(v162, v163) = (v318, v317);
											break 'b36;
										}
									} else {
										if ((v90 == 3u32)) {
											'b74: {
												if ((!a4)) {
													v385 = 0u32;
													'l73: loop {
														v386 = a0.wrapping_add(51536u64);
														(((v386.wrapping_add((((v385 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v116 {
															v392 = v385.wrapping_add(1u32);
															if v116 {
																if ((v392 < 8192u32)) {
																	v385 = v392;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
												} else {
													break 'b74;
												}
											}
											'b101: {
												if ((0u64 < v143)) {
													(v400, v401, v402, v403) = (0u64, 0u64, v24, v18);
													'l100: loop {
														'b136: {
															'b128: {
																'b121: {
																	v404 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
																	v405 = v400.wrapping_add(v404);
																	if ((v401 > 0u64)) {
																		if ((v404 == 0u64)) {
																			break 'b128;
																		} else {
																			break 'b121;
																		}
																	} else {
																		break 'b121;
																	}
																}
																if ((v405 >= 8192u64)) {
																	break 'b128;
																} else {
																	v425 = a0.wrapping_add(51536u64);
																	v428 = v425.wrapping_add((((v405 as u64)).wrapping_mul(4u64)));
																	v429 = i348a4758d3db02e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v41);
																	(((v428 as u64)) as *mut u32).write_unaligned(((v429 as u32)));
																	(v433, v434) = (v403, v402);
																	break 'b136;
																}
															}
															v415 = orr_r(v403, v12);
															(v433, v434) = (v415, false);
															break 'b136;
														}
														v435 = bic_r(v12, v433);
														v436 = any(&v435);
														if v436 {
															v438 = v401.wrapping_add(1u64);
															if v436 {
																if ((v438 < v143)) {
																	(v400, v401, v402, v403) = (v405, v438, v434, v433);
																	continue 'l100;
																} else {
																	(v408, v409) = (v433, v434);
																	break 'b101;
																}
															} else {
																(v408, v409) = (v433, v434);
																break 'b101;
															}
														} else {
															(v408, v409) = (v433, v434);
															break 'b101;
														}
													}
												} else {
													(v408, v409) = (v18, v24);
													break 'b101;
												}
											}
											v410 = bic_r(v12, v408);
											v411 = any(&v410);
											if v411 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v162, v163) = (v410, v409);
												break 'b36;
											} else {
												(v162, v163) = (v410, v409);
												break 'b36;
											}
										} else {
											v76 = false;
											break 'b6;
										}
									}
								}
							}
						}
						'b52: {
							v164 = ((((base_on(&v162, (v48 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v164 {
								v452 = (((base_on(&v162, (v44 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = if any(&v162) { ((v452 == a3)) } else { v164 };
								v457 = v454;
								break 'b52;
							} else {
								v457 = v164;
								break 'b52;
							}
						}
						v458 = if any(&v162) { v457 } else { v163 };
						v76 = v458;
						break 'b6;
					}
				}
			}
		}
	}
	return v76;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9308e40de9b207a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v28: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v6 = (cx.fp as u64).wrapping_add(7424);
		v7 = (cx.fp as u64).wrapping_add(12032);
		i61b0532e5bad2225(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = (cx.fp as u64).wrapping_add(7560);
		v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
		if v16 {
			v28 = 0u32;
			break 'b3;
		} else {
			v19 = (cx.fp as u64).wrapping_add(7552);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (cx.fp as u64).wrapping_add(7532);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v25 = (((v14.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v22)) {
				v28 = v22;
				break 'b3;
			} else {
				v28 = 0u32;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie962c2ed6031b513(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i59480bffcc4a9072(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i247f1c00bff1022c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9653d8d3da67ed1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = ib75ccb31ed0556b9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i5ccfd61a27f047c0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie980564791373f69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie98b72e33b2ef9d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = ida78cd8dffa2b459(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9940c50a9f14cb2(cx: Cx) {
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
	ib568fddaa9da383f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e95a99298af434(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v56: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i4a7d4bb344adb98d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (cx.fp as u64).wrapping_add(25184);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = v50.wrapping_mul(v52).wrapping_mul(6u32);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f8904ca8fe419c(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i932933706886ed91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fee9d4091bee8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v59: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
		v11 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(25088);
			i1b42547e9d6676bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v8, v26);
			v37 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 280);
			v39 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 280);
			v41 = (cx.fp as u64).wrapping_add(34828);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (cx.fp as u64).wrapping_add(34840);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = v42.wrapping_mul(v44);
			v46 = (cx.fp as u64).wrapping_add(34832);
			v47 = (((v46 as u64)) as *const u32).read_unaligned();
			v48 = (cx.fp as u64).wrapping_add(34844);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v47.wrapping_mul(v49));
			v52 = (cx.fp as u64).wrapping_add(34836);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(34848);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v57 = v51.wrapping_add(v53.wrapping_mul(v55));
			v59 = v57;
			break 'b3;
		}
	}
	return v59;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea3497d019a0b519(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = ibefe2f9f0cf922e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wv_fits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea34e9c34d6b3732(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v23 = add_r(a5, splat(12u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v23), 1);
		v27 = and_r(v26, splat(255u32 as u32));
		v28 = add_r(a5, splat(8u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i9a78c03dc6316213(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, 0u32, splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(splat(v44 as u32), v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v44))) as u32)), v45);
								v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
								v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v66), 1);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i212cf21f4feb157d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v77 = add_r(v66, splat(4u32 as u32));
									v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v77), 1);
									v83 = ia758071614ac002b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v96, v66), 1);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i212cf21f4feb157d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = i58514b92b825500a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v129 = v44.wrapping_add(1u32);
								(v43, v44, v45, v46, v47, v48) = (v114, v129, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea442454eaee5492(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea5625066d3f18d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i86d6e0d235dea2f1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea93dcaa6c8203cf(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v14);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v38, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v38, v37);
										break 'b17;
									}
								} else {
									(v67, v68) = (v38, v37);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v68, v67);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v14, v13);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieabdec6efd95da7e(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64).wrapping_add(6912);
	ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
	v20 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64).wrapping_add(13824);
	i4dc753c63925aceb(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 240);
	v33 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iead200f2c201bac0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = ia758071614ac002b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieae35be2697c8060(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v111: R<2>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: i64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v166: bool;
	let mut v156: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v168: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v196: bool;
	let mut v319: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: u64;
	let mut v345: u64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: u64;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v309: u32;
	let mut v312: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v414: u32;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = add64(a0, splat64(328u64 as u64));
	v33 = lda_u32(v32, v6);
	v34 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = lda_u32(v32, v6);
	v36 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v37 = add64(a0, splat64(240u64 as u64));
	v39 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v40 = i39fca0a7fd40af42(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v37, v39, v34);
	v42 = ceq_r(v40, splat(0u32 as u32));
	v43 = and_r(v6, v42);
	v44 = bic_r(v6, v43);
	v45 = any(&v44);
	if v45 {
		'b5: {
			v47 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v49 = lda_u32(add64(a0, splat64(312u64 as u64)), v44);
			v51 = ceq_r(v49, splat(2u32 as u32));
			v52 = bic_r(v44, v51);
			v53 = mul_r(v36, splat(128u32 as u32));
			v55 = bsl_r(v52, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v56 = fla((cx.fp as u64).wrapping_add(13312), 32);
			ic560e69ceaad8712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v37, v34, splat(0u32 as u32), v55);
			v58 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v44, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v44, 32);
			v61 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v62 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v63 = sub_r(v53, v62);
			v64 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v66 = add_r(v63, splat(128u32 as u32));
			v68 = clt_r(v65, v66);
			v69 = bic_r(v44, v68);
			v70 = bsl_r(v69, v66, v65);
			v71 = ceq_r(v40, splat(6u32 as u32));
			v72 = i4ce3f83137f518fb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32);
			v73 = i62164924982c6071(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32, v71);
			v74 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v76 = ice9febe33752ae5d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v74, splat(1u32 as u32)));
			v77 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v79 = if9e3c72f59bc11fd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v77, splat(1u32 as u32)), v71);
			v80 = cgt_r(v63, splat(0u32 as u32));
			v81 = v80;
			v82 = and_r(v44, v81);
			v83 = bic_r(v44, v81);
			v84 = any(&v82);
			if v84 {
				v88 = ice9febe33752ae5d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)));
				v91 = v88;
				break 'b5;
			} else {
				v91 = splat64(v19 as u64);
				break 'b5;
			}
		}
		'b8: {
			v92 = bsl_w(v83, splat64((0i64 as i64) as u64), v91);
			if v84 {
				v95 = if9e3c72f59bc11fd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)), v71);
				v98 = v95;
				break 'b8;
			} else {
				v98 = splat64(v19 as u64);
				break 'b8;
			}
		}
		v99 = bsl_w(v83, splat64((0i64 as i64) as u64), v98);
		(v101, v102) = (v44, 0u32);
		'l9: loop {
			'b14: {
				v103 = any(&v101);
				if v103 {
					v106 = clt_r(splat(v102 as u32), v40);
					v107 = and_r(v101, v106);
					v108 = any(&v107);
					if v108 {
						v111 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v112 = (v102 as u64);
						v113 = v112.wrapping_mul(8u64);
						v114 = add64(v111, splat64(v113 as u64));
						v115 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v72, v73);
						{ let i = words1(iota(0)); stj_u64(v107, v115, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v117 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v118 = add64(v117, splat64(v113 as u64));
						v119 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v113 as u64))) as *const u8, iota(0), 48);
						v120 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v76, v79);
						v121 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v122 = i41f5fe75f1e658c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v119, v120, v121);
						{ let i = words1(iota(0)); stj_u64(v107, v122, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v124 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words1(iota(0)); stj_u64(v107, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v127 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v128 = add64(v127, splat64(v113 as u64));
						v129 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words1(iota(0)); stj_u64(v107, splat64(v129 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v131 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v132 = add64(v131, splat64(v113 as u64));
						v133 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v92, v99);
						{ let i = words1(iota(0)); stj_u64(v107, v133, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v135 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v136 = add64(v135, splat64(v113 as u64));
						{ let i = words1(iota(0)); stj_u64(v107, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v139 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words1(iota(0)); stj_u64(v107, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v142 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words1(iota(0)); stj_u64(v107, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v145 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words1(iota(0)); stj_u64(v107, splat64(v129 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v113 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v148 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v149 = v112.wrapping_mul(4u64);
						{ let i = words1(iota(0)); stj_u32(v107, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v152 = bic_r(v107, v43);
						v153 = any(&v152);
						if v153 {
							v156 = v102.wrapping_add(1u32);
							(v101, v102) = (v152, v156);
							continue 'l9;
						} else {
							(v159, v160, v161, v162, v163, v164, v165) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
							break 'b14;
						}
					} else {
						(v159, v160, v161, v162, v163, v164, v165) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
						break 'b14;
					}
				} else {
					(v159, v160, v161, v162, v163, v164, v165) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
					break 'b14;
				}
			}
			'l14: loop {
				'b21: {
					v166 = any(&v159);
					if v166 {
						v171 = clt_r(v160, v70);
						v172 = and_r(v159, v171);
						v173 = any(&v172);
						if v173 {
							v176 = ice9febe33752ae5d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, a0, v47, v160);
							v177 = if9e3c72f59bc11fd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v172, a0, v47, v160, v71);
							v178 = v176;
							v181 = sub64(v178, v177);
							v182 = eor_r(v176, v177);
							v188 = bsl_r(v172, orr_r(v161, and_r(v71, lt64s(and_r(v182, eor_r(v176, v181)), splat64((0i64 as i64) as u64)))), v161);
							(v191, v192, v193, v194, v195) = (v172, 0u32, v163, v164, v165);
							'l22: loop {
								'b30: {
									v196 = any(&v191);
									if v196 {
										v206 = clt_r(splat(v192 as u32), v40);
										v207 = and_r(v191, v206);
										v208 = any(&v207);
										if v208 {
											v211 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v207, v192, v176, v177);
											v212 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v213 = (v192 as u64);
											v214 = v213.wrapping_mul(8u64);
											v215 = add64(v212, splat64(v214 as u64));
											v216 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v218 = lt64s(v211, v216);
											v219 = and_r(v207, v218);
											v220 = bic_r(v207, v218);
											v221 = bsl_w(v219, v211, v193);
											v222 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v223 = bsl_w(v220, v222, v221);
											{ let i = words1(iota(0)); stj_u64(v207, v223, |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v225 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v226 = add64(v225, splat64(v214 as u64));
											v227 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v229 = lt64s(v227, v211);
											v230 = and_r(v207, v229);
											v231 = bic_r(v207, v229);
											v232 = bsl_w(v230, v211, v194);
											v233 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v234 = bsl_w(v231, v233, v232);
											{ let i = words1(iota(0)); stj_u64(v207, v234, |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v236 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v237 = v213.wrapping_mul(4u64);
											v238 = add64(v236, splat64(v237 as u64));
											v239 = ceq_r(v162, R([vdupq_n_u32(0); 1]));
											v240 = v239;
											v241 = bic_r(v207, v240);
											v242 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v243 = add64(v242, splat64(v214 as u64));
											v244 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v247 = orr_r(v239, ne64(v211, v244));
											v248 = and_r(v207, v247);
											v249 = bic_r(v207, v247);
											v251 = bsl_r(v249, splat(0u32 as u32), bsl_r(v248, splat(1u32 as u32), v195));
											v252 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v237 as u64))) as *const u8, iota(0), 24);
											{ let i = words1(iota(0)); stj_u32(v207, add_r(v252, v251), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v237 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v207, v211, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v256 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v257 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v259 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v260 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v262 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											v263 = fla((cx.fp as u64).wrapping_add(33792), 16);
											ia5f1fbd76d8c8475(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v207, v211, v259, v160, v262);
											v265 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v207, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v207, 16);
											v268 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v269 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v270 = add64(v269, splat64(v214 as u64));
											v271 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v207, v271, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v273 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v274 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v275 = add64(v274, splat64(v214 as u64));
											v276 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v207, v276, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v278 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v279 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v280 = add64(v279, splat64(v214 as u64));
											v281 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v207, v281, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v283 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v284 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v285 = add64(v284, splat64(v214 as u64));
											v286 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v214 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v207, v286, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v288 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v207, v268, v256);
											v290 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v207, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v207, 16);
											v293 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v207, v278, v256);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v207, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v207, 16);
											v297 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v207, v297, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v299 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v207, v299, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v301 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v207, v301, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v303 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v207, v303, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v214 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v305 = bic_r(v207, v43);
											v306 = any(&v305);
											if v306 {
												v309 = v192.wrapping_add(1u32);
												(v191, v192, v193, v194, v195) = (v305, v309, v223, v234, v251);
												continue 'l22;
											} else {
												(v198, v199, v200) = (v223, v234, v251);
												break 'b30;
											}
										} else {
											(v198, v199, v200) = (v193, v194, v195);
											break 'b30;
										}
									} else {
										(v198, v199, v200) = (v193, v194, v195);
										break 'b30;
									}
								}
								v201 = bic_r(v172, v43);
								v202 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v162);
								v203 = any(&v201);
								if v203 {
									v312 = add_r(v160, splat(1u32 as u32));
									(v159, v160, v161, v162, v163, v164, v165) = (v201, v312, v188, v202, v198, v199, v200);
									continue 'l14;
								} else {
									v168 = v188;
									break 'b21;
								}
							}
						} else {
							v168 = v161;
							break 'b21;
						}
					} else {
						v168 = v161;
						break 'b21;
					}
				}
				(v315, v316, v317, v318) = (v44, 0u32, splat(v10 as u32), splat(v10 as u32));
				'l23: loop {
					v319 = any(&v315);
					if v319 {
						v322 = clt_r(splat(v316 as u32), v40);
						v323 = and_r(v315, v322);
						v324 = any(&v323);
						if v324 {
							'b39: {
								v327 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v37), &v323, 104);
								v329 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v330 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v331 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v332 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v339 = bsl_r(v323, add_r(v330, mul_r(add_r(mul_r(add_r(mul_r(v34, v332), v36), splat(6u32 as u32)), splat(v316 as u32)), splat(64u32 as u32))), v317);
								v340 = lda_u64(v37, v323);
								v342 = add64(v340, cat_w(v339, R([vdupq_n_u32(0); 1])));
								v343 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v344 = (v316 as u64);
								v345 = v344.wrapping_mul(8u64);
								v347 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v342, v323, v347);
								v349 = lda_u64(v37, v323);
								v352 = add64(v349, cat_w(add_r(v339, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v353 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v355 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v352, v323, v355);
								v357 = lda_u64(v37, v323);
								v360 = add64(v357, cat_w(add_r(v339, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v361 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v363 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v360, v323, v363);
								v365 = lda_u64(v37, v323);
								v368 = add64(v365, cat_w(add_r(v339, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v369 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v371 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v368, v323, v371);
								v373 = lda_u64(v37, v323);
								v376 = add64(v373, cat_w(add_r(v339, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v377 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v379 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v376, v323, v379);
								v381 = lda_u64(v37, v323);
								v384 = add64(v381, cat_w(add_r(v339, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v385 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v387 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v345 as u64))) as *const u8, iota(0), 48);
								sta_u64(v384, v323, v387);
								v389 = lda_u64(v37, v323);
								v392 = add64(v389, cat_w(add_r(v339, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v393 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v394 = v344.wrapping_mul(4u64);
								v396 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v394 as u64))) as *const u8, iota(0), 24);
								v397 = (v316 == 0u32);
								if v397 {
									v400 = bsl_r(v323, v168, splat(if v397 { u32::MAX } else { 0 }));
									v403 = v400;
									break 'b39;
								} else {
									v403 = splat(if v397 { u32::MAX } else { 0 });
									break 'b39;
								}
							}
							v404 = v403;
							v405 = and_r(v323, v404);
							v406 = bic_r(v323, v404);
							v408 = bsl_r(v406, splat(0u32 as u32), bsl_r(v405, splat(65536u32 as u32), v318));
							sta_u32(v392, v323, orr_r(v396, v408));
							v411 = bic_r(v323, v43);
							v412 = any(&v411);
							if v412 {
								v414 = v316.wrapping_add(1u32);
								(v315, v316, v317, v318) = (v411, v414, v339, v408);
								continue 'l23;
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
		}
	} else {
		return ;
	}
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb184ce79ce8f68c(cx: Cx) {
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
	ib46027382700d78a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb49730f994483c3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v160: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(328u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v29 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v30 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v31 = add64(a0, splat64(240u64 as u64));
		v32 = add64(a0, splat64(308u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13312), 32);
		ic560e69ceaad8712(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
		v37 = fla((cx.fp as u64).wrapping_add(22016), 32);
		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(22016), &v1, 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v1, 32);
		v41 = lda_u32(add64(a0, splat64(292u64 as u64)), v1);
		v42 = mul_r(splat(4u32 as u32), v28);
		v43 = add64(a0, splat64(304u64 as u64));
		v44 = lda_u32(v43, v1);
		v47 = add_r(v41, mul_r(v42, add_r(v44, splat(1u32 as u32))));
		v49 = lda_u32(add64(a0, splat64(296u64 as u64)), v1);
		v50 = mul_r(splat(8u32 as u32), v28);
		v51 = lda_u32(v43, v1);
		v53 = add_r(v49, mul_r(v50, v51));
		v55 = ceq_r(v29, splat(0u32 as u32));
		v56 = and_r(v1, v55);
		v57 = any(&v56);
		if v57 {
			v59 = lda_u64(v31, v56);
			v60 = lda_u64(v31, v56);
			v61 = lda_u32(v32, v56);
			v62 = add_r(v61, v28);
			v63 = fla((cx.fp as u64).wrapping_add(16896), 104);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 104), l64(v31), &v56, 104);
			v65 = fla((cx.fp as u64).wrapping_add(16936), 104);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(16936)) as *const u8, iota(0), 104);
			v67 = fla((cx.fp as u64).wrapping_add(16992), 104);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(16992)) as *const u8, iota(0), 104);
			v78 = lda_u32(add64(v60, cat_w(add_r(add_r(v66, mul_r(add_r(mul_r(add_r(mul_r(v62, v68), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
			v82 = add64(v59, cat_w(add_r(v47, mul_r(splat(4u32 as u32), v78)), R([vdupq_n_u32(0); 1])));
			v83 = lda_u32(v43, v56);
			sta_u32(v82, v56, v83);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v87 = mul_r(v29, splat(128u32 as u32));
	v88 = lda_u32(v43, v1);
	v89 = add_r(v87, splat(128u32 as u32));
	v91 = clt_r(v88, v89);
	v92 = bic_r(v1, v91);
	v93 = bsl_r(v92, v89, v88);
	v95 = cge_r(v87, v93);
	v96 = and_r(v1, v95);
	v97 = bic_r(v1, v96);
	v98 = any(&v97);
	if v98 {
		'b8: {
			v100 = lda_u64(v31, v97);
			v101 = lda_u32(v32, v97);
			v102 = add_r(v101, v28);
			v103 = fla((cx.fp as u64).wrapping_add(16896), 104);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 104), l64(v31), &v97, 104);
			v105 = fla((cx.fp as u64).wrapping_add(16932), 104);
			v106 = ld_u32(((cx.fp as u64).wrapping_add(16932)) as *const u8, iota(0), 104);
			v107 = fla((cx.fp as u64).wrapping_add(16984), 104);
			v108 = ld_u32(((cx.fp as u64).wrapping_add(16984)) as *const u8, iota(0), 104);
			v118 = lda_u32(add64(v100, cat_w(add_r(add_r(v106, mul_r(add_r(mul_r(add_r(mul_r(v102, v108), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v97);
			v120 = cgt_r(v87, splat(0u32 as u32));
			v121 = and_r(v97, v120);
			v122 = bic_r(v97, v120);
			v123 = any(&v121);
			if v123 {
				v127 = ibe7cbe2bfcc22545(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v121, a0, v30, sub_r(v87, splat(1u32 as u32)));
				v130 = v127;
				break 'b8;
			} else {
				v130 = splat64(v19 as u64);
				break 'b8;
			}
		}
		v131 = bsl_w(v122, splat64((0i64 as i64) as u64), v130);
		(v133, v134, v135, v136) = (v97, v87, v131, v118);
		'l9: loop {
			v137 = any(&v133);
			if v137 {
				v140 = clt_r(v134, v93);
				v141 = and_r(v133, v140);
				v142 = any(&v141);
				if v142 {
					'b16: {
						v145 = ibe7cbe2bfcc22545(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v141, a0, v30, v134);
						v146 = ceq_r(v134, splat(0u32 as u32));
						v149 = orr_r(v146, ne64(v145, v135));
						v150 = and_r(v141, v149);
						v151 = any(&v150);
						if v151 {
							v154 = lda_u64(v31, v150);
							sta_u32(add64(v154, cat_w(add_r(v47, mul_r(splat(4u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v150, v134);
							v160 = lda_u64(v31, v150);
							sta_u64(add64(v160, cat_w(add_r(v53, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v150, v145);
							v167 = bsl_r(v150, add_r(v136, splat(1u32 as u32)), v136);
							v170 = v167;
							break 'b16;
						} else {
							v170 = v136;
							break 'b16;
						}
					}
					v171 = bsl_w(v141, v145, v135);
					v172 = bic_r(v141, v96);
					v173 = any(&v172);
					if v173 {
						v175 = add_r(v134, splat(1u32 as u32));
						(v133, v134, v135, v136) = (v172, v175, v171, v170);
						continue 'l9;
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


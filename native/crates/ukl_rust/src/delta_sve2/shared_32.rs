//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cabc360e1ee1a89(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cee1efb6844c333(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v0 = k;
		v5 = i41fe38e3f878984c(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			i1b05de40840ac1b3(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = i859343d7f5714170(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `cand_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d791021fb3edff6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<4>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i6fb6e2d5ac8121c6(cx, fp.wrapping_add(8192), v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ieccd79c2c725c08f(cx, fp.wrapping_add(8192), v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d845372f1afb6de(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	v11 = k;
	v53 = 0u32;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(44032);
	i9c8e94a77e689ade(cx, fp.wrapping_add(27136), v11, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v11) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(27136), v11, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v11, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v101 = v77.wrapping_add(24u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v102);
			v105 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v106 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v105);
			v108 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v110 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v113 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v112);
			v114 = (fp as u64).wrapping_add(19712);
			v115 = (fp as u64).wrapping_add(30720);
			i1c573199502ecbeb(cx, fp.wrapping_add(27136), v11, v77, v103, v106, 8u32, v108, v110, v113, v114.wrapping_sub(v115));
			v118 = fla((fp as u64).wrapping_add(19712), 56);
			v119 = (l64(v118)[first(&v11) & 7] as u64);
			core::ptr::copy((v119 as u64) as *const u8, (v114 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v128 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v11, v130);
			v132 = bic_r(v11, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v132, v62, v136);
				v139 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v132, v62, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v80 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v77.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v156, v62, v161);
					v163 = ieed20e321d6075c9(cx, fp.wrapping_add(27136), v156, splat64(v137 as u64), v162, v140, v123, v150, 3u32);
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = i2b235e6cdde23938(cx, fp.wrapping_add(27136), v168, splat64(v137 as u64), v140, v123, v150);
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v55;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						'b22: {
							v194 = and_r(v149, splat(268435455u32 as u32));
							v195 = v77.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v168, v62, v196);
							v198 = v77.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v168, v62, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v168, v62, v201);
							v203 = (((v101 as u64)) as *const u32).read_unaligned();
							v204 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v168, v62, v203);
							v205 = i25d3076976a9b448(cx, fp.wrapping_add(27136), v168, splat64(v62 as u64), v137, splat64(v197 as u64), v200, v202, v204, v114, v140, v123, v163, 3u32);
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v211);
								v213 = (((v101 as u64)) as *const u32).read_unaligned();
								v214 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v213);
								v216 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v174, v62, v216);
								v218 = icd6eb678ae79f83a(cx, fp.wrapping_add(27136), v174, splat64(v62 as u64), v137, splat64(v208 as u64), v210, v212, v214, v114, v140, v123, v163, 3u32, v217, v194);
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v53 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v227);
								v229 = (((v101 as u64)) as *const u32).read_unaligned();
								v230 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v229);
								v232 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v232);
								v234 = icd6eb678ae79f83a(cx, fp.wrapping_add(27136), v175, splat64(v62 as u64), v137, splat64(v224 as u64), v226, v228, v230, v114, v140, v123, v163, 3u32, v233, v194);
								v235 = bsl_r(v175, v234, v221);
								v238 = v235;
								break 'b25;
							} else {
								v238 = v221;
								break 'b25;
							}
						}
						v239 = add_r(v194, v238);
						(v241, v242) = (v168, v239);
						'l26: loop {
							v243 = any(&v241);
							if v243 {
								v247 = clt_r(v242, add_r(v194, v205));
								v248 = and_r(v241, v247);
								v249 = any(&v248);
								if v249 {
									i68dc64dc3719c9e8(cx, fp.wrapping_add(27136), v248, v193, v242);
									v253 = bic_r(v248, v167);
									v254 = any(&v253);
									if v254 {
										v257 = add_r(v242, splat(1u32 as u32));
										(v241, v242) = (v253, v257);
										continue 'l26;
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
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e2874aaef754743(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v60: bool;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v58: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v90: bool;
	let mut v82: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v88: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(60416);
		i8700638f15d95730(cx, fp.wrapping_add(40448), v5, a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v5, a0, v23);
		v25 = (fp as u64).wrapping_add(21248);
		v26 = (fp as u64).wrapping_add(43520);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(40448), v5, v24, v21, v25.wrapping_sub(v26));
		v30 = (((v25.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v22 as u64)) as *const u32).read_unaligned();
		v32 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v5, a0, v31);
		v33 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = v30.wrapping_add(24u64);
				v46 = (((v45 as u64)) as *const u32).read_unaligned();
				if ((v46 >= v44)) {
					v60 = false;
					break 'b6;
				} else {
					v52 = 16u32.wrapping_mul(v46);
					(((v45 as u64)) as *mut u32).write_unaligned(v52);
					v54 = v30.wrapping_add(28u64);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					(((v54 as u64)) as *mut u32).write_unaligned(((v55 ^ 1u32)));
					v58 = (v52 < v44);
					v60 = v58;
					break 'b6;
				}
			}
			'b9: {
				v61 = (fp as u64).wrapping_add(26112);
				v62 = (fp as u64).wrapping_add(56320);
				i4ccd28daf89d5a56(cx, fp.wrapping_add(40448), v5, v16, v61.wrapping_sub(v62));
				v65 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = (fp as u64).wrapping_add(33024);
				i4ccd28daf89d5a56(cx, fp.wrapping_add(40448), v5, v16, v66.wrapping_sub(v62));
				v70 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v71 = v65.wrapping_add(v70);
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v73 = (((v33 as u64)) as *const u64).read_unaligned();
				v75 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v76 = v71.wrapping_mul(v75);
				v77 = v30.wrapping_add(32u64);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				if ((v78 >= v76)) {
					v90 = false;
					break 'b9;
				} else {
					v82 = 16u32.wrapping_mul(v78);
					(((v77 as u64)) as *mut u32).write_unaligned(v82);
					v84 = v30.wrapping_add(36u64);
					v85 = (((v84 as u64)) as *const u32).read_unaligned();
					(((v84 as u64)) as *mut u32).write_unaligned(((v85 ^ 1u32)));
					v88 = (v82 < v76);
					v90 = v88;
					break 'b9;
				}
			}
			if v60 {
				v49 = v60;
				break 'b3;
			} else {
				v49 = v90;
				break 'b3;
			}
		}
	}
	return v49;
}

/// `enc_dict`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e362250ad6737e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		ia22b85204d4c8760(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6eaa093b69530950(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ibe0bf4da784b0467(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ebdfac2ecc5b5af(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i6ae7865b0fe9c5fe(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f01a10c82623b2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ic6af428f2e570382(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = iea2e03edecfe1bb4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i5ce141f3b63f194c(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f623b3de7173914(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fa92c0856e1fb5b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `cand_id`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fb6e2d5ac8121c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 7] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										i0db7b8bbc2282685(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										i1b05de40840ac1b3(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ib43c08829b080cd1(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = iad37a05b6aacf28c(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fe365b513766df3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7009d47d5a2149f0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i1ebb858a1910ac37(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rr_view`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i706f769600b98a71(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i34b063edf0539bbd(cx, fp.wrapping_add(0), v24, v49, a1, v53);
		return ;
	}
}


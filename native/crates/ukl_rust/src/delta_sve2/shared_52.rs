//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i97df9d6690177a96(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i982376ef47f6988d(cx: Cx) {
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
	i0e1950caa7de4b02(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i982bec50169d87c1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	'b3: {
		v3 = k;
		v10 = i4ee833ab6a31af9a(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5);
		v11 = ia20d1b3613da5cce(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5, v10);
		v13 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v15 = ne64(v11, splat64(((v13 as i64)) as u64));
		v16 = v15;
		v17 = and_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v21 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v24 = bsl_r(v17, ne64(v11, splat64(((v21 as i64)) as u64)), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v36 = bsl_r(v29, ne64(v11, splat64(((v33 as i64)) as u64)), v27);
			v39 = v36;
			break 'b6;
		} else {
			v39 = v27;
			break 'b6;
		}
	}
	return v39;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i982e0a74367c1919(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v18: R<2>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v188: R<4>;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v265: u32;
	let mut v267: u32;
	let mut v269: u32;
	let mut v270: u32;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v343: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v352: u32;
	let mut v353: u64;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v350: bool;
	let mut v311: u32;
	let mut v315: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v392: u32;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v382: u32;
	let mut v386: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: u64;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v469: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v483: R<4>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v489: R<2>;
	let mut v491: u32;
	let mut v495: R<2>;
	v18 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(46592);
	i9c8e94a77e689ade(cx, fp.wrapping_add(29696), v18, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v18) & 7] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = ia215259217eebe44(cx, fp.wrapping_add(29696), v18, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = i6506bd37c82c5674(cx, fp.wrapping_add(29696), v18, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = v99.wrapping_add(360u64);
			v101 = (((v100 as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v18, v121);
			v123 = bic_r(v18, v122);
			v124 = any(&v123);
			if v124 {
				v127 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v128 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v127);
				v130 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v130);
				v133 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v134 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v133);
				v136 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v136);
				v139 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v139);
				v142 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v123, v73, v142);
				v144 = v140.wrapping_add(324u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v145 as u32), v114), splat(3u32 as u32))));
				v152 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v123, v149), 1);
				v154 = cne_r(v152, splat(1610612737u32 as u32));
				v155 = and_r(v123, v154);
				v156 = orr_r(v122, v155);
				v157 = bic_r(v123, v156);
				v158 = any(&v157);
				if v158 {
					'b16: {
						v161 = (((v91 as u64)) as *const u32).read_unaligned();
						v163 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v164 = (((v144 as u64)) as *const u32).read_unaligned();
						v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v114), splat(0u32 as u32))));
						v171 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v157, v168), 1);
						v172 = i15e3c223888abed2(cx, fp.wrapping_add(29696), v157, v128, v171, v161);
						v173 = ia4d7349e7f4a70c3(cx, fp.wrapping_add(29696), v157, v128, v137, v140, v114, v161);
						v174 = i557dba00870bbfe1(cx, fp.wrapping_add(29696), v157, v128, v137, v140, v114, v161, v163);
						v175 = v88.wrapping_add(56u64);
						v176 = (((v175 as u64)) as *const u32).read_unaligned();
						v177 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v157, v73, v176);
						v179 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v180 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v157, v73, v179);
						v182 = (((v88.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v183 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v157, v73, v182);
						v184 = (fp as u64).wrapping_add(22784);
						v185 = (fp as u64).wrapping_add(33280);
						i1c573199502ecbeb(cx, fp.wrapping_add(29696), v157, v88, v177, v180, 5u32, v163, 2u32, v183, v184.wrapping_sub(v185));
						v188 = fla((fp as u64).wrapping_add(22784), 56);
						v189 = (l64(v188)[first(&v157) & 7] as u64);
						core::ptr::copy((v189 as u64) as *const u8, (v184 as u64) as *mut u8, 56);
						v192 = (((v184.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v193 = fla((fp as u64).wrapping_add(26368), 24);
						v194 = if6e45e584afa5ca3(cx, fp.wrapping_add(29696), v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v114, v161, v163, v193);
						v195 = v194;
						v196 = and_r(v157, v195);
						v197 = any(&v196);
						if v197 {
							'b17: {
								v201 = (((v88.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v202 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v196, v73, v201);
								v204 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v205 = i1e202fa1ed7e9ea5(cx, fp.wrapping_add(29696), v196, splat64(v73 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), splat64(v184 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v202 as u64), v114, v172, v174, v193, v204, v161, v163);
								v207 = ceq_r(v205, R([vdupq_n_u32(0); 2]));
								v208 = and_r(v196, v207);
								v209 = any(&v208);
								if v209 {
									v216 = (((v175 as u64)) as *const u32).read_unaligned();
									v217 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v208, v73, v216);
									{ let mut b = bits(&v208); if b != 0 { let a = [(v217.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v100 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v224 = orr_r(v156, v196);
							v212 = v224;
							break 'b16;
						} else {
							v212 = v156;
							break 'b16;
						}
					}
					v213 = bic_r(v157, v212);
					v214 = any(&v213);
					if v214 {
						'b24: {
							v226 = i50c276257e92f9f4(cx, fp.wrapping_add(29696), v213, v128, v172);
							v227 = v226;
							v228 = and_r(v213, v227);
							v229 = bic_r(v213, v227);
							v230 = any(&v228);
							if v230 {
								'b25: {
									v233 = i519b942efdafa7d0(cx, fp.wrapping_add(29696), v228, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
									v234 = add_r(v172, splat(8u32 as u32));
									v237 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v228, v234), 1);
									v238 = i50c276257e92f9f4(cx, fp.wrapping_add(30720), v228, v128, v172);
									v239 = v238;
									v240 = bic_r(v228, v239);
									v242 = sub_r(v237, bsl_r(v240, splat(0u32 as u32), splat(1u32 as u32)));
									v243 = i9d2b6c655e5ba272(cx, fp.wrapping_add(29696), v228, v128, v137, v140, v114, v161);
									v245 = ceq_r(v243, splat(4294967295u32 as u32));
									v246 = bic_r(v228, v245);
									v247 = any(&v246);
									if v247 {
										v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v243), splat(2u32 as u32))));
										v258 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v246, v255), 1);
										v259 = bsl_r(v246, v258, splat(4294967295u32 as u32));
										v262 = v259;
										break 'b25;
									} else {
										v262 = splat(4294967295u32 as u32);
										break 'b25;
									}
								}
								'b32: {
									v263 = i90740f5d083dedc3(cx, fp.wrapping_add(29696), v228, v73, v143, v233, v242, v262);
									v265 = (((v143.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v267 = 384u32.wrapping_add(16u32.wrapping_mul(v265));
									v269 = (((v143.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v270 = 8u32.wrapping_mul(v269);
									v272 = add_r(splat(v267 as u32), mul_r(splat(v270 as u32), v233));
									v274 = add_r(v272, mul_r(splat(8u32 as u32), v242));
									v276 = add64(splat64(v143 as u64), cat_w(v274, R([vdupq_n_u32(0); 2])));
									v278 = ceq_r(v263, splat(4294967295u32 as u32));
									v279 = bic_r(v228, v278);
									v280 = any(&v279);
									if v280 {
										v282 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(29696), v279, v73, v262, v263, v242);
										v283 = bsl_w(v279, v282, splat64((0i64 as i64) as u64));
										v286 = v283;
										break 'b32;
									} else {
										v286 = splat64((0i64 as i64) as u64);
										break 'b32;
									}
								}
								stg_u64_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v274, 1, v228, v286);
								v288 = mul_r(splat(4u32 as u32), v233);
								v291 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v288, splat(1u32 as u32))));
								v294 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v228, v291), 1);
								v295 = cat_w(v294, R([vdupq_n_u32(0); 2]));
								v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v288, splat(2u32 as u32))));
								v301 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v228, v298), 1);
								v307 = eq64(orr_r(v295, shl64(cat_w(v301, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
								v308 = and_r(v228, v307);
								v309 = any(&v308);
								if v309 {
									v311 = (((v144 as u64)) as *const u32).read_unaligned();
									v315 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v311 as u32), v114), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v315, 1, v308, splat(1879048190u32 as u32));
									break 'b24;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						v250 = any(&v229);
						if v250 {
							'b35: {
								v322 = cne_r(v173, splat(4294967295u32 as u32));
								v323 = and_r(v229, v322);
								v324 = bic_r(v229, v322);
								v325 = any(&v323);
								if v325 {
									'b38: {
										v328 = i519b942efdafa7d0(cx, fp.wrapping_add(29696), v323, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
										v329 = add_r(v172, splat(8u32 as u32));
										v332 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v323, v329), 1);
										v333 = i8a3f475b839efb29(cx, fp.wrapping_add(29696), v323, v73, v137, v143, v328, v332, v173);
										v334 = mul_r(splat(4u32 as u32), v328);
										v337 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v334, splat(1u32 as u32))));
										v340 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v323, v337), 1);
										v343 = add64(v333, sx64(v340));
										v345 = lt64s(v343, splat64((0i64 as i64) as u64));
										v346 = and_r(v323, v345);
										v347 = any(&v346);
										if v347 {
											v352 = (((v175 as u64)) as *const u32).read_unaligned();
											v353 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v346, v73, v352);
											{ let mut b = bits(&v346); if b != 0 { let a = [(v353.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
											(((v100 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
											v358 = orr_r(v212, v346);
											v361 = v358;
											break 'b38;
										} else {
											v361 = v212;
											break 'b38;
										}
									}
									v362 = bic_r(v323, v361);
									v363 = any(&v362);
									if v363 {
										v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v334, splat(2u32 as u32))));
										v369 = add64(splat64(v143 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
										stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v367, 1, v362, (lo::<2, 4>(v333)));
										v372 = eq64(v333, splat64((0i64 as i64) as u64));
										v373 = eq64(v343, splat64((0i64 as i64) as u64));
										v374 = and_r(v372, splat(1));
										v377 = ceq_r(v374, and_r(v373, splat(1)));
										v378 = and_r(v362, v377);
										v379 = any(&v378);
										if v379 {
											v382 = (((v144 as u64)) as *const u32).read_unaligned();
											v386 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v382 as u32), v114), splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v386, 1, v378, splat(1879048190u32 as u32));
											break 'b35;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
							v350 = any(&v324);
							if v350 {
								'b47: {
									v392 = (((v144 as u64)) as *const u32).read_unaligned();
									v396 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v392 as u32), v114), splat(2u32 as u32))));
									v399 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v324, v396), 1);
									v401 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v399.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
									v402 = v401;
									v403 = and_r(v324, v402);
									v404 = any(&v403);
									if v404 {
										v407 = i9d2b6c655e5ba272(cx, fp.wrapping_add(29696), v403, v128, v137, v140, v114, v161);
										v409 = bsl_r(v403, cne_r(v407, splat(4294967295u32 as u32)), v401);
										v412 = v409;
										break 'b47;
									} else {
										v412 = v401;
										break 'b47;
									}
								}
								v413 = v412;
								v414 = and_r(v324, v413);
								v415 = any(&v414);
								if v415 {
									'b54: {
										v417 = i9d2b6c655e5ba272(cx, fp.wrapping_add(29696), v414, v128, v137, v140, v114, v161);
										v418 = and_r(v174, splat(2147483647u32 as u32));
										v419 = i519b942efdafa7d0(cx, fp.wrapping_add(29696), v414, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v418, v161, v163);
										v420 = cne_r(v419, splat(4294967295u32 as u32));
										v422 = add_r(splat(v163.wrapping_mul(8u32) as u32), v418);
										v424 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v427 = add_r(add_r(splat(v424 as u32), mul_r(splat(128u32 as u32), v422)), splat(8u32 as u32));
										v430 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v414, v427), 1);
										v431 = cne_r(v430, splat(0u32 as u32));
										v434 = and_r(v431, splat(if ((v192 != 0u32)) { u32::MAX } else { 0 }));
										v435 = and_r(v414, v434);
										v436 = any(&v435);
										if v436 {
											'b55: {
												v439 = i519b942efdafa7d0(cx, fp.wrapping_add(29696), v435, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
												v440 = add_r(v172, splat(8u32 as u32));
												v443 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v435, v440), 1);
												v444 = (fp as u64).wrapping_add(29696);
												core::ptr::copy((v73 as u64) as *const u8, (v444 as u64) as *mut u8, 176);
												v446 = mul_r(splat(8u32 as u32), v417);
												v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v446, splat(2u32 as u32))));
												v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 2])));
												v452 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v435, v449), 1);
												v453 = i90740f5d083dedc3(cx, fp.wrapping_add(37376), v435, v444, v143, v439, v443, v452);
												v457 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v439), splat(2u32 as u32))));
												v460 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v435, v457), 1);
												v462 = cat_w(sub_r(splat(4294967295u32 as u32), v460), R([vdupq_n_u32(0); 2]));
												v463 = ceq_r(v453, splat(4294967295u32 as u32));
												v464 = v463;
												v465 = bic_r(v435, v464);
												v466 = any(&v465);
												if v466 {
													v475 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v465, v449), 1);
													v478 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v446, splat(1u32 as u32))));
													v481 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v465, v478), 1);
													v483 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(29696), v465, v73, v475, v453, sub_r(v481, splat(1u32 as u32)));
													v485 = bsl_r(v465, lt64s(v483, v462), v463);
													v488 = v485;
													break 'b55;
												} else {
													v488 = v463;
													break 'b55;
												}
											}
											v489 = bsl_r(v435, v488, splat(if false { u32::MAX } else { 0 }));
											v469 = v489;
											break 'b54;
										} else {
											v469 = splat(if false { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									v471 = orr_r(v420, v469);
									v472 = and_r(v414, v471);
									v473 = any(&v472);
									if v473 {
										v491 = (((v144 as u64)) as *const u32).read_unaligned();
										v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v491 as u32), v114), splat(3u32 as u32))));
										stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v495, 1, v472, splat(1879048191u32 as u32));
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i983181ae06f20296(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	id34554e7d1b99310(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98337874f3e9559a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i0aa9b9a17c68c4e9(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i78011a369977b97f(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `runs_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i985eb151ce7c09af(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v2);
			v29 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = iac45f64fe84d3889(cx, fp.wrapping_add(0), v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98a4ab11ad137b93(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i4a2f800bba0423f2(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = ie2709b152df30cdb(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i01f52b41d832f55b(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i78e51d07fa00a125(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98c32b870907640d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i64dbaadb5da408bb(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98fe6c9dca4ed794(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v38: u64;
	let mut v44: R<2>;
	let mut v45: bool;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = i49054f9f38d19005(cx, fp.wrapping_add(2048), v3, a0, a1, a2, a3);
		v15 = 1u64.wrapping_shl(32u64 as u32);
		if ((((v14 & v15)) != 0u64)) {
			(v19, v20, v21, v22) = (0u32, v9, v14, v13);
			'l3: loop {
				'b7: {
					if ((v19 >= 8u32)) {
						v34 = orr_r(v20, v3);
						(v40, v41, v42, v43) = (v34, v21, v19, 4294967295u32);
						break 'b7;
					} else {
						v36 = v19.wrapping_add(1u32);
						v38 = i49054f9f38d19005(cx, fp.wrapping_add(2048), v3, a0, a1, a2, ((v21 as u32)));
						(v40, v41, v42, v43) = (v20, v38, v36, v22);
						break 'b7;
					}
				}
				v44 = bic_r(v3, v40);
				v45 = any(&v44);
				if v45 {
					if ((((v41 & v15)) != 0u64)) {
						(v19, v20, v21, v22) = (v42, v40, v41, v43);
						continue 'l3;
					} else {
						(v25, v26, v27) = (v40, v41, v43);
						break 'b4;
					}
				} else {
					(v25, v26, v27) = (v40, v41, v43);
					break 'b4;
				}
			}
		} else {
			(v25, v26, v27) = (v9, v14, v13);
			break 'b4;
		}
	}
	v28 = bic_r(v3, v25);
	return (if any(&v28) { ((v26 as u32)) } else { v27 });
}

/// `rl_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99181a855574700e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99209c886fd4fe62(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v144: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v171: u32;
	let mut v197: u32;
	let mut v192: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v242: u32;
	let mut v224: u32;
	let mut v250: u32;
	let mut v245: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: u32;
	let mut v295: u32;
	let mut v277: u32;
	let mut v303: u32;
	let mut v298: u32;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v325: u64;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v348: u32;
	let mut v330: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v358: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: u32;
	let mut v401: u32;
	let mut v383: u32;
	let mut v409: u32;
	let mut v404: u32;
	let mut v411: u32;
	let mut v412: u64;
	let mut v413: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v448: u32;
	let mut v450: u32;
	let mut v454: u32;
	let mut v436: u32;
	let mut v462: u32;
	let mut v457: u32;
	let mut v464: u32;
	let mut v465: u64;
	let mut v466: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v484: u64;
	let mut v497: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v501: u32;
	let mut v503: u32;
	let mut v507: u32;
	let mut v489: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v514: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v532: u64;
	let mut v537: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37888);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20992), v10, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v10) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v72 = (((v64.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v73 = ia215259217eebe44(cx, fp.wrapping_add(20992), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v62) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				'b14: {
					v119 = v84.wrapping_add(16u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v120.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v126 = v81.wrapping_add(0u64);
							v127 = (((v126 as u64)) as *const u32).read_unaligned();
							v128 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v127);
							v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v132 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = v130.wrapping_add(128u32.wrapping_mul(v132.wrapping_mul(8u32).wrapping_add(0u32)));
							if v117 {
								v144 = 0u32;
								'l15: loop {
									v146 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v147 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v146);
									v148 = 4u32.wrapping_mul(v144);
									v151 = v147.wrapping_add(((344u32.wrapping_add(v148) as u64)));
									v152 = (((v126 as u64)) as *const u32).read_unaligned();
									v153 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v152);
									v157 = (((v153.wrapping_add(((v136.wrapping_add(v148) as u64))) as u64)) as *const u32).read_unaligned();
									(((v151 as u64)) as *mut u32).write_unaligned(v157);
									if v117 {
										v171 = v144.wrapping_add(1u32);
										if v117 {
											if ((v171 < 32u32)) {
												v144 = v171;
												continue 'l15;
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
							} else {
								break 'b16;
							}
						}
						v160 = v81.wrapping_add(8u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v161);
						v163 = (((v160 as u64)) as *const u32).read_unaligned();
						v164 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v163);
						v166 = (((v164.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v162, v166);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v139 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v139.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v179 = v81.wrapping_add(0u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v180);
							v183 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v185 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = v183.wrapping_add(128u32.wrapping_mul(v185.wrapping_mul(8u32).wrapping_add(1u32)));
							if v117 {
								v197 = 0u32;
								'l26: loop {
									v199 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v200 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v199);
									v201 = 4u32.wrapping_mul(v197);
									v204 = v200.wrapping_add(((344u32.wrapping_add(v201) as u64)));
									v205 = (((v179 as u64)) as *const u32).read_unaligned();
									v206 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v205);
									v210 = (((v206.wrapping_add(((v189.wrapping_add(v201) as u64))) as u64)) as *const u32).read_unaligned();
									(((v204 as u64)) as *mut u32).write_unaligned(v210);
									if v117 {
										v224 = v197.wrapping_add(1u32);
										if v117 {
											if ((v224 < 32u32)) {
												v197 = v224;
												continue 'l26;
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
							} else {
								break 'b27;
							}
						}
						v213 = v81.wrapping_add(12u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v216);
						v219 = (((v217.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v215, v219);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v192 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v232 = v81.wrapping_add(0u64);
							v233 = (((v232 as u64)) as *const u32).read_unaligned();
							v234 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v233);
							v236 = (((v234.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v238 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = v236.wrapping_add(128u32.wrapping_mul(v238.wrapping_mul(8u32).wrapping_add(2u32)));
							if v117 {
								v250 = 0u32;
								'l39: loop {
									v252 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v253 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v252);
									v254 = 4u32.wrapping_mul(v250);
									v257 = v253.wrapping_add(((344u32.wrapping_add(v254) as u64)));
									v258 = (((v232 as u64)) as *const u32).read_unaligned();
									v259 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v258);
									v263 = (((v259.wrapping_add(((v242.wrapping_add(v254) as u64))) as u64)) as *const u32).read_unaligned();
									(((v257 as u64)) as *mut u32).write_unaligned(v263);
									if v117 {
										v277 = v250.wrapping_add(1u32);
										if v117 {
											if ((v277 < 32u32)) {
												v250 = v277;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v266 = v81.wrapping_add(16u64);
						v267 = (((v266 as u64)) as *const u32).read_unaligned();
						v268 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v267);
						v269 = (((v266 as u64)) as *const u32).read_unaligned();
						v270 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v269);
						v272 = (((v270.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v268, v272);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v245 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v245.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v285 = v81.wrapping_add(0u64);
							v286 = (((v285 as u64)) as *const u32).read_unaligned();
							v287 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v286);
							v289 = (((v287.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v291 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v295 = v289.wrapping_add(128u32.wrapping_mul(v291.wrapping_mul(8u32).wrapping_add(3u32)));
							if v117 {
								v303 = 0u32;
								'l52: loop {
									v305 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v306 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v305);
									v307 = 4u32.wrapping_mul(v303);
									v310 = v306.wrapping_add(((344u32.wrapping_add(v307) as u64)));
									v311 = (((v285 as u64)) as *const u32).read_unaligned();
									v312 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v311);
									v316 = (((v312.wrapping_add(((v295.wrapping_add(v307) as u64))) as u64)) as *const u32).read_unaligned();
									(((v310 as u64)) as *mut u32).write_unaligned(v316);
									if v117 {
										v330 = v303.wrapping_add(1u32);
										if v117 {
											if ((v330 < 32u32)) {
												v303 = v330;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v319 = v81.wrapping_add(20u64);
						v320 = (((v319 as u64)) as *const u32).read_unaligned();
						v321 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v320);
						v322 = (((v319 as u64)) as *const u32).read_unaligned();
						v323 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v322);
						v325 = (((v323.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v321, v325);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v298 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v338 = v81.wrapping_add(0u64);
							v339 = (((v338 as u64)) as *const u32).read_unaligned();
							v340 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v339);
							v342 = (((v340.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v344 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v348 = v342.wrapping_add(128u32.wrapping_mul(v344.wrapping_mul(8u32).wrapping_add(4u32)));
							if v117 {
								v356 = 0u32;
								'l65: loop {
									v358 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v359 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v358);
									v360 = 4u32.wrapping_mul(v356);
									v363 = v359.wrapping_add(((344u32.wrapping_add(v360) as u64)));
									v364 = (((v338 as u64)) as *const u32).read_unaligned();
									v365 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v364);
									v369 = (((v365.wrapping_add(((v348.wrapping_add(v360) as u64))) as u64)) as *const u32).read_unaligned();
									(((v363 as u64)) as *mut u32).write_unaligned(v369);
									if v117 {
										v383 = v356.wrapping_add(1u32);
										if v117 {
											if ((v383 < 32u32)) {
												v356 = v383;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v372 = v81.wrapping_add(24u64);
						v373 = (((v372 as u64)) as *const u32).read_unaligned();
						v374 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v373);
						v375 = (((v372 as u64)) as *const u32).read_unaligned();
						v376 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v375);
						v378 = (((v376.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v374, v378);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v351 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v351.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v391 = v81.wrapping_add(0u64);
							v392 = (((v391 as u64)) as *const u32).read_unaligned();
							v393 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v392);
							v395 = (((v393.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v397 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v401 = v395.wrapping_add(128u32.wrapping_mul(v397.wrapping_mul(8u32).wrapping_add(5u32)));
							if v117 {
								v409 = 0u32;
								'l78: loop {
									v411 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v412 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v411);
									v413 = 4u32.wrapping_mul(v409);
									v416 = v412.wrapping_add(((344u32.wrapping_add(v413) as u64)));
									v417 = (((v391 as u64)) as *const u32).read_unaligned();
									v418 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v417);
									v422 = (((v418.wrapping_add(((v401.wrapping_add(v413) as u64))) as u64)) as *const u32).read_unaligned();
									(((v416 as u64)) as *mut u32).write_unaligned(v422);
									if v117 {
										v436 = v409.wrapping_add(1u32);
										if v117 {
											if ((v436 < 32u32)) {
												v409 = v436;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v425 = v81.wrapping_add(28u64);
						v426 = (((v425 as u64)) as *const u32).read_unaligned();
						v427 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v426);
						v428 = (((v425 as u64)) as *const u32).read_unaligned();
						v429 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v428);
						v431 = (((v429.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v427, v431);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v404 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v404.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v444 = v81.wrapping_add(0u64);
							v445 = (((v444 as u64)) as *const u32).read_unaligned();
							v446 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v445);
							v448 = (((v446.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v450 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v454 = v448.wrapping_add(128u32.wrapping_mul(v450.wrapping_mul(8u32).wrapping_add(6u32)));
							if v117 {
								v462 = 0u32;
								'l91: loop {
									v464 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v465 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v464);
									v466 = 4u32.wrapping_mul(v462);
									v469 = v465.wrapping_add(((344u32.wrapping_add(v466) as u64)));
									v470 = (((v444 as u64)) as *const u32).read_unaligned();
									v471 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v470);
									v475 = (((v471.wrapping_add(((v454.wrapping_add(v466) as u64))) as u64)) as *const u32).read_unaligned();
									(((v469 as u64)) as *mut u32).write_unaligned(v475);
									if v117 {
										v489 = v462.wrapping_add(1u32);
										if v117 {
											if ((v489 < 32u32)) {
												v462 = v489;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v478 = v81.wrapping_add(32u64);
						v479 = (((v478 as u64)) as *const u32).read_unaligned();
						v480 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v479);
						v481 = (((v478 as u64)) as *const u32).read_unaligned();
						v482 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v481);
						v484 = (((v482.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v480, v484);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v457 = (((v119 as u64)) as *const u32).read_unaligned();
				if ((((v457.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v497 = v81.wrapping_add(0u64);
						v498 = (((v497 as u64)) as *const u32).read_unaligned();
						v499 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v498);
						v501 = (((v499.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v503 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v507 = v501.wrapping_add(128u32.wrapping_mul(v503.wrapping_mul(8u32).wrapping_add(7u32)));
						if v117 {
							v510 = 0u32;
							'l103: loop {
								v512 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v513 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v512);
								v514 = 4u32.wrapping_mul(v510);
								v517 = v513.wrapping_add(((344u32.wrapping_add(v514) as u64)));
								v518 = (((v497 as u64)) as *const u32).read_unaligned();
								v519 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v518);
								v523 = (((v519.wrapping_add(((v507.wrapping_add(v514) as u64))) as u64)) as *const u32).read_unaligned();
								(((v517 as u64)) as *mut u32).write_unaligned(v523);
								if v117 {
									v537 = v510.wrapping_add(1u32);
									if v117 {
										if ((v537 < 32u32)) {
											v510 = v537;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v526 = v81.wrapping_add(36u64);
					v527 = (((v526 as u64)) as *const u32).read_unaligned();
					v528 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v527);
					v529 = (((v526 as u64)) as *const u32).read_unaligned();
					v530 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v529);
					v532 = (((v530.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v528, v532);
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

/// `st_grouped`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i993d964ca2a82940(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: bool;
	'b5: {
		v0 = k;
		v12 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v14 = ((v12 & 234881024u32)).wrapping_shr(25u32 as u32);
		v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 == 6u32);
		if v18 {
			v20 = (v14 == 1u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (v14 == 2u32);
				v23 = v26;
				break 'b5;
			}
		} else {
			v23 = v18;
			break 'b5;
		}
	}
	return v23;
}

/// `packed_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9948347530c41256(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i0edadd52b1c73f77(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `po_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i996dfeb6bc640627(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v41: u32;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v373: u64;
	let mut v150: R<4>;
	let mut v364: u64;
	let mut v152: R<4>;
	let mut v367: u64;
	let mut v154: R<4>;
	let mut v370: u64;
	let mut v156: R<4>;
	let mut v375: u64;
	let mut v158: R<4>;
	let mut v366: u64;
	let mut v160: R<4>;
	let mut v369: u64;
	let mut v162: R<4>;
	let mut v372: u64;
	let mut v164: R<4>;
	let mut v365: u64;
	let mut v166: R<4>;
	let mut v368: u64;
	let mut v168: R<4>;
	let mut v371: u64;
	let mut v170: R<4>;
	let mut v374: u64;
	let mut v172: R<2>;
	let mut v186: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v313: bool;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v315: R<2>;
	let mut v231: u32;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v316: R<2>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v232: bool;
	let mut v352: u32;
	let mut v355: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v360: R<2>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v41 = 0u32;
		v50 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a5));
		v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v52), 1);
		v57 = add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), a5));
		v58 = add_r(v55, splat(16u32 as u32));
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v55, splat(20u32 as u32));
		v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v55, splat(36u32 as u32));
		v69 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v66), 1);
		v70 = add_r(v55, splat(40u32 as u32));
		v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v70), 1);
		v74 = add_r(v57, splat(416u32 as u32));
		v76 = add64(splat64(a2 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
		v77 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v74), 1);
		{ let i = words2(v74); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v79 = ceq_r(v65, splat(0u32 as u32));
		v81 = orr_r(v79, ceq_r(v65, splat(5u32 as u32)));
		v83 = orr_r(v81, ceq_r(v65, splat(6u32 as u32)));
		v85 = orr_r(v83, ceq_r(v65, splat(10u32 as u32)));
		v88 = ceq_r(orr_r(v85, ceq_r(v65, splat(11u32 as u32))), R([vdupq_n_u32(0); 2]));
		v90 = and_r(v88, cne_r(v65, splat(7u32 as u32)));
		v93 = ceq_r(and_r(v90, cne_r(v65, splat(9u32 as u32))), R([vdupq_n_u32(0); 2]));
		v94 = v93;
		v95 = bic_r(v8, v94);
		v98 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v69)), splat(12u32 as u32));
		v101 = ldg_u32_o(base_on(&v95, 0u64.wrapping_add((a1 as u64))), ix_on(v95, v98), 1);
		v104 = orr_r(v93, cne_r(v101, splat(0u32 as u32)));
		v105 = and_r(v8, v104);
		v106 = any(&v105);
		if v106 {
			v108 = add_r(v57, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v108, 1, v105, splat(0u32 as u32));
			v114 = v105;
			break 'b3;
		} else {
			v114 = v25;
			break 'b3;
		}
	}
	v115 = bic_r(v8, v114);
	v116 = any(&v115);
	if v116 {
		v118 = fla((fp as u64).wrapping_add(10240), 128);
		v119 = (fp as u64).wrapping_add(10240);
		v120 = (fp as u64).wrapping_add(36864);
		i30dd8311b0f630b8(cx, fp.wrapping_add(24576), v115, a0, a1, a3, a2, a5, v55, v119.wrapping_sub(v120));
		v124 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v126 = ceq_r(v124, splat(0u32 as u32));
		v127 = and_r(v115, v126);
		v128 = orr_r(v114, v127);
		v129 = bic_r(v115, v128);
		v130 = any(&v129);
		if v130 {
			'b10: {
				v134 = ceq_r(v61, splat(4294967295u32 as u32));
				v135 = bic_r(v129, v134);
				v138 = bsl_w(v135, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v61, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v139 = add_r(v57, splat(420u32 as u32));
				v142 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v129, v139), 1);
				v143 = cat_w(v142, R([vdupq_n_u32(0); 2]));
				v145 = eq64(v143, splat64(0u64 as u64));
				v146 = and_r(v129, v145);
				v147 = bsl_w(v146, splat64(1u64 as u64), v143);
				v148 = fla((fp as u64).wrapping_add(18944), 4);
				v373 = (fp as u64).wrapping_add(18944);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v150 = fla((fp as u64).wrapping_add(19200), 4);
				v364 = (fp as u64).wrapping_add(19200);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v152 = fla((fp as u64).wrapping_add(19456), 4);
				v367 = (fp as u64).wrapping_add(19456);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v154 = fla((fp as u64).wrapping_add(19712), 4);
				v370 = (fp as u64).wrapping_add(19712);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v156 = fla((fp as u64).wrapping_add(20224), 4);
				v375 = (fp as u64).wrapping_add(20224);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v158 = fla((fp as u64).wrapping_add(20480), 4);
				v366 = (fp as u64).wrapping_add(20480);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v160 = fla((fp as u64).wrapping_add(20736), 4);
				v369 = (fp as u64).wrapping_add(20736);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v162 = fla((fp as u64).wrapping_add(20992), 4);
				v372 = (fp as u64).wrapping_add(20992);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v164 = fla((fp as u64).wrapping_add(21248), 4);
				v365 = (fp as u64).wrapping_add(21248);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v166 = fla((fp as u64).wrapping_add(21504), 4);
				v368 = (fp as u64).wrapping_add(21504);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v168 = fla((fp as u64).wrapping_add(21760), 4);
				v371 = (fp as u64).wrapping_add(21760);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v170 = fla((fp as u64).wrapping_add(22016), 4);
				v374 = (fp as u64).wrapping_add(22016);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v129, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v172 = add_r(v57, splat(1704u32 as u32));
				stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v129, splat64(0u64 as u64));
				if ((a6 != 0u64)) {
					i5b9fc9884bce192a(cx, fp.wrapping_add(24576), v129, a2, v57, a6, a5);
					v186 = splat(4u32 as u32);
					break 'b10;
				} else {
					'b14: {
						v181 = icaa5b7b96b87018f(cx, fp.wrapping_add(24576), v129, splat64(a0 as u64), v118, v138, splat(0u32 as u32), v364, v365, splat64(a2 as u64), false, v366);
						v182 = v181;
						v183 = and_r(v129, v182);
						v184 = any(&v183);
						if v184 {
							v214 = icaa5b7b96b87018f(cx, fp.wrapping_add(24576), v183, splat64(a0 as u64), v118, v138, splat(1u32 as u32), v367, v368, splat64(a2 as u64), false, v369);
							v215 = bsl_r(v183, v214, v181);
							v218 = v215;
							break 'b14;
						} else {
							v218 = v181;
							break 'b14;
						}
					}
					'b22: {
						v219 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
						v222 = orr_r(v219, ceq_r(v218, R([vdupq_n_u32(0); 2])));
						v223 = and_r(v129, v222);
						v224 = bic_r(v129, v222);
						v225 = any(&v223);
						if v225 {
							i32dc5d4a9bda4482(cx, fp.wrapping_add(24576), v223, a2, v57);
							{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v223, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v223, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v231 = 3u32;
							break 'b22;
						} else {
							v231 = v41;
							break 'b22;
						}
					}
					v232 = any(&v224);
					if v232 {
						'b32: {
							v234 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v235 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v236 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v237 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v238 = clt_r(v234, v236);
							v239 = ceq_r(v234, v236);
							v243 = orr_r(v238, and_r(v239, lt64(v235, v237)));
							v244 = bic_r(v224, v243);
							v245 = bsl_r(v244, splat(0u32 as u32), splat(1u32 as u32));
							v246 = and_r(v224, v243);
							v247 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v248 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v249 = bsl_w(v244, v248, v247);
							v250 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v251 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v252 = bsl_r(v244, v251, v250);
							v254 = bsl_r(v224, bsl_r(v244, splat(1u32 as u32), splat(2u32 as u32)), splat(v231 as u32));
							v255 = ceq_r(v77, splat(2u32 as u32));
							v256 = v255;
							v257 = bic_r(v224, v256);
							v258 = any(&v257);
							if v258 {
								v261 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v263 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(24576), v257, shr64(v261, (16u64 as u32) % 64), v147);
								v265 = bsl_r(v257, ge64(v263, splat64(250u64 as u64)), v255);
								v268 = v265;
								break 'b32;
							} else {
								v268 = v255;
								break 'b32;
							}
						}
						'b35: {
							v269 = v268;
							v270 = and_r(v224, v269);
							v271 = any(&v270);
							if v271 {
								v275 = ifa6581627391c955(cx, fp.wrapping_add(24576), v270, splat64(a0 as u64), v118, v138, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
								v276 = bsl_r(v270, v275, v268);
								v279 = v276;
								break 'b35;
							} else {
								v279 = v268;
								break 'b35;
							}
						}
						'b38: {
							v280 = v279;
							v281 = and_r(v224, v280);
							v282 = any(&v281);
							if v282 {
								v284 = icaa5b7b96b87018f(cx, fp.wrapping_add(24576), v281, splat64(a0 as u64), v118, v138, splat(2u32 as u32), v370, v371, splat64(a2 as u64), false, v372);
								v285 = bsl_r(v281, v284, v279);
								v288 = v285;
								break 'b38;
							} else {
								v288 = v279;
								break 'b38;
							}
						}
						'b41: {
							v289 = v288;
							v290 = and_r(v224, v289);
							v291 = any(&v290);
							if v291 {
								v293 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v294 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v295 = clt_r(v293, v252);
								v296 = ceq_r(v293, v252);
								v300 = bsl_r(v290, orr_r(v295, and_r(v296, lt64(v294, v249))), v288);
								v303 = v300;
								break 'b41;
							} else {
								v303 = v288;
								break 'b41;
							}
						}
						v304 = v303;
						v305 = and_r(v224, v304);
						v306 = bsl_r(v305, splat(2u32 as u32), v245);
						v307 = bsl_r(v305, splat(5u32 as u32), v254);
						v308 = icaa5b7b96b87018f(cx, fp.wrapping_add(24576), v224, splat64(a0 as u64), v118, v138, v306, v373, v374, splat64(a2 as u64), true, v375);
						v186 = v307;
						break 'b10;
					} else {
						v186 = splat(v231 as u32);
						break 'b10;
					}
				}
			}
			v187 = add_r(v57, splat(0u32 as u32));
			v189 = add64(splat64(a2 as u64), cat_w(v187, R([vdupq_n_u32(0); 2])));
			v190 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v187, 1, v129, shr64(v190, (16u64 as u32) % 64));
			v193 = add_r(v57, splat(8u32 as u32));
			v195 = add64(splat64(a2 as u64), cat_w(v193, R([vdupq_n_u32(0); 2])));
			v196 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v193, 1, v129, shr64(v196, (16u64 as u32) % 64));
			v199 = add_r(v57, splat(16u32 as u32));
			v201 = add64(splat64(a2 as u64), cat_w(v199, R([vdupq_n_u32(0); 2])));
			{ let i = words2(v199); stj_u32(v129, v186, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v203 = add_r(v57, splat(20u32 as u32));
			v205 = add64(splat64(a2 as u64), cat_w(v203, R([vdupq_n_u32(0); 2])));
			v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v203, 1, v129, v206);
			v208 = add_r(v55, splat(44u32 as u32));
			v210 = add64(splat64(a1 as u64), cat_w(v208, R([vdupq_n_u32(0); 2])));
			v211 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v208), 1);
			v212 = add_r(v55, splat(48u32 as u32));
			(v310, v311, v312) = (v129, 0u32, v212);
			'l13: loop {
				'b21: {
					v313 = any(&v310);
					if v313 {
						v329 = add_r(v55, splat(24u32 as u32));
						v332 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v310, v329), 1);
						v334 = clt_r(splat(v311 as u32), v332);
						v335 = and_r(v310, v334);
						v336 = any(&v335);
						if v336 {
							v339 = add_r(v312, splat(8u32 as u32));
							v342 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v335, v339), 1);
							v347 = bsl_r(v335, add_r(v312, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v342)))), v312);
							v348 = bic_r(v335, v128);
							v349 = any(&v348);
							if v349 {
								v352 = v311.wrapping_add(1u32);
								(v310, v311, v312) = (v348, v352, v347);
								continue 'l13;
							} else {
								v315 = v347;
								break 'b21;
							}
						} else {
							v315 = v312;
							break 'b21;
						}
					} else {
						v315 = v312;
						break 'b21;
					}
				}
				'b29: {
					v316 = add_r(v315, splat(12u32 as u32));
					v318 = add64(splat64(a1 as u64), cat_w(v316, R([vdupq_n_u32(0); 2])));
					v319 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v316), 1);
					v320 = and_r(v319, splat(16777216u32 as u32));
					v321 = add_r(v57, splat(24u32 as u32));
					v322 = add_r(v57, splat(1712u32 as u32));
					v323 = i4d50828aa3399d12(cx, fp.wrapping_add(24576), v129, a0, a1, v69, v73, v55, a2, v321, v322, true);
					v325 = cne_r(v323, splat(0u32 as u32));
					v326 = and_r(v129, v325);
					v327 = any(&v326);
					if v327 {
						v355 = i4d50828aa3399d12(cx, fp.wrapping_add(24576), v326, a0, a1, v69, v73, v55, a2, v321, v322, false);
						{ let i = words2(v199); stj_u32(v326, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b29;
					} else {
						break 'b29;
					}
				}
				{ let i = words2(v208); stj_u32(v129, v211, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v360 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v316), 1);
				{ let i = words2(v316); stj_u32(v129, orr_r(v360, v320), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i996fd6975afa2d7c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: R<4>, a4: R<4>, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v33: R<2>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v33 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = (fp as u64).wrapping_add(20480);
			v24 = (fp as u64).wrapping_add(65536);
			i763db3d469950cec(cx, fp.wrapping_add(33792), v0, a0, v18, 0u32, a1, 1u32, a2, v23.wrapping_sub(v24));
			v27 = fla((fp as u64).wrapping_add(20480), 384);
			v28 = (l64(v27)[first(&v0) & 7] as u64);
			core::ptr::copy((v28 as u64) as *const u8, (v23 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 384), [(v23 as u64); 8], &v0, 384);
			v31 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v0, v22);
			(v35, v36, v37, v38) = (v0, v31, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v47 = cne_r(v36, splat(4294967295u32 as u32));
						v48 = and_r(v35, v47);
						v49 = any(&v48);
						if v49 {
							'b12: {
								v52 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v48, a0, splat(v18 as u32), v36, splat(2u32 as u32));
								v53 = eq64(v52, a3);
								v54 = v53;
								v55 = and_r(v48, v54);
								v56 = any(&v55);
								if v56 {
									v59 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v55, a0, splat(v18 as u32), v36, splat(3u32 as u32));
									v61 = bsl_r(v55, eq64(v59, a4), v53);
									v64 = v61;
									break 'b12;
								} else {
									v64 = v53;
									break 'b12;
								}
							}
							'b15: {
								v65 = v64;
								v66 = and_r(v48, v65);
								v67 = any(&v66);
								if v67 {
									v69 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v66, a0, splat(v18 as u32), v36, splat(4u32 as u32));
									v71 = bsl_r(v66, eq64(v69, splat64(a5 as u64)), v64);
									v74 = v71;
									break 'b15;
								} else {
									v74 = v64;
									break 'b15;
								}
							}
							'b18: {
								v75 = v74;
								v76 = and_r(v48, v75);
								v77 = any(&v76);
								if v77 {
									v79 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v76, a0, splat(v18 as u32), v36, splat(5u32 as u32));
									v81 = bsl_r(v76, (lo::<2, 4>(v79)), v37);
									v82 = orr_r(v38, v76);
									(v85, v86) = (v82, v81);
									break 'b18;
								} else {
									(v85, v86) = (v38, v37);
									break 'b18;
								}
							}
							v87 = bic_r(v48, v85);
							v88 = any(&v87);
							if v88 {
								v90 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v87, v22);
								(v35, v36, v37, v38) = (v87, v90, v86, v85);
								continue 'l4;
							} else {
								(v41, v42) = (v85, v86);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v0, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v33 = v44;
				break 'b3;
			}
		}
	}
	return v33;
}


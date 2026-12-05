//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn i29c75dde91c04f6a(cx: Cx) {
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
	i87340bbc444f0aaf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_encplan_items_inner`, called.
pub(super) unsafe fn i29e54d0fd36bf211(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i0d4cf1ec24ba9bfa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_cmp`, called.
pub(super) unsafe fn i2a074045a945dc08(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v60: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(v20, splat(v17 as u32));
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = add_r(splat(48u32 as u32), v20);
					v40 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v33, v37), 1);
					v41 = v40;
					v42 = ib2bc59c39970b026(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v41);
					v43 = ib2bc59c39970b026(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v33, v45);
					v48 = lt64s(v42, v43);
					v49 = and_r(v46, v48);
					v50 = bic_r(v46, v48);
					v52 = bsl_r(v50, splat((1i64 as i32) as u32), bsl_r(v49, splat((-1i64 as i32) as u32), v21));
					v53 = bsl_r(v46, v52, v22);
					v54 = orr_r(v23, v46);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v55, v60, v52, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `runs_index`, called.
pub(super) unsafe fn i2a30f8cecfc7549a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v173: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v243: R<2>;
	let mut v249: R<2>;
	let mut v247: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v326: R<2>;
	let mut v185: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v286: R<2>;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, splat(a1 as u32));
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
				v88 = i0a3c009a254365c0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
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
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words2(v100)[last(&v18)] as u32));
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
										v150 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, a0, splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<2, 4>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v144); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, splat64(v108 as u64))), v144, v164);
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
								v227 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<2, 4>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<2, 4>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<2, 4>(shr64(v237, (32u64 as u32) % 64));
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
								v260 = { let a = [(v259 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words2(v249); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words2(v249); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words2(v255); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words2(v255); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
					{ let a = [(v307 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v223); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<2, 4>(v313);
			v316 = { let a = [(v314 as u64); 8]; let xs = words2(v315); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn i2aa868def189834c(cx: Cx) {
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
	i4d382a1ddea57a23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_walk`, called.
pub(super) unsafe fn i2ac42197cee4a283(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v68: R<2>;
	let mut v76: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v290: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v318: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v378: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: i64;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v49 = cne_r(and_r(v46, splat(65535u32 as u32)), splat(21u32 as u32));
		v50 = and_r(v1, v49);
		v51 = any(&v50);
		if v51 {
			sta_u32(a3, v50, a2);
			(v56, v57) = (v50, 4u32);
			break 'b3;
		} else {
			(v56, v57) = (v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v58 = bic_r(v1, v56);
		v59 = any(&v58);
		if v59 {
			v61 = add64(a0, splat64(8u64 as u64));
			v62 = lda_u64(v61, v58);
			v63 = add64(a0, splat64(32u64 as u64));
			v64 = lda_u64(v61, v58);
			v65 = i2cd4e14e28a40993(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
							v95 = bsl_r(v87, R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v72);
							v97 = ceq_r(v95, splat(26u32 as u32));
							v98 = and_r(v87, v97);
							v100 = ceq_r(v73, splat(0u32 as u32));
							v101 = and_r(v98, v100);
							v102 = bic_r(v98, v100);
							v104 = bsl_r(v102, v75, bsl_r(v101, v71, v74));
							v105 = bsl_r(v98, v104, v75);
							v107 = bsl_r(v98, add_r(v73, splat(1u32 as u32)), v73);
							v108 = bic_r(v87, v56);
							v109 = any(&v108);
							if v109 {
								v112 = i9ebdac4bfc8bf426(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
								v113 = bsl_r(v108, v112, v71);
								(v70, v71, v72, v73, v74, v75) = (v108, v113, v95, v107, v104, v105);
								continue 'l6;
							} else {
								(v78, v79) = (v107, v105);
								break 'b12;
							}
						} else {
							(v78, v79) = (v73, v75);
							break 'b12;
						}
					} else {
						(v78, v79) = (v73, v75);
						break 'b12;
					}
				}
				'b17: {
					v81 = cne_r(v78, splat(1u32 as u32));
					v82 = and_r(v58, v81);
					v83 = any(&v82);
					if v83 {
						sta_u32(a3, v82, a2);
						v117 = bsl_r(v82, splat(5u32 as u32), splat(v57 as u32));
						v118 = orr_r(v56, v82);
						(v121, v122) = (v118, v117);
						break 'b17;
					} else {
						(v121, v122) = (v56, splat(v57 as u32));
						break 'b17;
					}
				}
				v123 = bic_r(v58, v121);
				v124 = any(&v123);
				if v124 {
					'b22: {
						v126 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v123, a0, v79, 29u32);
						v128 = cne_r(v126, splat(4294967295u32 as u32));
						v129 = and_r(v123, v128);
						v130 = any(&v129);
						if v130 {
							sta_u32(a3, v129, v79);
							v134 = bsl_r(v129, splat(6u32 as u32), v122);
							v135 = orr_r(v121, v129);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v121, v122);
							break 'b22;
						}
					}
					v140 = bic_r(v123, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v140, a0, a2, 28u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, a2);
								v151 = bsl_r(v146, splat(7u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							v160 = fla((cx.fp as u64).wrapping_add(1792), 8);
							v161 = i2e99115d20b71f5c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v157, a0, v79, v160, a3);
							v163 = cne_r(v161, splat(4294967295u32 as u32));
							v164 = and_r(v157, v163);
							v165 = bsl_r(v164, v161, v156);
							v166 = orr_r(v155, v164);
							v167 = bic_r(v157, v166);
							v168 = any(&v167);
							if v168 {
								'b34: {
									v171 = add64(a0, splat64(168u64 as u64));
									v172 = lda_u64(v171, v167);
									v173 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v174 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
									i80e2534fc8fa6bb9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v167, a1, 0u32, v172, v173, v174, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v176 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v167, a0, v79, 30u32);
									v178 = cne_r(v176, splat(4294967295u32 as u32));
									v179 = and_r(v167, v178);
									v180 = any(&v179);
									if v180 {
										v183 = i38c93be48f0c052f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v179, a0, a1, a2, splat((-1i64 as i32) as u32), v176, a3);
										v185 = cne_r(v183, splat(4294967295u32 as u32));
										v186 = and_r(v179, v185);
										v187 = bsl_r(v186, v183, v165);
										v188 = orr_r(v166, v186);
										(v191, v192) = (v188, v187);
										break 'b34;
									} else {
										(v191, v192) = (v166, v165);
										break 'b34;
									}
								}
								v193 = bic_r(v167, v191);
								v194 = any(&v193);
								if v194 {
									v196 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v193, a0, a2, 27u32);
									v198 = ceq_r(v196, splat(4294967295u32 as u32));
									v199 = and_r(v193, v198);
									v200 = bsl_r(v199, splat(4294967295u32 as u32), v192);
									v201 = orr_r(v191, v199);
									v202 = bic_r(v193, v201);
									v203 = any(&v202);
									if v203 {
										'b41: {
											v206 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v202, a0, v196);
											v209 = cne_r(and_r(v206, splat(65535u32 as u32)), splat(23u32 as u32));
											v210 = and_r(v202, v209);
											v211 = any(&v210);
											if v211 {
												sta_u32(a3, v210, v196);
												v215 = bsl_r(v210, splat(8u32 as u32), v200);
												v216 = orr_r(v201, v210);
												(v219, v220) = (v216, v215);
												break 'b41;
											} else {
												(v219, v220) = (v201, v200);
												break 'b41;
											}
										}
										v221 = bic_r(v202, v219);
										v222 = any(&v221);
										if v222 {
											v224 = lda_u64(v61, v221);
											v225 = lda_u64(v61, v221);
											v226 = i2cd4e14e28a40993(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v221, v224, v63, v225, v196);
											(v229, v230, v231, v232, v233, v234, v235, v236) = (v221, v226, v219, splat(v8 as u32), splat((0i64 as i32) as u32), v220, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v237 = any(&v229);
													if v237 {
														v245 = cne_r(v230, splat(4294967295u32 as u32));
														v246 = and_r(v229, v245);
														v247 = any(&v246);
														if v247 {
															'b54: {
																v250 = i10d6aa4c40bf5021(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v246, a0, v230);
																v252 = ceq_r(v250, R([vdupq_n_u32(0); 2]));
																v253 = and_r(v246, v252);
																v254 = bic_r(v246, v253);
																v255 = bic_r(v254, v231);
																v256 = any(&v255);
																if v256 {
																	'b55: {
																		v259 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v255, a0, v230);
																		v261 = bsl_r(v255, and_r(v259, splat(65535u32 as u32)), v232);
																		v263 = ceq_r(v261, splat(25u32 as u32));
																		v264 = and_r(v255, v263);
																		v265 = bic_r(v255, v263);
																		v266 = any(&v264);
																		if v266 {
																			v279 = lda_u64(add64(a0, splat64(176u64 as u64)), v264);
																			v280 = ide38c17cf14f4278(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v264, a0, a1, a2, v233, v279, v230, a3);
																			v282 = cne_r(v280, splat(4294967295u32 as u32));
																			v283 = and_r(v264, v282);
																			v284 = bsl_r(v283, v280, v234);
																			v285 = orr_r(v231, v283);
																			(v288, v289) = (v284, v285);
																			break 'b55;
																		} else {
																			(v288, v289) = (v234, v231);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v290 = any(&v265);
																		if v290 {
																			'b65: {
																				v293 = ceq_r(v261, splat(26u32 as u32));
																				v294 = and_r(v265, v293);
																				v295 = bic_r(v265, v293);
																				v296 = any(&v294);
																				if v296 {
																					'b66: {
																						v308 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v294, a0, v230, 33u32);
																						v310 = ceq_r(v308, splat(4294967295u32 as u32));
																						v311 = and_r(v294, v310);
																						v312 = any(&v311);
																						if v312 {
																							sta_u32(a3, v311, v230);
																							v321 = bsl_r(v311, splat(9u32 as u32), v288);
																							v322 = orr_r(v289, v311);
																							(v325, v326) = (v322, v321);
																							break 'b66;
																						} else {
																							(v325, v326) = (v289, v288);
																							break 'b66;
																						}
																					}
																					v327 = bic_r(v294, v253);
																					v328 = bic_r(v327, v325);
																					v329 = any(&v328);
																					if v329 {
																						'b78: {
																							v331 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v328, a0, v308);
																							v333 = bsl_r(v328, and_r(v331, splat(65535u32 as u32)), v235);
																							v335 = cne_r(v333, splat(25u32 as u32));
																							v336 = and_r(v328, v335);
																							v337 = any(&v336);
																							if v337 {
																								sta_u32(a3, v336, v308);
																								v341 = bsl_r(v336, splat(10u32 as u32), v326);
																								v342 = orr_r(v325, v336);
																								(v345, v346) = (v342, v341);
																								break 'b78;
																							} else {
																								(v345, v346) = (v325, v326);
																								break 'b78;
																							}
																						}
																						v347 = bic_r(v328, v253);
																						v348 = bic_r(v347, v345);
																						v349 = any(&v348);
																						if v349 {
																							v352 = lda_u64(add64(a0, splat64(184u64 as u64)), v348);
																							v353 = ide38c17cf14f4278(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, a0, a1, a2, v233, v352, v308, a3);
																							v355 = cne_r(v353, splat(4294967295u32 as u32));
																							v356 = and_r(v348, v355);
																							v357 = bsl_r(v356, v353, v346);
																							v358 = orr_r(v345, v356);
																							(v315, v316, v317) = (v357, v358, v333);
																							break 'b65;
																						} else {
																							(v315, v316, v317) = (v346, v345, v333);
																							break 'b65;
																						}
																					} else {
																						(v315, v316, v317) = (v326, v325, v235);
																						break 'b65;
																					}
																				} else {
																					(v315, v316, v317) = (v288, v289, v235);
																					break 'b65;
																				}
																			}
																			v318 = any(&v295);
																			if v318 {
																				'b77: {
																					v362 = ceq_r(v261, splat(27u32 as u32));
																					v363 = and_r(v295, v362);
																					v364 = bic_r(v295, v362);
																					v365 = any(&v363);
																					if v365 {
																						'b79: {
																							v368 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v363, a0, v230, 35u32);
																							v370 = ceq_r(v368, splat(4294967295u32 as u32));
																							v371 = and_r(v363, v370);
																							v372 = any(&v371);
																							if v372 {
																								sta_u32(a3, v371, v230);
																								v381 = bsl_r(v371, splat(11u32 as u32), v315);
																								v382 = orr_r(v316, v371);
																								(v385, v386) = (v382, v381);
																								break 'b79;
																							} else {
																								(v385, v386) = (v316, v315);
																								break 'b79;
																							}
																						}
																						v387 = bic_r(v363, v253);
																						v388 = bic_r(v387, v385);
																						v389 = any(&v388);
																						if v389 {
																							v391 = lda_u64(v171, v388);
																							v392 = sx64(v233);
																							v393 = ((-1i64 as i32) as i64);
																							v395 = lda_u64(add64(a0, splat64(192u64 as u64)), v388);
																							v396 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v388, a0, v368);
																							i80e2534fc8fa6bb9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v388, a1, 1u32, v391, v173, v392, v393, v395, v396);
																							(v400, v401, v402, v403, v404) = (v388, splat(0u32 as u32), v236, v386, v385);
																							'l86: loop {
																								v405 = any(&v400);
																								if v405 {
																									v408 = clt_r(v401, splat(2u32 as u32));
																									v409 = and_r(v400, v408);
																									v410 = any(&v409);
																									if v410 {
																										'b93: {
																											v414 = ceq_r(v401, splat(0u32 as u32));
																											v415 = and_r(v409, v414);
																											v416 = bic_r(v409, v414);
																											v418 = bsl_r(v416, splat(36u32 as u32), bsl_r(v415, splat(34u32 as u32), v402));
																											v419 = (words2(v418)[first(&v409) & 7] as u32);
																											v420 = i78bd6bbe25ff6a0a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v409, a0, v230, v419);
																											v422 = ceq_r(v420, splat(4294967295u32 as u32));
																											v423 = and_r(v409, v422);
																											v424 = any(&v423);
																											if v424 {
																												sta_u32(a3, v423, v230);
																												v428 = bsl_r(v423, splat(12u32 as u32), v403);
																												v429 = orr_r(v404, v423);
																												(v432, v433) = (v429, v428);
																												break 'b93;
																											} else {
																												(v432, v433) = (v404, v403);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v434 = bic_r(v409, v432);
																											v435 = any(&v434);
																											if v435 {
																												v437 = lda_u64(v171, v434);
																												v438 = cat_w(v401, R([vdupq_n_u32(0); 2]));
																												i80e2534fc8fa6bb9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v434, a1, 2u32, v437, v173, v392, v393, v438, cat_w(v420, R([vdupq_n_u32(0); 2])));
																												v441 = ief7a010be5030cfa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v434, a0, a1, v420, a3);
																												v443 = cne_r(v441, splat(4294967295u32 as u32));
																												v444 = and_r(v434, v443);
																												v445 = bsl_r(v444, v441, v433);
																												v446 = orr_r(v432, v444);
																												(v449, v450) = (v446, v445);
																												break 'b96;
																											} else {
																												(v449, v450) = (v432, v433);
																												break 'b96;
																											}
																										}
																										v451 = bic_r(v409, v449);
																										v452 = any(&v451);
																										if v452 {
																											v455 = bsl_r(v451, add_r(v401, splat(1u32 as u32)), v401);
																											(v400, v401, v402, v403, v404) = (v451, v455, v418, v450, v449);
																											continue 'l86;
																										} else {
																											(v375, v376, v377) = (v450, v449, v418);
																											break 'b77;
																										}
																									} else {
																										(v375, v376, v377) = (v403, v404, v402);
																										break 'b77;
																									}
																								} else {
																									(v375, v376, v377) = (v403, v404, v402);
																									break 'b77;
																								}
																							}
																						} else {
																							(v375, v376, v377) = (v386, v385, v236);
																							break 'b77;
																						}
																					} else {
																						(v375, v376, v377) = (v315, v316, v236);
																						break 'b77;
																					}
																				}
																				v378 = any(&v364);
																				if v378 {
																					sta_u32(a3, v364, v230);
																					v459 = bsl_r(v364, splat(13u32 as u32), v375);
																					v460 = orr_r(v376, v364);
																					(v299, v300, v301, v302) = (v460, v459, v317, v377);
																					break 'b62;
																				} else {
																					(v299, v300, v301, v302) = (v376, v375, v317, v377);
																					break 'b62;
																				}
																			} else {
																				(v299, v300, v301, v302) = (v316, v315, v317, v236);
																				break 'b62;
																			}
																		} else {
																			(v299, v300, v301, v302) = (v289, v288, v235, v236);
																			break 'b62;
																		}
																	}
																	v303 = bic_r(v255, v253);
																	v304 = bic_r(v303, v299);
																	v306 = bsl_r(v304, add_r(v233, splat((1i64 as i32) as u32)), v233);
																	(v269, v270, v271, v272, v273, v274) = (v299, v261, v306, v300, v301, v302);
																	break 'b54;
																} else {
																	(v269, v270, v271, v272, v273, v274) = (v231, v232, v233, v234, v235, v236);
																	break 'b54;
																}
															}
															v275 = bic_r(v246, v269);
															v276 = any(&v275);
															if v276 {
																v463 = i9ebdac4bfc8bf426(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v275, a0, v196, v230);
																v464 = bsl_r(v275, v463, v230);
																(v229, v230, v231, v232, v233, v234, v235, v236) = (v275, v464, v269, v270, v271, v272, v273, v274);
																continue 'l44;
															} else {
																(v239, v240) = (v269, v272);
																break 'b49;
															}
														} else {
															(v239, v240) = (v231, v234);
															break 'b49;
														}
													} else {
														(v239, v240) = (v231, v234);
														break 'b49;
													}
												}
												v241 = bic_r(v221, v239);
												v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
												v68 = v242;
												break 'b7;
											}
										} else {
											v68 = v220;
											break 'b7;
										}
									} else {
										v68 = v200;
										break 'b7;
									}
								} else {
									v68 = v192;
									break 'b7;
								}
							} else {
								v68 = v165;
								break 'b7;
							}
						} else {
							v68 = v156;
							break 'b7;
						}
					} else {
						v68 = v139;
						break 'b7;
					}
				} else {
					v68 = v122;
					break 'b7;
				}
			}
		} else {
			v68 = splat(v57 as u32);
			break 'b7;
		}
	}
	return v68;
}

/// `ch_view_of`, called.
pub(super) unsafe fn i2b28bc86a3aba6a6(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v15: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	v1 = k;
	v6 = 0u32;
	v7 = R([vdupq_n_u32(0); 2]);
	v15 = 0i64;
	(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), v7);
	'l1: loop {
		'b6: {
			v27 = any(&v18);
			if v27 {
				v35 = clt_r(v19, splat(7u32 as u32));
				v36 = and_r(v18, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v41 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v19));
						v43 = add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v41), 1);
						v46 = bsl_w(v36, cat_w(v44, R([vdupq_n_u32(0); 2])), v20);
						v47 = ne64(v46, splat64((0i64 as i64) as u64));
						v48 = v47;
						v49 = and_r(v36, v48);
						v50 = any(&v49);
						if v50 {
							v53 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v49, v41), 1);
							v55 = bsl_w(v49, cat_w(v53, R([vdupq_n_u32(0); 2])), v21);
							v57 = bsl_r(v49, eq64(v55, a1), v47);
							(v60, v61) = (v57, v55);
							break 'b9;
						} else {
							(v60, v61) = (v47, v21);
							break 'b9;
						}
					}
					'b12: {
						v62 = v60;
						v63 = and_r(v36, v62);
						v64 = any(&v63);
						if v64 {
							v67 = ceq_r(v19, splat(0u32 as u32));
							v68 = and_r(v63, v67);
							v69 = bic_r(v63, v67);
							v70 = bsl_r(v68, splat(5u32 as u32), v22);
							v71 = ceq_r(v19, splat(2u32 as u32));
							v74 = orr_r(v71, ceq_r(v19, splat(3u32 as u32)));
							v75 = and_r(v69, v74);
							v76 = bic_r(v69, v74);
							v78 = bsl_r(v76, splat(3u32 as u32), bsl_r(v75, splat(4u32 as u32), v23));
							v79 = bsl_r(v69, v78, v70);
							v80 = bsl_r(v63, v79, v24);
							v82 = bsl_r(v63, ceq_r(v80, a2), v60);
							(v85, v86, v87, v88) = (v82, v79, v78, v80);
							break 'b12;
						} else {
							(v85, v86, v87, v88) = (v60, v22, v23, v24);
							break 'b12;
						}
					}
					v89 = v85;
					v90 = and_r(v36, v89);
					v91 = bsl_r(v90, v19, v25);
					v92 = orr_r(v26, v90);
					v93 = bic_r(v36, v92);
					v94 = any(&v93);
					if v94 {
						v97 = bsl_r(v93, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v93, v97, v46, v61, v86, v87, v88, v91, v92);
						continue 'l1;
					} else {
						(v29, v30) = (v92, v91);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v1, v29);
		return bsl_r(v31, splat(4294967295u32 as u32), v30);
	}
}

/// `k0_term`, called.
pub(super) unsafe fn i2b6f727c734f4c0c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v26 = ifa5549b0452963ce(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			i6d5b4de1bb8f0dce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v9);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						i6d5b4de1bb8f0dce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 2])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v9, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v100 = i802b15c80616f8c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							i6d5b4de1bb8f0dce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							i0f6ea428fdb5bad0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 2])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v9 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `enc_of`, called.
pub(super) unsafe fn i2b8cb5542aa9563d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12288);
		v16 = (cx.fp as u64).wrapping_add(23552);
		ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 240);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 240);
		v21 = v15.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12632);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 352);
	return ;
}

/// `ukl_stc_u64`, called.
pub(super) unsafe fn i2bb844104b8b3e91(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i2bd8101682929e28(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = if780d15932b1a1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i2c055185d70146f6(cx: Cx) {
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
	i3cd46339f3516934(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ranged_get`, called.
pub(super) unsafe fn i2c5356ecdaec27c9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `chains_count_items`'s chunk of every lane.
pub(super) unsafe fn i2c74f5a6b0e6d5f6(cx: Cx) {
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
	if42d5abe5b442e68(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `desc_row`, called.
pub(super) unsafe fn i2ca2093c1347537d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `semi_change_semi_inner`, called.
pub(super) unsafe fn i2cb89443bf7b53aa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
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
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i7b3f1a5342ea7422(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `semi_change_header_items`'s chunk of every lane.
pub(super) unsafe fn i2cd15f159942e561(cx: Cx) {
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
	iaddaaeaeff93d5ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i2cd4e14e28a40993(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib16c0a0128271ea3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i280270999b9ea18c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ie90fbac569dc9099(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `same_key`, called.
pub(super) unsafe fn i2cd67e03e0507f53(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(splat64(a1 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
					v37 = ib2bc59c39970b026(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = ib2bc59c39970b026(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `wave_head_clear_items_n`, called.
pub(super) unsafe fn i2ce0278233f26fd5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `intern_place`, called.
pub(super) unsafe fn i2cf10de048dd8b84(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i74ce8092a08f4584(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `layer_of`, called.
pub(super) unsafe fn i2d4ef645931a5e1a(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v96: R<4>;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<4>;
	let mut v119: u32;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<4>;
	let mut v163: u32;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	v21 = k;
	v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla((cx.fp as u64).wrapping_add(6216), 80);
	v31 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words2(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words2(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v141 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v142 = i3e4176c2032c69e2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words2(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v145 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words2(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6176), 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla((cx.fp as u64).wrapping_add(6184), 80);
		{ let i = words2(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	} else {
		v50 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words2(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words2(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v97 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
		{ let i = words2(iota(0)); stj_u32(v21, splat(v97 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v100 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words2(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	}
}

/// `order_seal_items_n`, called.
pub(super) unsafe fn i2d5cd913a8e99dda(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	'b3: {
		v0 = k;
		v7 = (cx.fp as u64).wrapping_add(7424);
		v8 = (cx.fp as u64).wrapping_add(12032);
		ibb748d7ab8df7bfa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
		v16 = (cx.fp as u64).wrapping_add(7560);
		v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = 1u32;
			break 'b3;
		}
	}
	return v21;
}

/// `wv_doc`, called.
pub(super) unsafe fn i2d6485a1f71b4c23(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a2);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a3);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	ib18ae2316e1de6f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}


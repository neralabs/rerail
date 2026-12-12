//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe extern "C" fn ic18b2175d659dfb3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i424a2b8e5cc3adbc(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `sk_few_add`, called.
pub(super) unsafe extern "C" fn ic262f0d9a3e15a61(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v72: R<2>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `wave_source_scan_inner`, called.
pub(super) unsafe extern "C" fn ic27c11f1c767ff04(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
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
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v155: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v195: u32;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v326: u64;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v289: u32;
	let mut v295: u64;
	let mut v300: R<2>;
	let mut v302: u32;
	let mut v308: u64;
	let mut v313: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v315: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v13[0], v13[1], v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v13) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v13[0], v13[1], a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v13[0], v13[1], v69);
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
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140, v141) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v142 = any(&v137);
							if v142 {
								v149 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v150 = and_r(v137, v149);
								v151 = any(&v150);
								if v151 {
									'b24: {
										v155 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v162 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v155.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v165 = splat(if ((v162.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
										v166 = and_r(v150, v165);
										v167 = bic_r(v150, v166);
										v168 = bic_r(v167, v118);
										v169 = any(&v168);
										if v169 {
											v172 = ib54aaa70aa288198(cx, fp.wrapping_add(25088), v168[0], v168[1], v125, v128, v138, v134);
											if v172 {
												v183 = bsl_r(v168, add_r(v139, splat(((v162 & 268435455u32)) as u32)), v139);
												(v175, v176, v177) = (v183, v140, v141);
												break 'b24;
											} else {
												v187 = bsl_r(v168, add_r(v140, splat(((v162 & 268435455u32)) as u32)), v140);
												v189 = bsl_r(v168, add_r(v141, splat(1u32 as u32)), v141);
												(v175, v176, v177) = (v139, v187, v189);
												break 'b24;
											}
										} else {
											(v175, v176, v177) = (v139, v140, v141);
											break 'b24;
										}
									}
									v178 = bic_r(v150, v118);
									v179 = any(&v178);
									if v179 {
										v191 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140, v141) = (v178, v191, v175, v176, v177);
										continue 'l12;
									} else {
										(v144, v145, v146) = (v176, v175, v177);
										break 'b17;
									}
								} else {
									(v144, v145, v146) = (v140, v139, v141);
									break 'b17;
								}
							} else {
								(v144, v145, v146) = (v140, v139, v141);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v195 != 0u32)) {
									v206 = 0u32;
									break 'b29;
								} else {
									v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v202 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v235);
											id2b0a6f23011b919(cx, fp.wrapping_add(25088), v119[0], v119[1], v125, v128, v236, v130, v134, 1u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v244);
											(v248, v249, v250, v251) = (v119, 0u32, splat(v211 as u32), splat(v206 as u32));
											'l38: loop {
												'b43: {
													v252 = any(&v248);
													if v252 {
														v258 = splat(if ((v249 < v130)) { u32::MAX } else { 0 });
														v259 = and_r(v248, v258);
														v260 = any(&v259);
														if v260 {
															'b50: {
																v263 = v128.wrapping_add(324u64);
																v264 = (((v263 as u64)) as *const u32).read_unaligned();
																v271 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v249).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v274 = splat(if ((v271.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
																v275 = and_r(v259, v274);
																v276 = bic_r(v259, v275);
																v277 = bic_r(v276, v118);
																v278 = any(&v277);
																if v278 {
																	v281 = ib54aaa70aa288198(cx, fp.wrapping_add(25088), v277[0], v277[1], v125, v128, v249, v134);
																	if v281 {
																		v289 = (((v263 as u64)) as *const u32).read_unaligned();
																		v295 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v289.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v295 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v250))[last(&v277)] as u32));
																		v300 = bsl_r(v277, add_r(v250, splat(((v271 & 268435455u32)) as u32)), v250);
																		(v284, v285) = (v300, v251);
																		break 'b50;
																	} else {
																		v302 = (((v263 as u64)) as *const u32).read_unaligned();
																		v308 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v302.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v308 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v251))[last(&v277)] as u32));
																		v313 = bsl_r(v277, add_r(v251, splat(((v271 & 268435455u32)) as u32)), v251);
																		(v284, v285) = (v250, v313);
																		break 'b50;
																	}
																} else {
																	(v284, v285) = (v250, v251);
																	break 'b50;
																}
															}
															v286 = bic_r(v259, v118);
															v287 = any(&v286);
															if v287 {
																v315 = v249.wrapping_add(1u32);
																(v248, v249, v250, v251) = (v286, v315, v284, v285);
																continue 'l38;
															} else {
																(v254, v255) = (v285, v284);
																break 'b43;
															}
														} else {
															(v254, v255) = (v251, v250);
															break 'b43;
														}
													} else {
														(v254, v255) = (v251, v250);
														break 'b43;
													}
												}
												if v120 {
													(((v240.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v119)] as u32));
													(((v240.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v119)] as u32));
													(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													v326 = v245.wrapping_add(336u64);
													v327 = cat_w(v146, R([vdupq_n_u32(0); 2]));
													v328 = (((v326 as u64)) as *const u64).read_unaligned();
													(((v326 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v328 as u64), v327))[last(&v119)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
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
		}
	}
}

/// `merge_encruns_inner`, called.
pub(super) unsafe extern "C" fn ic280d0e807dfc116(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v6[0], v6[1], v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i767a4e028e321af8(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7489e3539928ab5c(cx, fp.wrapping_add(56832), v99[0], v99[1], v111, v108[0], v108[1], v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				{ let c0: R<4> = splat64(v120 as u64); if90de104be2fec94(cx, fp.wrapping_add(56832), v99[0], v99[1], c0[0], c0[1], c0[2], c0[3], v102[0], v102[1], v102[2], v102[3], v126[0], v126[1], v127.wrapping_sub(v128)) };
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				{ let c0: R<4> = splat64(v117 as u64); id3055f5aec733f41(cx, fp.wrapping_add(56832), v99[0], v99[1], v102[0], v102[1], v102[2], v102[3], v121[0], v121[1], v121[2], v121[3], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v133.wrapping_sub(v134)) };
				i49f9ba6bd9bcedf9(cx, fp.wrapping_add(56832), v99[0], v99[1], v132[0], v132[1], v132[2], v132[3], v90[0], v90[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_count`'s chunk of every lane.
pub(super) unsafe fn ic2ec8421ff6bc3f6(cx: Cx) {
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
	i6669a5eda8631993(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_rowsout_inner`, called.
pub(super) unsafe extern "C" fn ic2fa5d2610e9311d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<4>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(65536), v6[0], v6[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(65536), v6[0], v6[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(65536), v6[0], v6[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(85504);
					id9df9530f0998517(cx, fp.wrapping_add(65536), v106[0], v106[1], v56, v71, v74, false, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 7] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v106[0], v106[1], v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					ice6a4c104062c553(cx, fp.wrapping_add(65536), v106[0], v106[1], v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 7] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v106[0], v106[1], v56, v130);
					v133 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v106[0], v106[1], v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					i0148fd69a1397b8a(cx, fp.wrapping_add(65536), v106[0], v106[1], v134, v109, v139, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(38144), 104);
					v145 = (l64(v144)[first(&v106) & 7] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v148 = (((v135 as u64)) as *const u64).read_unaligned();
					v150 = (((v148.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v97, splat(v150 as u32));
					v153 = and_r(v106, v152);
					v154 = any(&v153);
					if v154 {
						i55822e8cc9428f1b(cx, fp.wrapping_add(65536), v153[0], v153[1], v109, v123, v97[0], v97[1]);
						i6287bbca77d47f0f(cx, fp.wrapping_add(65536), v153[0], v153[1], v109, v123, v97[0], v97[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					ie13c54272c833206(cx, fp.wrapping_add(65536), v106[0], v106[1], v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 7] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					ie13c54272c833206(cx, fp.wrapping_add(65536), v106[0], v106[1], v109, v169.wrapping_sub(v162));
					v172 = fla((fp as u64).wrapping_add(45568), 20);
					v173 = (l64(v172)[first(&v106) & 7] as u64);
					core::ptr::copy((v173 as u64) as *const u8, (v169 as u64) as *mut u8, 20);
					v176 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v177 = v168.wrapping_add(v176);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v179 = (((v135 as u64)) as *const u64).read_unaligned();
					v181 = (((v179.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v184 = clt_r(v97, splat(v177.wrapping_mul(v181) as u32));
					v185 = and_r(v106, v184);
					v186 = any(&v185);
					if v186 {
						v188 = (fp as u64).wrapping_add(46336);
						v189 = (fp as u64).wrapping_add(90624);
						i5cd67fbcb6d88927(cx, fp.wrapping_add(65536), v185[0], v185[1], v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 7] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						if8fd976764b4d128(cx, fp.wrapping_add(65536), v185[0], v185[1], v131, v140, v188, v97[0], v97[1]);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = i6f31f8844f536495(cx, fp.wrapping_add(65536), v106[0], v106[1], v117);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v200 = (((v135 as u64)) as *const u64).read_unaligned();
					v202 = (((v200.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v205 = v202.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v107 {
						if ((1u32 < v205)) {
							v207 = 1u32;
							'l21: loop {
								v208 = v207.wrapping_mul(2u32);
								if v107 {
									if ((v208 < v205)) {
										v207 = v208;
										continue 'l21;
									} else {
										v210 = v208;
										break 'b20;
									}
								} else {
									v210 = v208;
									break 'b20;
								}
							}
						} else {
							v210 = 1u32;
							break 'b20;
						}
					} else {
						v210 = 1u32;
						break 'b20;
					}
				}
				v213 = clt_r(v97, splat(v198.wrapping_mul(v210) as u32));
				v214 = and_r(v106, v213);
				v215 = any(&v214);
				if v215 {
					v227 = (fp as u64).wrapping_add(55552);
					v228 = (fp as u64).wrapping_add(90624);
					i5cd67fbcb6d88927(cx, fp.wrapping_add(65536), v214[0], v214[1], v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 7] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					id31367a6567c8075(cx, fp.wrapping_add(65536), v214[0], v214[1], v109, v131, v227, v97[0], v97[1]);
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

/// `wave_source_scan_items`'s chunk of every lane.
pub(super) unsafe fn ic2fb744dbd8d54a1(cx: Cx) {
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
	iedcd3d64e9fa4143(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rr_child`, called.
pub(super) unsafe extern "C" fn ic362cddb3f38e495(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = if230ac5b8efdaece(cx, fp.wrapping_add(2560), v0[0], v0[1], v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = iadc5f49ef82fe548(cx, fp.wrapping_add(2560), v30[0], v30[1], a0, v18[0], v18[1]);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = { let c0: R<2> = splat(a1 as u32); i0a1ccd4050ed9d7f(cx, fp.wrapping_add(1536), v43[0], v43[1], a0, c0[0], c0[1], v18[0], v18[1]) };
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `wv_ends_here`, called.
pub(super) unsafe extern "C" fn ic3d3454b82d1b473(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = if74594e327578f6f(cx, fp.wrapping_add(1536), v1[0], v1[1], a0, v19[0], v19[1], a3);
	v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `wave_map_count_items_inner`, called.
pub(super) unsafe extern "C" fn ic4248d19f86810d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_clear_inner`, called.
pub(super) unsafe extern "C" fn ic4461fc104141a21(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7936);
	v53 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(7936), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v7[0], v7[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v7[0], v7[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v114 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v102[0], v102[1], v52, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(4u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v127[0], v127[1], v52, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v127[0], v127[1], v52, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `phase_ixplace`, called.
pub(super) unsafe extern "C" fn ic45f47cd48a5b696(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v7: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v150: R<2>;
	v7 = k;
	v27 = add64(a2, splat64(24u64 as u64));
	v28 = lda_u32(v27, v7);
	v29 = { let w0 = words2(a4); let w1 = words2(v28); let mut _o = [0u32; 8]; let mut _m = bits(&v7); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v30 = lda_u32(v27, v7);
	v31 = { let w0 = words2(a4); let w1 = words2(v30); let mut _o = [0u32; 8]; let mut _m = bits(&v7); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v32 = lda_u32(a2, v7);
	v34 = cge_r(v29, v32);
	v35 = and_r(v7, v34);
	v36 = bic_r(v7, v35);
	v37 = any(&v36);
	if v37 {
		'b7: {
			v39 = i4f9071272bdb08ca(cx, fp.wrapping_add(15360), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v29[0], v29[1]);
			v40 = lda_u64(a1, v36);
			v45 = lda_u32_o(add64(v40, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v36);
			v47 = lda_u32(add64(a2, splat64(4u64 as u64)), v36);
			v49 = cge_r(v29, v47);
			v50 = and_r(v36, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v54 = lda_u32(v27, v50);
					v55 = { let w0 = words2(v45); let w1 = words2(v54); let mut _o = [0u32; 8]; let mut _m = bits(&v50); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
					v56 = add_r(v39, splat(40u32 as u32));
					v59 = cat_w(and_r(v56, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v62 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v50);
					v66 = lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))));
					v70 = add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2])));
					v72 = lda_u32(add64(a2, splat64(28u64 as u64)), v50);
					sta_u32_o(v70, v50, add_r(v72, v55));
					v75 = add_r(v39, splat(72u32 as u32));
					v79 = lda_u32_o(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v81 = cne_r(v79, splat(0u32 as u32));
					v82 = and_r(v50, v81);
					v83 = any(&v82);
					if v83 {
						v92 = cat_w(and_r(v75, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v95 = lda_u32_o(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v82);
						v101 = add64(a0, cat_w((lo::<2, 4>(add64(v92, mul64(sx64(v95), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v103 = add64(v101, cat_w(v31, R([vdupq_n_u32(0); 2])));
						v105 = { let c0: R<4> = add64(a2, splat64(40u64 as u64)); i7309a9dbf3c7cb1e(cx, fp.wrapping_add(15360), v82[0], v82[1], c0[0], c0[1], c0[2], c0[3], v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1]) };
						sta_u8_o(v103, v82, and_r(v105, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v110 = add_r(v39, splat(56u32 as u32));
					v114 = lda_u32_o(add64(a0, cat_w(add_r(v110, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = and_r(v50, v116);
					v121 = and_r(v115, ceq_r(and_r(v31, splat(63)), splat(0u32 as u32)));
					v122 = and_r(v50, v121);
					v123 = any(&v122);
					if v123 {
						v127 = cat_w(and_r(v110, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v130 = lda_u32_o(add64(a0, cat_w(v110, R([vdupq_n_u32(0); 2]))), v122);
						v134 = lo::<2, 4>(add64(v127, mul64(sx64(v130), splat64((8i64 as i64) as u64))));
						v139 = add64(a0, cat_w(add_r(v134, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v31.0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2])));
						v140 = add64(a2, splat64(40u64 as u64));
						v144 = lda_u16_o(add64(add64(a0, cat_w(v39, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64)), v122);
						v146 = iff42f3be10bc96c4(cx, fp.wrapping_add(15360), v122[0], v122[1], v140[0], v140[1], v140[2], v140[3], v55[0], v55[1], v144[0], v144[1]);
						sta_u64_o(v139, v122, v146);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v150 = orr_r(v35, v50);
				v86 = v150;
				break 'b7;
			} else {
				v86 = v35;
				break 'b7;
			}
		}
		v87 = bic_r(v36, v86);
		v88 = any(&v87);
		if v88 {
			v152 = i4f9071272bdb08ca(cx, fp.wrapping_add(25600), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v29[0], v29[1]);
			v156 = lda_u32_o(add64(a0, cat_w(add_r(v152, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v87);
			v158 = cne_r(v156, splat(0u32 as u32));
			v159 = and_r(v87, v158);
			v160 = orr_r(v86, v159);
			v161 = bic_r(v87, v160);
			v162 = any(&v161);
			if v162 {
				v165 = add_r(v39, splat(40u32 as u32));
				v166 = (!3u32);
				v168 = cat_w(and_r(v165, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v171 = lda_u32_o(add64(a0, cat_w(v165, R([vdupq_n_u32(0); 2]))), v161);
				v175 = lo::<2, 4>(add64(v168, mul64(sx64(v171), splat64((4i64 as i64) as u64))));
				v176 = mul_r(splat(4u32 as u32), v31);
				v179 = add64(a0, cat_w(add_r(v175, v176), R([vdupq_n_u32(0); 2])));
				v181 = lda_u32(add64(a2, splat64(28u64 as u64)), v161);
				v182 = lda_u32(v27, v161);
				sta_u32_o(v179, v161, add_r(v181, ({ let w0 = words2(v45); let w1 = words2(v182); let mut _o = [0u32; 8]; let mut _m = bits(&v161); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) })));
				v186 = add_r(v39, splat(48u32 as u32));
				v188 = cat_w(and_r(v186, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v191 = lda_u32_o(add64(a0, cat_w(v186, R([vdupq_n_u32(0); 2]))), v161);
				v198 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v188, mul64(sx64(v191), splat64((4i64 as i64) as u64))))), v176), R([vdupq_n_u32(0); 2])));
				v199 = lda_u64(a1, v161);
				v201 = lda_u32(add64(a1, splat64(20u64 as u64)), v161);
				v206 = lda_u64_o(add64(v199, cat_w(add_r(v201, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v161);
				v208 = lo::<2, 4>(shr64(v206, (32u64 as u32) % 64));
				sta_u32_o(v198, v161, and_r(v208, splat(((!1u32)) as u32)));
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

/// `wv_run_bound`, called.
pub(super) unsafe extern "C" fn ic46ed13f61e512b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: bool;
	let mut v34: bool;
	let mut v46: R<2>;
	let mut v37: R<4>;
	let mut v96: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v69: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v70: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v15 = a0.wrapping_add(200u64);
		v16 = (fp as u64).wrapping_add(12288);
		core::ptr::copy((v15 as u64) as *const u8, (v16 as u64) as *mut u8, 56);
		v18 = (fp as u64).wrapping_add(12340);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (v19 == 2u32);
		if v20 {
			v22 = (fp as u64).wrapping_add(12332);
			v23 = (((v22 as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 1u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		if v27 {
			v29 = (fp as u64).wrapping_add(12328);
			v30 = (((v29 as u64)) as *const u32).read_unaligned();
			v31 = (v30 != 0u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v27;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v46 = splat(0u32 as u32);
			break 'b9;
		} else {
			v37 = fla((fp as u64).wrapping_add(10240), 4);
			v96 = (fp as u64).wrapping_add(10240);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v39 = { let c0: R<4> = splat64(a0 as u64); i5e50a733acc69f87(cx, fp.wrapping_add(12288), v0[0], v0[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v96) };
			v41 = ceq_r(v39, splat(4294967295u32 as u32));
			v42 = and_r(v0, v41);
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				v48 = (fp as u64).wrapping_add(17920);
				core::ptr::copy((v15 as u64) as *const u8, (v48 as u64) as *mut u8, 56);
				v50 = (((v48 as u64)) as *const u64).read_unaligned();
				v51 = (fp as u64).wrapping_add(17952);
				v52 = (((v51 as u64)) as *const u32).read_unaligned();
				v53 = add_r(splat(v52 as u32), a3);
				v57 = ldg_u32_o((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v43, v53), 4);
				v58 = if29bf7ac1a461212(cx, fp.wrapping_add(20480), v43[0], v43[1], a0, v57[0], v57[1]);
				v61 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v43, v39), 1);
				(v64, v65, v66) = (v43, v61, splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v67 = any(&v64);
						if v67 {
							v73 = cne_r(v65, splat(0u32 as u32));
							v74 = and_r(v64, v73);
							v75 = any(&v74);
							if v75 {
								v78 = sub_r(v65, splat(1u32 as u32));
								v79 = { let c0: R<4> = splat64(a0 as u64); ia18f34e4a591d366(cx, fp.wrapping_add(12288), v74[0], v74[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v58[0], v58[1], v58[2], v58[3], v78[0], v78[1]) };
								v80 = v79;
								v81 = and_r(v74, v80);
								v83 = bsl_r(v81, add_r(v66, splat(1u32 as u32)), v66);
								v84 = bic_r(v74, v42);
								v85 = any(&v84);
								if v85 {
									v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v90 = add_r(v88, mul_r(splat(4u32 as u32), v78));
									v93 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v84, v90), 1);
									(v64, v65, v66) = (v84, v93, v83);
									continue 'l12;
								} else {
									v69 = v83;
									break 'b17;
								}
							} else {
								v69 = v66;
								break 'b17;
							}
						} else {
							v69 = v66;
							break 'b17;
						}
					}
					v70 = bsl_r(v43, v69, splat(0u32 as u32));
					v46 = v70;
					break 'b9;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b9;
			}
		}
	}
	return v46;
}

/// `merge_places_inner`, called.
pub(super) unsafe extern "C" fn ic46faeba7db03114(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(80896);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(64000), v7[0], v7[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(64000), v7[0], v7[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(64000), v7[0], v7[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = fla((fp as u64).wrapping_add(19968), 216);
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(83968);
					i767a4e028e321af8(cx, fp.wrapping_add(64000), v106[0], v106[1], v56, v71, v74, false, v110.wrapping_sub(v111));
					v115 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = v71.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = ifb64803d849ff25c(cx, fp.wrapping_add(64000), v106[0], v106[1], v56, v119);
					v121 = fla((fp as u64).wrapping_add(33792), 64);
					v122 = (fp as u64).wrapping_add(33792);
					v123 = (fp as u64).wrapping_add(67072);
					i7489e3539928ab5c(cx, fp.wrapping_add(64000), v106[0], v106[1], v120, v117[0], v117[1], v122.wrapping_sub(v123));
					v127 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v128 = (((v118 as u64)) as *const u32).read_unaligned();
					v129 = ifb64803d849ff25c(cx, fp.wrapping_add(64000), v106[0], v106[1], v56, v128);
					v131 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = ifb64803d849ff25c(cx, fp.wrapping_add(64000), v106[0], v106[1], v56, v131);
					v133 = fla((fp as u64).wrapping_add(64000), 64);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v135 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v137 = lda_u32_o(add64(v135, splat64(4u64 as u64)), v106);
					v138 = fla((fp as u64).wrapping_add(38144), 104);
					v139 = (fp as u64).wrapping_add(38144);
					v140 = (fp as u64).wrapping_add(77824);
					{ let c0: R<4> = splat64(v132 as u64); if90de104be2fec94(cx, fp.wrapping_add(64000), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v109[0], v109[1], v109[2], v109[3], v137[0], v137[1], v139.wrapping_sub(v140)) };
					v144 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v146 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v148 = lda_u32_o(add64(v127, splat64(36u64 as u64)), v106);
					v150 = cne_r(v148, splat(0u32 as u32));
					v151 = bic_r(v106, v150);
					v152 = bsl_r(v151, v144, v146);
					v153 = fla((fp as u64).wrapping_add(45056), 288);
					v154 = (fp as u64).wrapping_add(45056);
					v155 = (fp as u64).wrapping_add(89088);
					{ let c0: R<4> = splat64(v129 as u64); ib624155ff5af1793(cx, fp.wrapping_add(64000), v106[0], v106[1], v109[0], v109[1], v109[2], v109[3], c0[0], c0[1], c0[2], c0[3], v154.wrapping_sub(v155)) };
					v159 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(0u64)) as *const u8, iota(0), 288);
					v161 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(32u64)) as *const u8, iota(0), 288);
					v162 = i0a29032f14c1f890(cx, fp.wrapping_add(64000), v106[0], v106[1], v115[0], v115[1], v115[2], v115[3]);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v164 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v166 = lda_u32_o(add64(v164, splat64(4u64 as u64)), v106);
					v169 = clt_r(v97, mul_r(v162, v166));
					v170 = and_r(v106, v169);
					v171 = any(&v170);
					if v171 {
						{ let c0: R<4> = splat64(v129 as u64); ib91fb90516308662(cx, fp.wrapping_add(64000), v170[0], v170[1], v109[0], v109[1], v109[2], v109[3], c0[0], c0[1], c0[2], c0[3], v153[0], v153[1], v153[2], v153[3], v97[0], v97[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v178 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v180 = lda_u32_o(add64(v178, splat64(0u64 as u64)), v106);
					v182 = clt_r(v97, v180);
					v183 = and_r(v106, v182);
					v184 = any(&v183);
					if v184 {
						{ let c0: R<4> = splat64(v129 as u64); i653d7f6fdbf78e27(cx, fp.wrapping_add(64000), v183[0], v183[1], v109[0], v109[1], v109[2], v109[3], v121[0], v121[1], v121[2], v121[3], c0[0], c0[1], c0[2], c0[3], v97[0], v97[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v192 = clt_r(v97, mul_r(v159, add_r(v161, splat(1u32 as u32))));
				v193 = and_r(v106, v192);
				v194 = any(&v193);
				if v194 {
					{ let c0: R<4> = splat64(v129 as u64); ie0ce6fa77e81b494(cx, fp.wrapping_add(64000), v193[0], v193[1], c0[0], c0[1], c0[2], c0[3], v138[0], v138[1], v138[2], v138[3], v153[0], v153[1], v153[2], v153[3], v152[0], v152[1], v97[0], v97[1]) };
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

/// `k0_pass_clear_items`'s chunk of every lane.
pub(super) unsafe fn ic4892c1ffc8f27a0(cx: Cx) {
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
	i9cf29587df30eba3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_px_code`, called.
pub(super) unsafe extern "C" fn ic48a596a320651e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i5a40072aa96d4e53(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a3);
		v21 = ib7895ca422e7f5ad(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i493c5b8bad199850(cx, fp.wrapping_add(3072), v1[0], v1[1], a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = ied535ed4be035a85(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `ch_rule_row`, called.
pub(super) unsafe extern "C" fn ic49f0eca3e3f5b8b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v46: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			'b8: {
				v13 = add64(a0, splat64(176u64 as u64));
				v14 = lda_u32(v13, v0);
				v15 = ceq_r(v14, splat(4294967295u32 as u32));
				v16 = v15;
				v17 = bic_r(v0, v16);
				v18 = any(&v17);
				if v18 {
					'b11: {
						v24 = lda_u32(v13, v17);
						v26 = ceq_r(v24, splat(4294967295u32 as u32));
						v27 = bic_r(v17, v26);
						v28 = any(&v27);
						if v28 {
							'b14: {
								v36 = fla((fp as u64).wrapping_add(13568), 80);
								v37 = (l64(a0)[first(&v27) & 7] as u64);
								v39 = eq64(a0, splat64(v37 as u64));
								v40 = bic_r(v27, v39);
								v41 = any(&v40);
								if v41 {
									v48 = (fp as u64).wrapping_add(13568);
									v49 = (fp as u64).wrapping_add(25600);
									ie6602ad39e268666(cx, fp.wrapping_add(16896), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1], v48.wrapping_sub(v49));
									break 'b14;
								} else {
									v53 = (fp as u64).wrapping_add(13568);
									v54 = (fp as u64).wrapping_add(25600);
									ifb83bfaadca1cf06(cx, fp.wrapping_add(16896), v27[0], v27[1], v37, v24[0], v24[1], v53.wrapping_sub(v54));
									break 'b14;
								}
							}
							v59 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v60 = bsl_r(v27, v59, splat(0u32 as u32));
							v44 = v60;
							break 'b11;
						} else {
							v44 = splat(0u32 as u32);
							break 'b11;
						}
					}
					v46 = bsl_r(v17, cge_r(a1, v44), v15);
					v31 = v46;
					break 'b8;
				} else {
					v31 = v15;
					break 'b8;
				}
			}
			'b15: {
				v32 = v31;
				v33 = bic_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v62 = lda_u32(v13, v33);
					v63 = i44955e1e9320efe6(cx, fp.wrapping_add(7680), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], v62[0], v62[1], a1[0], a1[1]);
					v65 = bsl_r(v33, ceq_r(v63, R([vdupq_n_u32(0); 2])), v31);
					v68 = v65;
					break 'b15;
				} else {
					v68 = v31;
					break 'b15;
				}
			}
			v69 = v68;
			v70 = and_r(v0, v69);
			v71 = bic_r(v0, v70);
			v72 = bsl_r(v71, a1, splat(4294967295u32 as u32));
			v22 = v72;
			break 'b5;
		} else {
			v20 = i909521b741d62665(cx, fp.wrapping_add(0), v0[0], v0[1], v7, a1[0], a1[1]);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `wave_source_count_items_inner`, called.
pub(super) unsafe extern "C" fn ic4b555b33b3a3c88(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `atom_hash`, called.
pub(super) unsafe extern "C" fn ic4ba1a74be30e8f9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla((fp as u64).wrapping_add(1280), 4);
	{ let p = ((fp as u64).wrapping_add(1280)) as *mut u32; let v: R<2> = splat(v14 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((fp as u64).wrapping_add(1536), 4);
				v32 = { let c0: R<4> = splat64(a0 as u64); i34d235c47eda73c5(cx, fp.wrapping_add(3072), v18[0], v18[1], c0[0], c0[1], c0[2], c0[3], v15[0], v15[1], v15[2], v15[3], v31[0], v31[1], v31[2], v31[3]) };
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i4037287f00aa27c2(cx, fp.wrapping_add(4096), v70[0], v70[1], 0u64, 0u32, v48[0], v48[1], v48[2], v48[3], v67[0], v67[1], v67[2], v67[3]);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i4037287f00aa27c2(cx, fp.wrapping_add(4096), v28[0], v28[1], 0u64, 0u32, v22[0], v22[1], v22[2], v22[3], v21[0], v21[1], v21[2], v21[3]);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = { let c0: R<4> = cat_w(v20, R([vdupq_n_u32(0); 2])); i4037287f00aa27c2(cx, fp.wrapping_add(4096), v2[0], v2[1], 0u64, 0u32, v91[0], v91[1], v91[2], v91[3], c0[0], c0[1], c0[2], c0[3]) };
		return v93;
	}
}


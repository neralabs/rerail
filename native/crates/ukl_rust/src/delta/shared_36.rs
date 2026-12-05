//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn i6e7db01452e646c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iba93aafb2bcbe50c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_ascii`, called.
pub(super) unsafe fn i6e96f1afed9fd11e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v24: u8;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20, v21) = (v0, a1, v9, v5);
			'l6: loop {
				'b10: {
					v24 = (((base_on(&v18, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) >= 128u32)) {
						v35 = if any(&v18) { 4294967295u32 } else { v20 };
						v36 = orr_r(v21, v18);
						(v39, v40) = (v36, v35);
						break 'b10;
					} else {
						(v39, v40) = (v21, v20);
						break 'b10;
					}
				}
				v41 = bic_r(v18, v39);
				v42 = any(&v41);
				if v42 {
					v45 = if any(&v41) { v19.wrapping_add(1u32) } else { v19 };
					if v42 {
						if ((v45 < v15)) {
							(v18, v19, v20, v21) = (v41, v45, v40, v39);
							continue 'l6;
						} else {
							(v28, v29) = (v39, v40);
							break 'b7;
						}
					} else {
						(v28, v29) = (v39, v40);
						break 'b7;
					}
				} else {
					(v28, v29) = (v39, v40);
					break 'b7;
				}
			}
		} else {
			(v28, v29) = (v5, v9);
			break 'b7;
		}
	}
	v30 = bic_r(v0, v28);
	return (if any(&v30) { v15 } else { v29 });
}

/// `enc_sizes`, called.
pub(super) unsafe fn i6ed44480cb31df22(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: i64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: i64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v110: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: i64;
	let mut v122: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: i64;
	let mut v132: bool;
	let mut v136: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v179: u64;
	let mut v180: bool;
	let mut v182: u64;
	let mut v192: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v206: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v204: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v224: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: u64;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: u64;
	let mut v273: u64;
	let mut v274: u64;
	let mut v276: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 88);
		v42 = (cx.fp as u64).wrapping_add(3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64).wrapping_add(24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64).wrapping_add(24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64).wrapping_add(24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64).wrapping_add(24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64).wrapping_add(24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64).wrapping_add(24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64).wrapping_add(24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64).wrapping_add(24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64).wrapping_add(24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64).wrapping_add(24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v55 as u64) as *const u8, (v75 as u64) as *mut u8, 64);
	v77 = (cx.fp as u64).wrapping_add(11008);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 64);
	core::ptr::copy((v77 as u64) as *const u8, (v50 as u64) as *mut u8, 64);
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v82 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64).wrapping_add(13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v86 as u64) as *const u8, (v87 as u64) as *mut u8, 16);
			v89 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v30 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
			v91 = (cx.fp as u64).wrapping_add(24576);
			v92 = (((v87 as u64)) as *const u64).read_unaligned();
			v93 = (((v89 as u64)) as *const u64).read_unaligned();
			(((v91 as u64)) as *mut u64).write_unaligned(v92.wrapping_sub(v93));
			v96 = (cx.fp as u64).wrapping_add(24584);
			v97 = (cx.fp as u64).wrapping_add(23560);
			v98 = (((v97 as u64)) as *const i64).read_unaligned();
			v99 = (v98 as u64);
			v100 = (cx.fp as u64).wrapping_add(24072);
			v101 = (((v100 as u64)) as *const i64).read_unaligned();
			v103 = v99.wrapping_sub(((v101 as u64)));
			v104 = (((v87 as u64)) as *const u64).read_unaligned();
			v105 = (((v89 as u64)) as *const u64).read_unaligned();
			if ((v104 < v105)) {
				v110 = 1u32;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v96 as u64)) as *mut i64).write_unaligned(((v103.wrapping_sub(((v110 as u64))) as i64)));
			v115 = (cx.fp as u64).wrapping_add(25088);
			core::ptr::copy((v91 as u64) as *const u8, (v115 as u64) as *mut u8, 16);
			v117 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
			core::ptr::copy((v117 as u64) as *const u8, (v85 as u64) as *mut u8, 16);
			v120 = (v31 as i64);
			v122 = (v120.wrapping_shr((63i64 as i64) as u32) == v33);
			v123 = (cx.fp as u64).wrapping_add(3304);
			v124 = (!0u64);
			(((v123 as u64)) as *mut u64).write_unaligned(v124);
			v126 = (cx.fp as u64).wrapping_add(3248);
			(((v126 as u64)) as *mut u32).write_unaligned(64u32);
			v128 = (cx.fp as u64).wrapping_add(3256);
			(((v128 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v130 = (cx.fp as u64).wrapping_add(13320);
			v131 = (((v130 as u64)) as *const i64).read_unaligned();
			v132 = (v131 == (0i64 as i64));
			if v132 {
				v136 = v122;
				break 'b14;
			} else {
				v136 = v132;
				break 'b14;
			}
		}
		'b17: {
			v137 = splat(if v136 { u32::MAX } else { 0 });
			v138 = and_r(v9, v137);
			v139 = any(&v138);
			if v139 {
				v141 = (((v85 as u64)) as *const u64).read_unaligned();
				v142 = (v141.leading_zeros() as u64);
				(((v126 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v142 as u32))));
				v146 = (v26 as u64);
				v147 = (((v126 as u64)) as *const u32).read_unaligned();
				(((v123 as u64)) as *mut u64).write_unaligned(v146.wrapping_mul(((v147 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v128 as u64)) as *mut i64).write_unaligned(v120);
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v157 = (cx.fp as u64).wrapping_add(3232);
			v158 = (v29 as u64);
			v159 = (v27 as u64);
			v161 = (v158.wrapping_sub(v159).leading_zeros() as u64);
			(((v157 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v161 as u32))));
			v165 = (cx.fp as u64).wrapping_add(3264);
			v166 = (v26 as u64);
			v167 = (((v157 as u64)) as *const u32).read_unaligned();
			(((v165 as u64)) as *mut u64).write_unaligned(v166.wrapping_mul(((v167 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v174 = (cx.fp as u64).wrapping_add(3236);
			v175 = (v166.leading_zeros() as u64);
			(((v174 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v175 as u32))));
			v179 = (cx.fp as u64).wrapping_add(3272);
			v180 = (v35 > a1);
			if v180 {
				v182 = v124.checked_div(4u64).unwrap_or(0);
				v192 = v182;
				break 'b20;
			} else {
				v184 = (v35 as u64);
				v185 = (((v157 as u64)) as *const u32).read_unaligned();
				v190 = v184.wrapping_mul(((v185 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v192 = v190;
				break 'b20;
			}
		}
		'b23: {
			(((v179 as u64)) as *mut u64).write_unaligned(v192);
			v194 = (cx.fp as u64).wrapping_add(3280);
			if v180 {
				v196 = v124.checked_div(4u64).unwrap_or(0);
				v206 = v196;
				break 'b23;
			} else {
				v198 = (v35 as u64);
				v199 = (((v174 as u64)) as *const u32).read_unaligned();
				v204 = v198.wrapping_mul(((v199 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v206 = v204;
				break 'b23;
			}
		}
		'b26: {
			(((v194 as u64)) as *mut u64).write_unaligned(v206);
			v210 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v211 = (cx.fp as u64).wrapping_add(3240);
			v214 = ((((v37 as u64)).wrapping_sub(v159)).leading_zeros() as u64);
			(((v211 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v214 as u32))));
			v218 = (cx.fp as u64).wrapping_add(3244);
			v219 = (v39.leading_zeros() as u64);
			(((v218 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v219 as u32)))));
			v224 = (cx.fp as u64).wrapping_add(3288);
			(((v224 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v228 = (cx.fp as u64).wrapping_add(3296);
			v229 = (v210 as u64);
			v230 = (((v211 as u64)) as *const u32).read_unaligned();
			v235 = v229.wrapping_mul(((v230 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v236 = (((v218 as u64)) as *const u32).read_unaligned();
			(((v228 as u64)) as *mut u64).write_unaligned(v235.wrapping_add(v229.wrapping_mul(((v236 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v244 = (((v165 as u64)) as *const u64).read_unaligned();
			v245 = (((v179 as u64)) as *const u64).read_unaligned();
			v246 = (((v194 as u64)) as *const u64).read_unaligned();
			if ((v245.wrapping_add(v246) < v244)) {
				v250 = (((v179 as u64)) as *const u64).read_unaligned();
				v251 = (((v194 as u64)) as *const u64).read_unaligned();
				v252 = v250.wrapping_add(v251);
				v255 = v252;
				break 'b26;
			} else {
				v255 = v244;
				break 'b26;
			}
		}
		v256 = (((v123 as u64)) as *const u64).read_unaligned();
		v258 = splat(if ((v256 < v255)) { u32::MAX } else { 0 });
		v259 = and_r(v9, v258);
		v260 = bic_r(v9, v258);
		v261 = (((base_on(&v259, (v123 as u64)) as u64)) as *const u64).read_unaligned();
		v262 = if any(&v260) { v255 } else { v261 };
		v263 = (((v224 as u64)) as *const u64).read_unaligned();
		v264 = (((v228 as u64)) as *const u64).read_unaligned();
		v267 = splat(if ((v263.wrapping_add(v264) < v262)) { u32::MAX } else { 0 });
		v268 = and_r(v9, v267);
		v269 = bic_r(v9, v267);
		v270 = (((base_on(&v268, (v224 as u64)) as u64)) as *const u64).read_unaligned();
		v271 = (((base_on(&v268, (v228 as u64)) as u64)) as *const u64).read_unaligned();
		v273 = if any(&v269) { v262 } else { v270.wrapping_add(v271) };
		v274 = (cx.fp as u64).wrapping_add(3312);
		(((v274 as u64)) as *mut u64).write_unaligned(v273);
		v276 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v276 as u64) as *mut u8, 248);
		return ;
	}
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn i6f358312c1253537(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe fn i6f455c000b6d2e6f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i521abe90fa4374f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_lower`, called.
pub(super) unsafe fn i6f5d5c82a0bb7642(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v33: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v67: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: u32;
	let mut v105: i64;
	let mut v107: u32;
	let mut v108: i64;
	let mut v110: u32;
	let mut v111: i64;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v117: R<2>;
	let mut v127: bool;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: i64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<4>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v437: bool;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v414: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v372: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v411: R<2>;
	let mut v463: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v466: R<2>;
	let mut v1256: R<2>;
	let mut v1257: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v386: R<2>;
	let mut v392: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v400: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v494: bool;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: R<4>;
	let mut v473: R<4>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v1261: R<2>;
	let mut v1267: R<2>;
	let mut v1273: R<2>;
	let mut v1279: R<2>;
	let mut v1285: R<2>;
	let mut v1291: R<2>;
	let mut v1297: R<2>;
	let mut v1303: R<2>;
	let mut v1307: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v496: R<2>;
	let mut v644: R<4>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v1315: R<2>;
	let mut v1316: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v1319: R<2>;
	let mut v1325: R<2>;
	let mut v1331: R<2>;
	let mut v1337: R<2>;
	let mut v1343: R<2>;
	let mut v1349: R<2>;
	let mut v1355: R<2>;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1363: R<2>;
	let mut v1364: R<2>;
	let mut v1365: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v537: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v1366: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v539: R<2>;
	let mut v695: bool;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: bool;
	let mut v1368: R<2>;
	let mut v1369: R<2>;
	let mut v1370: R<2>;
	let mut v531: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v1253: R<2>;
	let mut v1381: R<2>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1388: bool;
	let mut v1371: R<2>;
	let mut v1372: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v575: R<4>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v711: R<4>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v1391: R<4>;
	let mut v1392: R<4>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1396: R<2>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v1400: R<2>;
	let mut v1401: bool;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<2>;
	let mut v1486: R<2>;
	let mut v1490: R<2>;
	let mut v1492: R<2>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v723: R<4>;
	let mut v724: R<4>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: bool;
	let mut v1410: R<4>;
	let mut v1411: R<2>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1416: R<2>;
	let mut v1417: R<2>;
	let mut v1418: R<2>;
	let mut v1421: R<2>;
	let mut v1424: R<2>;
	let mut v1425: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1430: R<2>;
	let mut v1431: R<2>;
	let mut v1407: R<2>;
	let mut v1408: bool;
	let mut v592: bool;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: bool;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v776: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1435: R<2>;
	let mut v1436: R<2>;
	let mut v1437: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: bool;
	let mut v1481: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v748: R<4>;
	let mut v749: R<2>;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v764: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v1448: R<2>;
	let mut v1450: R<2>;
	let mut v1456: R<2>;
	let mut v1462: R<2>;
	let mut v1464: R<4>;
	let mut v1465: R<4>;
	let mut v1470: R<2>;
	let mut v1472: R<4>;
	let mut v1473: R<4>;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v618: R<4>;
	let mut v621: R<4>;
	let mut v790: bool;
	let mut v622: R<4>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v811: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v792: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v641: R<2>;
	let mut v821: R<2>;
	let mut v823: R<4>;
	let mut v824: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v793: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v882: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v832: R<2>;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v896: R<2>;
	let mut v926: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v916: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v908: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v846: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v923: R<2>;
	let mut v917: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1004: R<2>;
	let mut v1007: R<2>;
	let mut v943: R<2>;
	let mut v949: R<2>;
	let mut v951: R<4>;
	let mut v956: R<2>;
	let mut v962: R<2>;
	let mut v964: R<4>;
	let mut v966: R<2>;
	let mut v972: R<2>;
	let mut v974: R<4>;
	let mut v975: R<4>;
	let mut v980: R<2>;
	let mut v982: R<4>;
	let mut v987: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v924: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v1109: bool;
	let mut v1013: R<4>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: bool;
	let mut v1022: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: bool;
	let mut v1111: R<2>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1031: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v1133: R<4>;
	let mut v1135: R<2>;
	let mut v1136: R<4>;
	let mut v1137: R<4>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1141: R<2>;
	let mut v1143: R<2>;
	let mut v1145: R<4>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: bool;
	let mut v1114: R<2>;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v1088: R<2>;
	let mut v1091: R<2>;
	let mut v1153: R<4>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<4>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: bool;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1041: R<4>;
	let mut v1042: R<4>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: bool;
	let mut v1174: R<2>;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1183: R<2>;
	let mut v1187: R<2>;
	let mut v1193: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<4>;
	let mut v1201: R<2>;
	let mut v1203: R<4>;
	let mut v1204: R<4>;
	let mut v1209: R<2>;
	let mut v1210: bool;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: bool;
	let mut v1249: R<2>;
	let mut v1065: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1079: R<2>;
	let mut v1082: R<2>;
	let mut v1231: R<2>;
	let mut v1234: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1235: bool;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	'b3: {
		v24 = k;
		v33 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = (v58 == 4294967295u32);
		if v61 {
			v67 = splat(if v61 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v64 = ia28861ce82a7fdd3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v24, a0, v58);
			v65 = cge_r(a2, v64);
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		v68 = v67;
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v69, a0, v58, a2);
			v74 = bsl_r(v69, ceq_r(v72, R([vdupq_n_u32(0); 2])), v67);
			v77 = v74;
			break 'b6;
		} else {
			v77 = v67;
			break 'b6;
		}
	}
	'b10: {
		v78 = v77;
		v79 = and_r(v24, v78);
		v80 = bic_r(v24, v79);
		v83 = ceq_r(bsl_r(v80, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v84 = and_r(v24, v83);
		v85 = bic_r(v24, v84);
		v86 = any(&v85);
		if v86 {
			v88 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v58, a2);
			v89 = fla((cx.fp as u64).wrapping_add(26880), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v88);
			v91 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v93 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(0u32 as u32));
			v94 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v58, a2);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v94);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v97 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(1u32 as u32));
			v98 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v58, a2);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v98);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v101 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(2u32 as u32));
			v102 = i6ff4b43275bfae7d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, a1, v93, v97);
			v104 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 as i64);
			v107 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v108 = (v107 as i64);
			v110 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 as i64);
			v112 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v113 = ia0867e30c7c0f04f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, true, (0i64 as i64), (0i64 as i64));
			{ let i = words2(iota(0)); stj_u32(v85, v113, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v119, v120, v121, v122, v123, v124, v125, v126) = (v85, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l9: loop {
				'b15: {
					v127 = any(&v119);
					if v127 {
						v204 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
						v206 = cne_r(v204, splat(4294967295u32 as u32));
						v207 = and_r(v119, v206);
						v208 = any(&v207);
						if v208 {
							v211 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v212 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v211);
							v213 = bsl_w(v207, v212, v120);
							v214 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v215 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v214);
							v216 = bsl_w(v207, v215, v121);
							v217 = bsl_r(v207, splat(if false { u32::MAX } else { 0 }), v122);
							v218 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v219 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, v60, v218);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, v219);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v207, 80);
							v222 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v89, v218, splat(4u32 as u32));
							v223 = i6cb1b1828b1e6a1d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a1, v222);
							v225 = ceq_r(v223, R([vdupq_n_u32(0); 2]));
							v226 = and_r(v207, v225);
							v228 = bsl_r(v226, add_r(v123, splat(1u32 as u32)), v123);
							v229 = cgt_r(a3, splat(0u32 as u32));
							v232 = and_r(v229, ceq_r(v228, a3));
							v233 = and_r(v226, v232);
							v234 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v235 = bsl_r(v233, v234, v124);
							v236 = bsl_r(v233, v125, v126);
							v238 = bsl_r(v207, add_r(v125, splat(1u32 as u32)), v125);
							v239 = bic_r(v207, v84);
							v240 = any(&v239);
							if v240 {
								v243 = iff89a64e3e6ac74d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v239, a0, v93, v97, v217, v213, v216);
								{ let i = words2(iota(0)); stj_u32(v239, v243, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v119, v120, v121, v122, v123, v124, v125, v126) = (v239, v213, v216, v217, v228, v235, v238, v236);
								continue 'l9;
							} else {
								(v129, v130, v131, v132) = (v228, v236, v238, v235);
								break 'b15;
							}
						} else {
							(v129, v130, v131, v132) = (v123, v126, v125, v124);
							break 'b15;
						}
					} else {
						(v129, v130, v131, v132) = (v123, v126, v125, v124);
						break 'b15;
					}
				}
				'b21: {
					v133 = ceq_r(v102, R([vdupq_n_u32(0); 2]));
					v136 = and_r(v133, ceq_r(a3, add_r(v129, splat(1u32 as u32))));
					v137 = ((-1i64 as i32) as i64);
					v138 = ia02f6f41be149642(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, v137, v137);
					v139 = add_r(a4, splat(0u32 as u32));
					v141 = add64(splat64(a1 as u64), cat_w(v139, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v139); stj_u32(v85, (lo::<2, 4>(v93)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v144 = add_r(a4, splat(4u32 as u32));
					v146 = add64(splat64(a1 as u64), cat_w(v144, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v144); stj_u32(v85, (lo::<2, 4>(v97)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v149 = add_r(a4, splat(8u32 as u32));
					v151 = add64(splat64(a1 as u64), cat_w(v149, R([vdupq_n_u32(0); 2])));
					v152 = lo::<2, 4>(v101);
					{ let i = words2(v149); stj_u32(v85, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(12u32 as u32));
					v156 = add64(splat64(a1 as u64), cat_w(v154, R([vdupq_n_u32(0); 2])));
					v157 = i85bca37d1e264a51(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93);
					{ let i = words2(v154); stj_u32(v85, v157, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v159); stj_u32(v85, v130, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = add_r(a4, splat(20u32 as u32));
					v165 = add64(splat64(a1 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
					v166 = v102;
					v167 = bic_r(v85, v166);
					v168 = v136;
					v169 = bic_r(v167, v168);
					{ let i = words2(v163); stj_u32(v85, bsl_r(v167, bsl_r(v169, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v173 = add_r(a4, splat(24u32 as u32));
					v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
					v176 = bic_r(v85, v168);
					{ let i = words2(v173); stj_u32(v85, add_r(v131, bsl_r(v176, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(28u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v180); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v184); stj_u32(v85, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v188 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v188); stj_u32(v85, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v192 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v192); stj_u32(v85, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v196 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v196); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v85, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v201 = and_r(v85, v168);
					v202 = any(&v201);
					if v202 {
						v247 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v247); stj_u32(v201, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v251); stj_u32(v201, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v255); stj_u32(v201, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v259); stj_u32(v201, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v263 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v263); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v267 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v267); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v271 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v271); stj_u32(v201, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v284, v285, v286, v287, v288) = (v201, splat(0u32 as u32), splat(0u32 as u32), v84, splat(0u32 as u32));
						'l20: loop {
							'b28: {
								v289 = any(&v284);
								if v289 {
									v298 = clt_r(v285, v138);
									v299 = and_r(v284, v298);
									v300 = any(&v299);
									if v300 {
										'b38: {
											v304 = i92bc50c0200f94be(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v299, a0, v93, v97, v137, v137, cat_w(v285, R([vdupq_n_u32(0); 2])));
											v306 = ceq_r(v304, splat(4294967295u32 as u32));
											v307 = and_r(v299, v306);
											v308 = bsl_r(v307, splat(8u32 as u32), v286);
											v309 = orr_r(v287, v307);
											v310 = bic_r(v299, v309);
											v311 = any(&v310);
											if v311 {
												'b44: {
													v314 = cat_w(v304, R([vdupq_n_u32(0); 2]));
													v315 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v316 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v310, splat64(a0 as u64), v93, v314, v315);
													v318 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v285));
													v320 = add_r(a4, mul_r(splat(4u32 as u32), v318));
													v322 = add64(splat64(a1 as u64), cat_w(v320, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v320); stj_u32(v310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v325 = ceq_r(v316, splat(1u32 as u32));
													v326 = and_r(v310, v325);
													v327 = bic_r(v310, v325);
													v328 = any(&v326);
													if v328 {
														v337 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v338 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a1, a4, v318, v337);
														v340 = cne_r(v338, splat(4294967295u32 as u32));
														v341 = and_r(v326, v340);
														v342 = bic_r(v326, v340);
														v343 = bsl_r(v341, splat(3u32 as u32), v316);
														v346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v338, splat(1u32 as u32))));
														v349 = ld_u32(base_on(&v341, 0u64.wrapping_add((a1 as u64))), ix_on(v341, v346), 1);
														v350 = bsl_r(v341, v349, splat(0u32 as u32));
														v351 = any(&v342);
														if v351 {
															v372 = bsl_r(v342, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v350);
															(v354, v355) = (v343, v372);
															break 'b44;
														} else {
															(v354, v355) = (v343, v350);
															break 'b44;
														}
													} else {
														(v354, v355) = (v316, splat(0u32 as u32));
														break 'b44;
													}
												}
												v357 = ceq_r(v354, splat(6u32 as u32));
												v358 = and_r(v327, v357);
												v359 = bic_r(v327, v357);
												v360 = bsl_r(v358, splat(6u32 as u32), v308);
												v361 = orr_r(v309, v358);
												v363 = ceq_r(v354, splat(0u32 as u32));
												v364 = and_r(v359, v363);
												v365 = bsl_r(v364, splat(8u32 as u32), v360);
												v366 = orr_r(v361, v364);
												v367 = bic_r(v310, v366);
												v368 = any(&v367);
												if v368 {
													v375 = ceq_r(v354, splat(4u32 as u32));
													v378 = orr_r(v375, ceq_r(v354, splat(5u32 as u32)));
													v379 = and_r(v367, v378);
													v382 = bsl_r(v379, orr_r(v288, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v285.0[r], vdupq_n_u32(31))))))), v288);
													{ let i = words2(v320); stj_u32(v367, v354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v386 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(1u32 as u32))));
													{ let i = words2(v386); stj_u32(v367, v355, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v392 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(2u32 as u32))));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 2])));
													v395 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v392); stj_u32(v367, (lo::<2, 4>(v395)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v400 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(3u32 as u32))));
													v402 = add64(splat64(a1 as u64), cat_w(v400, R([vdupq_n_u32(0); 2])));
													v403 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v400); stj_u32(v367, (lo::<2, 4>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v331, v332, v333) = (v366, v365, v382);
													break 'b38;
												} else {
													(v331, v332, v333) = (v366, v365, v288);
													break 'b38;
												}
											} else {
												(v331, v332, v333) = (v309, v308, v288);
												break 'b38;
											}
										}
										v334 = bic_r(v299, v331);
										v335 = any(&v334);
										if v335 {
											v411 = bsl_r(v334, add_r(v285, splat(1u32 as u32)), v285);
											(v284, v285, v286, v287, v288) = (v334, v411, v332, v331, v333);
											continue 'l20;
										} else {
											(v291, v292, v293) = (v331, v333, v332);
											break 'b28;
										}
									} else {
										(v291, v292, v293) = (v287, v288, v286);
										break 'b28;
									}
								} else {
									(v291, v292, v293) = (v287, v288, v286);
									break 'b28;
								}
							}
							v294 = bic_r(v201, v291);
							v295 = any(&v294);
							if v295 {
								v414 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v414); stj_u32(v294, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v421 = bsl_r(v294, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v138))), splat(12u32 as u32));
								{ let i = words2(iota(0)); stj_u32(v294, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v423 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v277, v278, v279, v280) = (v291, v421, v293, v423);
								break 'b21;
							} else {
								(v277, v278, v279, v280) = (v291, splat(12u32 as u32), v293, splat(if true { u32::MAX } else { 0 }));
								break 'b21;
							}
						}
					} else {
						(v277, v278, v279, v280) = (v84, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b21;
					}
				}
				v281 = bic_r(v85, v277);
				v282 = any(&v281);
				if v282 {
					(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v281, splat(0u32 as u32), splat64(0u64 as u64), v278, v277, v279, splat(v36 as u32), splat(v36 as u32), v280);
					'l29: loop {
						'b41: {
							v437 = any(&v428);
							if v437 {
								v446 = clt_r(v429, v131);
								v447 = and_r(v428, v446);
								v448 = any(&v447);
								if v448 {
									'b54: {
										v451 = ceq_r(v429, splat(0u32 as u32));
										v452 = cne_r(v132, splat(4294967295u32 as u32));
										v453 = and_r(v451, v452);
										v454 = v453;
										v455 = and_r(v447, v454);
										v456 = bic_r(v447, v454);
										v457 = bsl_r(v455, v130, splat(4294967295u32 as u32));
										v458 = any(&v456);
										if v458 {
											v463 = orr_r(orr_r(cgt_r(v429, splat(0u32 as u32)), v452), v136);
											(v491, v492, v493) = (v456, splat(0u32 as u32), v457);
											'l53: loop {
												'b64: {
													v494 = any(&v491);
													if v494 {
														v500 = clt_r(v492, v131);
														v504 = and_r(and_r(v500, ceq_r(v493, splat(4294967295u32 as u32))), v463);
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b74: {
																v512 = eq64(and_r(shrv64(v430, and_r(lo::<2, 4>(cat_w(v492, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v513 = v512;
																v514 = and_r(v505, v513);
																v515 = any(&v514);
																if v515 {
																	v518 = i555d8d70348c7656(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, v93, v97, v492);
																	v519 = id66fe7b9d84ba6ac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, a1, a4, v431, v93, v97, v518, v102, v136, v101);
																	v520 = bsl_r(v514, v519, v512);
																	v523 = v520;
																	break 'b74;
																} else {
																	v523 = v512;
																	break 'b74;
																}
															}
															v524 = v523;
															v525 = and_r(v505, v524);
															v526 = bsl_r(v525, v492, v493);
															v527 = bic_r(v505, v432);
															v528 = any(&v527);
															if v528 {
																v531 = bsl_r(v527, add_r(v492, splat(1u32 as u32)), v492);
																(v491, v492, v493) = (v527, v531, v526);
																continue 'l53;
															} else {
																v496 = v526;
																break 'b64;
															}
														} else {
															v496 = v493;
															break 'b64;
														}
													} else {
														v496 = v493;
														break 'b64;
													}
												}
												v497 = bic_r(v456, v432);
												v498 = cne_r(v496, splat(4294967295u32 as u32));
												(v534, v535, v536) = (v497, splat(0u32 as u32), v496);
												'l70: loop {
													'b85: {
														v537 = any(&v534);
														if v537 {
															v548 = clt_r(v535, v131);
															v551 = and_r(v548, ceq_r(v536, splat(4294967295u32 as u32)));
															v552 = and_r(v534, v551);
															v553 = any(&v552);
															if v553 {
																v560 = eq64(and_r(shrv64(v430, and_r(lo::<2, 4>(cat_w(v535, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v561 = and_r(v552, v560);
																v562 = bsl_r(v561, v535, v536);
																v563 = bic_r(v552, v432);
																v564 = any(&v563);
																if v564 {
																	v568 = bsl_r(v563, add_r(v535, splat(1u32 as u32)), v535);
																	(v534, v535, v536) = (v563, v568, v562);
																	continue 'l70;
																} else {
																	v539 = v562;
																	break 'b85;
																}
															} else {
																v539 = v536;
																break 'b85;
															}
														} else {
															v539 = v536;
															break 'b85;
														}
													}
													v541 = and_r(cne_r(v539, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v544 = and_r(v541, ceq_r(v498, R([vdupq_n_u32(0); 2])));
													v545 = and_r(v497, v544);
													v546 = any(&v545);
													if v546 {
														v571 = i555d8d70348c7656(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v545, a0, v93, v97, v539);
														v572 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, v60, v571);
														ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, v572);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v545, 80);
														v575 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, v89, v571, splat(4u32 as u32));
														v576 = ne64(v575, splat64(v105 as u64));
														v578 = and_r(v576, ne64(v575, splat64(v108 as u64)));
														v581 = and_r(v578, ne64(v575, splat64(v111 as u64)));
														v582 = and_r(v545, v581);
														v583 = any(&v582);
														if v583 {
															v586 = bsl_r(v582, splat(4294967295u32 as u32), v539);
															(v589, v590, v591) = (v582, splat(0u32 as u32), v586);
															'l113: loop {
																v592 = any(&v589);
																if v592 {
																	v594 = clt_r(v590, splat(64u32 as u32));
																	v597 = and_r(v594, ceq_r(v591, splat(4294967295u32 as u32)));
																	v598 = and_r(v589, v597);
																	v599 = any(&v598);
																	if v599 {
																		'b140: {
																			v602 = add_r(a6, v590);
																			v605 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v598, v602), 1);
																			v606 = v605;
																			v607 = clt_r(v606, v131);
																			v608 = v607;
																			v609 = and_r(v598, v608);
																			v610 = bic_r(v598, v608);
																			v611 = any(&v609);
																			if v611 {
																				v614 = i555d8d70348c7656(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v609, a0, v93, v97, v606);
																				v615 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, v60, v614);
																				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, v615);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v609, 80);
																				v618 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, v89, v614, splat(4u32 as u32));
																				v621 = v618;
																				break 'b140;
																			} else {
																				v621 = splat64(v38 as u64);
																				break 'b140;
																			}
																		}
																		v622 = bsl_w(v610, splat64(v105 as u64), v621);
																		v627 = and_r(v607, eq64(and_r(shrv64(v430, and_r(lo::<2, 4>(cat_w(v605, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v629 = and_r(v627, ne64(v622, splat64(v105 as u64)));
																		v631 = and_r(v629, ne64(v622, splat64(v108 as u64)));
																		v634 = and_r(v631, ne64(v622, splat64(v111 as u64)));
																		v635 = and_r(v598, v634);
																		v636 = bsl_r(v635, v606, v591);
																		v637 = bic_r(v598, v432);
																		v638 = any(&v637);
																		if v638 {
																			v641 = bsl_r(v637, add_r(v590, splat(1u32 as u32)), v590);
																			(v589, v590, v591) = (v637, v641, v636);
																			continue 'l113;
																		} else {
																			v466 = v636;
																			break 'b54;
																		}
																	} else {
																		v466 = v591;
																		break 'b54;
																	}
																} else {
																	v466 = v591;
																	break 'b54;
																}
															}
														} else {
															v466 = v539;
															break 'b54;
														}
													} else {
														v466 = v539;
														break 'b54;
													}
												}
											}
										} else {
											v466 = v457;
											break 'b54;
										}
									}
									'b65: {
										v470 = bsl_w(v447, orr_r(v430, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v466, R([vdupq_n_u32(0); 2]))), splat(63)))), v430);
										v471 = i555d8d70348c7656(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v466);
										v472 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v473 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										{ let i = words2(iota(0)); stj_u64(v447, v473, |j| (((cx.fp as u64).wrapping_add(13824)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v475 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										v476 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v60, v471);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v476);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v479 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(4u32 as u32));
										v480 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v60, v471);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v480);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v483 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(5u32 as u32));
										v484 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v485 = i8a466901cc97258a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v484, v475);
										v487 = eq64(v479, splat64(v111 as u64));
										v488 = and_r(v447, v487);
										v489 = any(&v488);
										if v489 {
											v644 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let i = words2(iota(0)); stj_u32(v488, v431, |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v646 = i4277a007b73f2a87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v488, splat64(a0 as u64), splat64(a1 as u64), a4, v431, v93, v97, v471, v112, v644);
											v648 = cne_r(v646, splat(0u32 as u32));
											v649 = and_r(v488, v648);
											v650 = bsl_r(v649, v646, v433);
											v651 = orr_r(v432, v649);
											v652 = bic_r(v488, v651);
											v653 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(4 * r))));
											v654 = bsl_r(v652, v653, v431);
											(v657, v658, v659, v660) = (v652, v651, v654, v650);
											break 'b65;
										} else {
											(v657, v658, v659, v660) = (v33, v432, v431, v433);
											break 'b65;
										}
									}
									'b78: {
										v661 = bic_r(v447, v657);
										v662 = bic_r(v661, v658);
										v663 = any(&v662);
										if v663 {
											v665 = ceq_r(v132, splat(4294967295u32 as u32));
											v666 = eq64(v479, splat64(v105 as u64));
											v668 = orr_r(v665, v666);
											v669 = bic_r(v662, v668);
											v670 = bic_r(v669, v454);
											v672 = clt_r(v466, v130);
											v673 = bic_r(v670, v672);
											v676 = bsl_r(v669, bsl_r(v670, bsl_r(v673, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v688, v689, v690, v691, v692, v693, v694) = (v662, splat(0u32 as u32), v660, v658, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v434);
											'l77: loop {
												'b99: {
													v695 = any(&v688);
													if v695 {
														v706 = clt_r(v689, v485);
														v707 = and_r(v688, v706);
														v708 = any(&v707);
														if v708 {
															'b116: {
																v711 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v713 = i05a2a09592260e5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v707, a0, v93, v97, v711, v475, cat_w(v689, R([vdupq_n_u32(0); 2])));
																v715 = ceq_r(v713, splat(4294967295u32 as u32));
																v716 = and_r(v707, v715);
																v717 = bsl_r(v716, splat(8u32 as u32), v690);
																v718 = orr_r(v691, v716);
																v719 = bic_r(v707, v718);
																v720 = any(&v719);
																if v720 {
																	v723 = cat_w(v713, R([vdupq_n_u32(0); 2]));
																	v724 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v725 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v719, splat64(a0 as u64), v93, v723, v724);
																	v727 = ceq_r(v725, splat(0u32 as u32));
																	v728 = and_r(v719, v727);
																	v729 = bsl_r(v728, splat(8u32 as u32), v717);
																	v730 = orr_r(v718, v728);
																	v731 = bic_r(v719, v730);
																	v732 = any(&v731);
																	if v732 {
																		'b133: {
																			v742 = ceq_r(v725, splat(1u32 as u32));
																			v743 = v742;
																			v744 = and_r(v731, v743);
																			v745 = any(&v744);
																			if v745 {
																				v748 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v749 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v744, a1, a4, v659, v748);
																				v751 = bsl_r(v744, ceq_r(v749, splat(4294967295u32 as u32)), v742);
																				v754 = v751;
																				break 'b133;
																			} else {
																				v754 = v742;
																				break 'b133;
																			}
																		}
																		v755 = v754;
																		v756 = and_r(v731, v755);
																		v757 = bsl_r(v756, splat(if true { u32::MAX } else { 0 }), v692);
																		v759 = ceq_r(v725, splat(6u32 as u32));
																		v760 = and_r(v731, v759);
																		v761 = bsl_r(v760, splat(if true { u32::MAX } else { 0 }), v693);
																		(v735, v736, v737, v738) = (v730, v729, v757, v761);
																		break 'b116;
																	} else {
																		(v735, v736, v737, v738) = (v730, v729, v692, v693);
																		break 'b116;
																	}
																} else {
																	(v735, v736, v737, v738) = (v718, v717, v692, v693);
																	break 'b116;
																}
															}
															v739 = bic_r(v707, v735);
															v740 = any(&v739);
															if v740 {
																v764 = bsl_r(v739, add_r(v689, splat(1u32 as u32)), v689);
																(v688, v689, v690, v691, v692, v693, v694) = (v739, v764, v736, v735, v737, v738, v713);
																continue 'l77;
															} else {
																(v697, v698, v699, v700, v701) = (v735, v736, v737, v738, v713);
																break 'b99;
															}
														} else {
															(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
															break 'b99;
														}
													} else {
														(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
														break 'b99;
													}
												}
												v702 = bic_r(v662, v697);
												v703 = any(&v702);
												if v703 {
													'b128: {
														v767 = v666;
														v768 = bic_r(v702, v767);
														v769 = any(&v768);
														if v769 {
															v772 = ib62d0b154d4782c4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v768, a1, v483, v485);
															v773 = bsl_r(v768, v772, splat(4294967295u32 as u32));
															v776 = v773;
															break 'b128;
														} else {
															v776 = splat(4294967295u32 as u32);
															break 'b128;
														}
													}
													'b139: {
														v777 = and_r(v702, v767);
														v778 = any(&v777);
														if v778 {
															(v787, v788, v789) = (v777, splat(0u32 as u32), splat(4294967295u32 as u32));
															'l138: loop {
																'b149: {
																	v790 = any(&v787);
																	if v790 {
																		v811 = clt_r(v788, splat(6u32 as u32));
																		v814 = and_r(v811, ceq_r(v789, splat(4294967295u32 as u32)));
																		v815 = and_r(v787, v814);
																		v816 = any(&v815);
																		if v816 {
																			'b159: {
																				v821 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v788)));
																				v823 = add64(splat64(a1 as u64), cat_w(v821, R([vdupq_n_u32(0); 2])));
																				v824 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v815, v821), 1);
																				v826 = ne64(cat_w(v824, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																				v827 = v826;
																				v828 = and_r(v815, v827);
																				v829 = any(&v828);
																				if v829 {
																					v832 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v828, v821), 1);
																					v835 = bsl_r(v828, eq64(cat_w(v832, R([vdupq_n_u32(0); 2])), v483), v826);
																					v838 = v835;
																					break 'b159;
																				} else {
																					v838 = v826;
																					break 'b159;
																				}
																			}
																			v839 = v838;
																			v840 = and_r(v815, v839);
																			v841 = bsl_r(v840, v788, v789);
																			v842 = bic_r(v815, v697);
																			v843 = any(&v842);
																			if v843 {
																				v846 = bsl_r(v842, add_r(v788, splat(1u32 as u32)), v788);
																				(v787, v788, v789) = (v842, v846, v841);
																				continue 'l138;
																			} else {
																				v792 = v841;
																				break 'b149;
																			}
																		} else {
																			v792 = v789;
																			break 'b149;
																		}
																	} else {
																		v792 = v789;
																		break 'b149;
																	}
																}
																v793 = bic_r(v777, v697);
																v795 = ceq_r(v792, splat(4294967295u32 as u32));
																v796 = and_r(v793, v795);
																v797 = bsl_r(v796, splat(7u32 as u32), v698);
																v798 = orr_r(v697, v796);
																v799 = bic_r(v793, v657);
																v800 = bic_r(v799, v798);
																v802 = orr_r(v699, v700);
																v803 = and_r(v800, v802);
																v804 = bsl_r(v803, splat(5u32 as u32), v797);
																v805 = orr_r(v798, v803);
																v806 = bic_r(v800, v657);
																v807 = bic_r(v806, v805);
																v808 = bsl_r(v807, splat(5u32 as u32), v701);
																v809 = bsl_r(v807, v792, v435);
																(v782, v783, v784, v785) = (v804, v805, v808, v809);
																break 'b139;
															}
														} else {
															(v782, v783, v784, v785) = (v698, v697, v701, v435);
															break 'b139;
														}
													}
													'b152: {
														if v769 {
															v850 = eq64(v479, splat64(v108 as u64));
															v851 = and_r(v768, v850);
															v852 = bic_r(v768, v850);
															v855 = and_r(ceq_r(v453, R([vdupq_n_u32(0); 2])), v699);
															v856 = and_r(v851, v855);
															v857 = bsl_r(v856, splat(4u32 as u32), v782);
															v858 = orr_r(v783, v856);
															v859 = bic_r(v851, v657);
															v860 = bic_r(v859, v858);
															v861 = bic_r(v860, v454);
															v863 = bsl_r(v860, bsl_r(v861, splat(4u32 as u32), splat(1u32 as u32)), v784);
															v865 = ceq_r(v776, splat(4294967295u32 as u32));
															v866 = bic_r(v860, v865);
															v868 = bsl_r(v860, bsl_r(v866, v776, splat(255u32 as u32)), v785);
															v869 = bsl_r(v860, splat(1u32 as u32), splat(0u32 as u32));
															v870 = any(&v852);
															if v870 {
																'b162: {
																	v882 = and_r(v700, v133);
																	v885 = orr_r(v699, and_r(v882, ceq_r(v136, R([vdupq_n_u32(0); 2]))));
																	v886 = v885;
																	v887 = bic_r(v852, v886);
																	v888 = any(&v887);
																	if v888 {
																		'b169: {
																			v891 = v133;
																			v892 = and_r(v887, v891);
																			v893 = any(&v892);
																			if v893 {
																				'b173: {
																					v910 = eq64(v483, v101);
																					v911 = v910;
																					v912 = bic_r(v892, v911);
																					v913 = any(&v912);
																					if v913 {
																						v919 = idd41a813116cf83a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, v483);
																						v920 = bsl_r(v912, v919, v910);
																						v923 = v920;
																						break 'b173;
																					} else {
																						v923 = v910;
																						break 'b173;
																					}
																				}
																				v924 = bsl_r(v892, v923, v133);
																				v916 = v924;
																				break 'b169;
																			} else {
																				v916 = v133;
																				break 'b169;
																			}
																		}
																		v917 = bsl_r(v887, v916, v885);
																		v896 = v917;
																		break 'b162;
																	} else {
																		v896 = v885;
																		break 'b162;
																	}
																}
																v899 = orr_r(v453, and_r(v896, v436));
																v900 = bic_r(v852, v899);
																v901 = v896;
																v902 = bic_r(v900, v901);
																v905 = bsl_r(v852, bsl_r(v900, bsl_r(v902, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v863);
																v906 = bic_r(v852, v865);
																v908 = bsl_r(v852, bsl_r(v906, v776, splat(255u32 as u32)), v868);
																(v873, v874, v875, v876, v877) = (v858, v905, v908, v869, v857);
																break 'b152;
															} else {
																(v873, v874, v875, v876, v877) = (v858, v863, v868, v869, v857);
																break 'b152;
															}
														} else {
															(v873, v874, v875, v876, v877) = (v783, v784, v785, splat(0u32 as u32), v782);
															break 'b152;
														}
													}
													v878 = bic_r(v702, v657);
													v879 = bic_r(v878, v873);
													v880 = any(&v879);
													if v880 {
														'b172: {
															v926 = ceq_r(v874, splat(1u32 as u32));
															v929 = orr_r(v926, ceq_r(v874, splat(2u32 as u32)));
															v930 = and_r(v879, v929);
															v931 = any(&v930);
															if v931 {
																'b174: {
																	v935 = ceq_r(v776, splat(4294967295u32 as u32));
																	v936 = bic_r(v930, v935);
																	v937 = any(&v936);
																	if v937 {
																		v993 = ceq_r(v776, splat(2u32 as u32));
																		v994 = bic_r(v936, v993);
																		v996 = ceq_r(v776, splat(3u32 as u32));
																		v997 = bic_r(v994, v996);
																		v999 = ceq_r(v776, splat(6u32 as u32));
																		v1000 = bic_r(v997, v999);
																		v1004 = bsl_r(v936, bsl_r(v994, bsl_r(v997, bsl_r(v1000, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1007 = v1004;
																		break 'b174;
																	} else {
																		v1007 = splat(4294967295u32 as u32);
																		break 'b174;
																	}
																}
																'b182: {
																	v1009 = cne_r(v1007, splat(4294967295u32 as u32));
																	v1010 = and_r(v930, v1009);
																	v1011 = any(&v1010);
																	if v1011 {
																		'b186: {
																			v1013 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1015 = i05a2a09592260e5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1010, a0, v93, v97, v1013, v475, cat_w(v1007, R([vdupq_n_u32(0); 2])));
																			v1016 = cne_r(v1015, splat(4294967295u32 as u32));
																			v1017 = v1016;
																			v1018 = and_r(v1010, v1017);
																			v1019 = any(&v1018);
																			if v1019 {
																				v1029 = cat_w(v1015, R([vdupq_n_u32(0); 2]));
																				v1030 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1031 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1018, splat64(a0 as u64), v93, v1029, v1030);
																				v1033 = bsl_r(v1018, ceq_r(v1031, splat(1u32 as u32)), v1016);
																				v1036 = v1033;
																				break 'b186;
																			} else {
																				v1036 = v1016;
																				break 'b186;
																			}
																		}
																		v1037 = v1036;
																		v1038 = and_r(v1010, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1041 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1042 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1043 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1038, a1, a4, v659, v1042);
																			v1045 = cne_r(v1043, splat(4294967295u32 as u32));
																			v1046 = and_r(v1038, v1045);
																			v1047 = any(&v1046);
																			if v1047 {
																				'b207: {
																					v1052 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1043, splat(1u32 as u32))));
																					v1055 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1046, v1052), 1);
																					v1057 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1058 = clt_r(v1057, splat(6u32 as u32));
																					v1059 = v1058;
																					v1060 = and_r(v1046, v1059);
																					v1061 = any(&v1060);
																					if v1061 {
																						v1065 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1067 = ceq_r(v1057, splat(2u32 as u32));
																						v1068 = bic_r(v1060, v1067);
																						v1070 = ceq_r(v1057, splat(3u32 as u32));
																						v1071 = bic_r(v1068, v1070);
																						v1073 = ceq_r(v1057, splat(6u32 as u32));
																						v1074 = bic_r(v1071, v1073);
																						v1079 = bsl_r(v1060, ceq_r(v1065, bsl_r(v1068, bsl_r(v1071, bsl_r(v1074, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1058);
																						v1082 = v1079;
																						break 'b207;
																					} else {
																						v1082 = v1058;
																						break 'b207;
																					}
																				}
																				v1083 = v1082;
																				v1084 = and_r(v1046, v1083);
																				v1085 = bsl_r(v1084, v1055, splat(4294967295u32 as u32));
																				v1022 = v1085;
																				break 'b182;
																			} else {
																				v1022 = splat(4294967295u32 as u32);
																				break 'b182;
																			}
																		} else {
																			v1022 = splat(4294967295u32 as u32);
																			break 'b182;
																		}
																	} else {
																		v1022 = splat(4294967295u32 as u32);
																		break 'b182;
																	}
																}
																'b193: {
																	v1024 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1025 = and_r(v930, v1024);
																	v1026 = bic_r(v930, v1024);
																	v1027 = any(&v1025);
																	if v1027 {
																		v1088 = bsl_r(v1025, and_r(v1022, splat(255u32 as u32)), splat(255u32 as u32));
																		v1091 = v1088;
																		break 'b193;
																	} else {
																		v1091 = splat(255u32 as u32);
																		break 'b193;
																	}
																}
																v1096 = orr_r(ceq_r(and_r(v102, ceq_r(v776, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v453);
																v1097 = and_r(v1026, v1096);
																v1098 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																v1099 = bsl_r(v1097, v1098, splat(4294967295u32 as u32));
																v1100 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																v1101 = bsl_r(v1097, v1100, v1091);
																v1102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stj_u32(v1097, add_r(v1102, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v940, v941) = (v1099, v1101);
																break 'b172;
															} else {
																(v940, v941) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b172;
															}
														}
														v943 = add_r(a4, mul_r(splat(4u32 as u32), v659));
														{ let i = words2(v943); stj_u32(v879, v874, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v949 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(1u32 as u32))));
														v951 = add64(splat64(a1 as u64), cat_w(v949, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v949); stj_u32(v879, (lo::<2, 4>(v483)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v956 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(2u32 as u32))));
														{ let i = words2(v956); stj_u32(v879, v485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v962 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(3u32 as u32))));
														v964 = add64(splat64(a1 as u64), cat_w(v962, R([vdupq_n_u32(0); 2])));
														v966 = orr_r(v875, R(core::array::from_fn(|r| vshlq_u32(v676.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v962); stj_u32(v879, orr_r(v966, R(core::array::from_fn(|r| vshlq_u32(v876.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v972 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(4u32 as u32))));
														v974 = add64(splat64(a1 as u64), cat_w(v972, R([vdupq_n_u32(0); 2])));
														v975 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v972); stj_u32(v879, (lo::<2, 4>(v975)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v980 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(5u32 as u32))));
														v982 = add64(splat64(a1 as u64), cat_w(v980, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v980); stj_u32(v879, (lo::<2, 4>(v475)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(6u32 as u32))));
														{ let i = words2(v987); stj_u32(v879, v940, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1106, v1107, v1108) = (v879, splat(0u32 as u32), splat(0u32 as u32));
														'l175: loop {
															'b185: {
																v1109 = any(&v1106);
																if v1109 {
																	v1128 = clt_r(v1107, v485);
																	v1129 = and_r(v1106, v1128);
																	v1130 = any(&v1129);
																	if v1130 {
																		'b196: {
																			v1133 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1135 = i05a2a09592260e5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, a0, v93, v97, v1133, v475, cat_w(v1107, R([vdupq_n_u32(0); 2])));
																			v1136 = cat_w(v1135, R([vdupq_n_u32(0); 2]));
																			v1137 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1138 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, splat64(a0 as u64), v93, v1136, v1137);
																			v1139 = add_r(v659, splat(8u32 as u32));
																			v1141 = add_r(v1139, mul_r(splat(4u32 as u32), v1107));
																			v1143 = add_r(a4, mul_r(splat(4u32 as u32), v1141));
																			v1145 = add64(splat64(a1 as u64), cat_w(v1143, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1143); stj_u32(v1129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1148 = ceq_r(v1138, splat(1u32 as u32));
																			v1149 = and_r(v1129, v1148);
																			v1150 = any(&v1149);
																			if v1150 {
																				v1153 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1154 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1149, a1, a4, v1141, v1153);
																				v1155 = cne_r(v1154, splat(4294967295u32 as u32));
																				v1158 = and_r(v1155, cge_r(v1154, v659));
																				v1159 = and_r(v1149, v1158);
																				v1160 = bic_r(v1149, v1158);
																				v1161 = bsl_r(v1159, splat(3u32 as u32), v1138);
																				v1164 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(1u32 as u32))));
																				v1166 = add64(splat64(a1 as u64), cat_w(v1164, R([vdupq_n_u32(0); 2])));
																				v1167 = ld_u32(base_on(&v1159, 0u64.wrapping_add((a1 as u64))), ix_on(v1159, v1164), 1);
																				v1168 = bsl_r(v1159, v1167, splat(0u32 as u32));
																				v1169 = any(&v1160);
																				if v1169 {
																					v1212 = v1155;
																					v1213 = and_r(v1160, v1212);
																					v1214 = bic_r(v1160, v1212);
																					v1215 = bsl_r(v1213, splat(2u32 as u32), v1161);
																					v1216 = ld_u32(base_on(&v1213, 0u64.wrapping_add((a1 as u64))), ix_on(v1213, v1164), 1);
																					v1217 = bsl_r(v1213, v1216, v1168);
																					v1218 = any(&v1214);
																					if v1218 {
																						'b208: {
																							v1222 = and_r(v102, cne_r(v776, splat(4294967295u32 as u32)));
																							v1225 = and_r(v1222, ceq_r(v1107, splat(0u32 as u32)));
																							v1226 = and_r(v1214, v1225);
																							v1227 = bic_r(v1214, v1225);
																							v1228 = any(&v1226);
																							if v1228 {
																								v1231 = bsl_r(v1226, splat(65535u32 as u32), v1217);
																								v1234 = v1231;
																								break 'b208;
																							} else {
																								v1234 = v1217;
																								break 'b208;
																							}
																						}
																						v1235 = any(&v1227);
																						if v1235 {
																							v1238 = ceq_r(v776, splat(4294967295u32 as u32));
																							v1239 = bic_r(v1227, v1238);
																							v1242 = orr_r(v941, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1239, v776, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1245 = bsl_r(v1227, orr_r(v1242, R(core::array::from_fn(|r| vshlq_u32(v1107.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1234);
																							(v1172, v1173) = (v1215, v1245);
																							break 'b196;
																						} else {
																							(v1172, v1173) = (v1215, v1234);
																							break 'b196;
																						}
																					} else {
																						(v1172, v1173) = (v1215, v1217);
																						break 'b196;
																					}
																				} else {
																					(v1172, v1173) = (v1161, v1168);
																					break 'b196;
																				}
																			} else {
																				(v1172, v1173) = (v1138, splat(0u32 as u32));
																				break 'b196;
																			}
																		}
																		v1174 = ceq_r(v1172, splat(2u32 as u32));
																		v1176 = orr_r(v1174, ceq_r(v1172, splat(4u32 as u32)));
																		v1179 = orr_r(v1176, ceq_r(v1172, splat(5u32 as u32)));
																		v1180 = and_r(v1129, v1179);
																		v1183 = bsl_r(v1180, orr_r(v1108, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1107.0[r], vdupq_n_u32(31))))))), v1108);
																		{ let i = words2(v1143); stj_u32(v1129, v1172, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1187 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(1u32 as u32))));
																		{ let i = words2(v1187); stj_u32(v1129, v1173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(2u32 as u32))));
																		v1195 = add64(splat64(a1 as u64), cat_w(v1193, R([vdupq_n_u32(0); 2])));
																		v1196 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1193); stj_u32(v1129, (lo::<2, 4>(v1196)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(3u32 as u32))));
																		v1203 = add64(splat64(a1 as u64), cat_w(v1201, R([vdupq_n_u32(0); 2])));
																		v1204 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1201); stj_u32(v1129, (lo::<2, 4>(shr64(v1204, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1209 = bic_r(v1129, v873);
																		v1210 = any(&v1209);
																		if v1210 {
																			v1249 = bsl_r(v1209, add_r(v1107, splat(1u32 as u32)), v1107);
																			(v1106, v1107, v1108) = (v1209, v1249, v1183);
																			continue 'l175;
																		} else {
																			v1111 = v1183;
																			break 'b185;
																		}
																	} else {
																		v1111 = v1108;
																		break 'b185;
																	}
																} else {
																	v1111 = v1108;
																	break 'b185;
																}
															}
															v1114 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(7u32 as u32))));
															{ let i = words2(v1114); stj_u32(v879, v1111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1121 = bsl_r(v879, add_r(v659, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v485))), v659);
															v1123 = ne64(v479, splat64(v105 as u64));
															v1124 = and_r(v879, v1123);
															v1125 = bsl_r(v1124, splat(if false { u32::MAX } else { 0 }), v436);
															(v679, v680, v681, v682, v683, v684) = (v873, v1121, v877, v874, v875, v1125);
															break 'b78;
														}
													} else {
														(v679, v680, v681, v682, v683, v684) = (v873, v659, v877, v874, v875, v436);
														break 'b78;
													}
												} else {
													(v679, v680, v681, v682, v683, v684) = (v697, v659, v698, v701, v435, v436);
													break 'b78;
												}
											}
										} else {
											(v679, v680, v681, v682, v683, v684) = (v658, v659, v660, v434, v435, v436);
											break 'b78;
										}
									}
									v685 = bic_r(v447, v679);
									v686 = any(&v685);
									if v686 {
										v1253 = bsl_r(v685, add_r(v429, splat(1u32 as u32)), v429);
										(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v685, v1253, v470, v680, v679, v681, v682, v683, v684);
										continue 'l29;
									} else {
										(v439, v440, v441) = (v679, v680, v681);
										break 'b41;
									}
								} else {
									(v439, v440, v441) = (v432, v431, v433);
									break 'b41;
								}
							} else {
								(v439, v440, v441) = (v432, v431, v433);
								break 'b41;
							}
						}
						v442 = bic_r(v281, v439);
						v443 = any(&v442);
						if v443 {
							'b61: {
								v1256 = and_r(v442, v168);
								v1257 = any(&v1256);
								if v1257 {
									v1261 = add_r(a4, mul_r(splat(4u32 as u32), v440));
									{ let i = words2(v1261); stj_u32(v1256, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1267 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
									{ let i = words2(v1267); stj_u32(v1256, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1273 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
									{ let i = words2(v1273); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1279 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
									{ let i = words2(v1279); stj_u32(v1256, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1285 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
									{ let i = words2(v1285); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1291 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
									{ let i = words2(v1291); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1297 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
									{ let i = words2(v1297); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1303 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
									{ let i = words2(v1303); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1307 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
									{ let i = words2(v180); stj_u32(v1256, v1307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1309 = bsl_r(v1256, splat(0u32 as u32), v441);
									v1310 = orr_r(v439, v1256);
									(v1313, v1314) = (v1310, v1309);
									break 'b61;
								} else {
									(v1313, v1314) = (v439, v441);
									break 'b61;
								}
							}
							v1315 = bic_r(v442, v1313);
							v1316 = any(&v1315);
							if v1316 {
								v1319 = add_r(a4, mul_r(splat(4u32 as u32), v440));
								{ let i = words2(v1319); stj_u32(v1315, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1325 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
								{ let i = words2(v1325); stj_u32(v1315, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1331 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
								{ let i = words2(v1331); stj_u32(v1315, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1337 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
								{ let i = words2(v1337); stj_u32(v1315, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1343 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
								{ let i = words2(v1343); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1349 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
								{ let i = words2(v1349); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
								{ let i = words2(v1355); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1361, v1362, v1363, v1364, v1365) = (v1315, splat(0u32 as u32), v1314, v1313, splat(0u32 as u32));
								'l73: loop {
									'b92: {
										v1366 = any(&v1361);
										if v1366 {
											v1375 = clt_r(v1362, v138);
											v1376 = and_r(v1361, v1375);
											v1377 = any(&v1376);
											if v1377 {
												'b112: {
													v1381 = i92bc50c0200f94be(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1376, a0, v93, v97, v137, v137, cat_w(v1362, R([vdupq_n_u32(0); 2])));
													v1383 = ceq_r(v1381, splat(4294967295u32 as u32));
													v1384 = and_r(v1376, v1383);
													v1385 = bsl_r(v1384, splat(8u32 as u32), v1363);
													v1386 = orr_r(v1364, v1384);
													v1387 = bic_r(v1376, v1386);
													v1388 = any(&v1387);
													if v1388 {
														'b119: {
															v1391 = cat_w(v1381, R([vdupq_n_u32(0); 2]));
															v1392 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1393 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1387, splat64(a0 as u64), v93, v1391, v1392);
															v1394 = add_r(v440, splat(8u32 as u32));
															v1396 = add_r(v1394, mul_r(splat(4u32 as u32), v1362));
															v1398 = ceq_r(v1393, splat(1u32 as u32));
															v1399 = and_r(v1387, v1398);
															v1400 = bic_r(v1387, v1398);
															v1401 = any(&v1399);
															if v1401 {
																v1410 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1411 = i4176083a9ee8ee7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1399, a1, a4, v440, v1410);
																v1413 = ceq_r(v1411, splat(4294967295u32 as u32));
																v1414 = and_r(v1399, v1413);
																v1415 = bsl_r(v1414, splat(6u32 as u32), v1385);
																v1416 = orr_r(v1386, v1414);
																v1417 = bic_r(v1399, v1416);
																v1418 = bsl_r(v1417, splat(2u32 as u32), v1393);
																v1421 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1411, splat(1u32 as u32))));
																v1424 = ld_u32(base_on(&v1417, 0u64.wrapping_add((a1 as u64))), ix_on(v1417, v1421), 1);
																v1425 = bsl_r(v1417, v1424, splat(0u32 as u32));
																(v1428, v1429, v1430, v1431) = (v1418, v1415, v1416, v1425);
																break 'b119;
															} else {
																(v1428, v1429, v1430, v1431) = (v1393, v1385, v1386, splat(0u32 as u32));
																break 'b119;
															}
														}
														v1433 = ceq_r(v1428, splat(6u32 as u32));
														v1434 = and_r(v1400, v1433);
														v1435 = bic_r(v1400, v1433);
														v1436 = bsl_r(v1434, splat(6u32 as u32), v1429);
														v1437 = orr_r(v1430, v1434);
														v1439 = ceq_r(v1428, splat(0u32 as u32));
														v1440 = and_r(v1435, v1439);
														v1441 = bsl_r(v1440, splat(8u32 as u32), v1436);
														v1442 = orr_r(v1437, v1440);
														v1443 = bic_r(v1387, v1442);
														v1444 = any(&v1443);
														if v1444 {
															v1448 = bsl_r(v1443, orr_r(v1365, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1362.0[r], vdupq_n_u32(31))))))), v1365);
															v1450 = add_r(a4, mul_r(splat(4u32 as u32), v1396));
															{ let i = words2(v1450); stj_u32(v1443, v1428, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(1u32 as u32))));
															{ let i = words2(v1456); stj_u32(v1443, v1431, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1462 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(2u32 as u32))));
															v1464 = add64(splat64(a1 as u64), cat_w(v1462, R([vdupq_n_u32(0); 2])));
															v1465 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1462); stj_u32(v1443, (lo::<2, 4>(v1465)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1470 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(3u32 as u32))));
															v1472 = add64(splat64(a1 as u64), cat_w(v1470, R([vdupq_n_u32(0); 2])));
															v1473 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1470); stj_u32(v1443, (lo::<2, 4>(shr64(v1473, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1404, v1405, v1406) = (v1442, v1441, v1448);
															break 'b112;
														} else {
															(v1404, v1405, v1406) = (v1442, v1441, v1365);
															break 'b112;
														}
													} else {
														(v1404, v1405, v1406) = (v1386, v1385, v1365);
														break 'b112;
													}
												}
												v1407 = bic_r(v1376, v1404);
												v1408 = any(&v1407);
												if v1408 {
													v1481 = bsl_r(v1407, add_r(v1362, splat(1u32 as u32)), v1362);
													(v1361, v1362, v1363, v1364, v1365) = (v1407, v1481, v1405, v1404, v1406);
													continue 'l73;
												} else {
													(v1368, v1369, v1370) = (v1404, v1406, v1405);
													break 'b92;
												}
											} else {
												(v1368, v1369, v1370) = (v1364, v1365, v1363);
												break 'b92;
											}
										} else {
											(v1368, v1369, v1370) = (v1364, v1365, v1363);
											break 'b92;
										}
									}
									v1371 = bic_r(v1315, v1368);
									v1372 = any(&v1371);
									if v1372 {
										v1486 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
										{ let i = words2(v1486); stj_u32(v1371, v1369, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1490 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
										{ let i = words2(v180); stj_u32(v1371, v1490, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1492 = bsl_r(v1371, splat(0u32 as u32), v1370);
										v117 = v1492;
										break 'b10;
									} else {
										v117 = v1370;
										break 'b10;
									}
								}
							} else {
								v117 = v1314;
								break 'b10;
							}
						} else {
							v117 = v441;
							break 'b10;
						}
					}
				} else {
					v117 = v279;
					break 'b10;
				}
			}
		} else {
			v117 = splat(0u32 as u32);
			break 'b10;
		}
	}
	return v117;
}

/// `claim`, called.
pub(super) unsafe fn i6f6e77cf99b2c312(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ch_rules`, called.
pub(super) unsafe fn i6f90d9e98be2854d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = lda_u64(a1, v0);
		v8 = eq64(v6, splat64(18446744073709551615u64 as u64));
		v9 = bic_r(v0, v8);
		v13 = ceq_r(bsl_r(v9, (lo::<2, 4>(v6)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v14, v19);
			v23 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v14, a0, bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)));
			v24 = bsl_r(v14, v23, splat(0u32 as u32));
			v27 = v24;
			break 'b3;
		} else {
			v27 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v27;
}


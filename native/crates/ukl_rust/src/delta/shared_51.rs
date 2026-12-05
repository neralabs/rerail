//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_cmp`, called.
pub(super) unsafe fn i9b6d21aad25f8d32(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v49: R<4>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v72: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, splat(0u32 as u32), splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(v32, a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v55 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a1, a2, and_r((lo::<2, 4>(shrv64(v49, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v32), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)));
							v56 = (words2(v32)[first(&v44) & 7] as u32);
							v57 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a0, v56);
							v59 = ne64(v55, v57);
							v60 = and_r(v44, v59);
							v62 = lt64s(v55, v57);
							v63 = bic_r(v60, v62);
							v65 = bsl_r(v60, bsl_r(v63, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v66 = orr_r(v34, v60);
							v67 = bic_r(v44, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v32, splat(1u32 as u32)), v32);
								(v31, v32, v33, v34) = (v67, v72, v65, v66);
								continue 'l3;
							} else {
								(v37, v38) = (v66, v65);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i78844f43cf76f1d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `merge_rowsout_items_inner`, called.
pub(super) unsafe fn i9b85058289ab77ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = if232bc09f26fa21f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `ch_free`, called.
pub(super) unsafe fn i9ba070ce1cd0be18(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v28: u32;
	let mut v33: R<2>;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20, v21) = (v2, 0u32, v11, v6);
			'l3: loop {
				'b7: {
					v28 = (((base_on(&v18, (a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19)))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v28 == 6u32)) {
						v38 = if any(&v18) { true } else { v20 };
						v39 = orr_r(v21, v18);
						(v42, v43) = (v39, v38);
						break 'b7;
					} else {
						(v42, v43) = (v21, v20);
						break 'b7;
					}
				}
				v44 = bic_r(v18, v42);
				v45 = any(&v44);
				if v45 {
					v48 = if any(&v44) { v19.wrapping_add(1u32) } else { v19 };
					if v45 {
						v51 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v18, v19, v20, v21) = (v44, v48, v43, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v42, v43);
							break 'b4;
						}
					} else {
						(v31, v32) = (v42, v43);
						break 'b4;
					}
				} else {
					(v31, v32) = (v42, v43);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v6, v11);
			break 'b4;
		}
	}
	v33 = bic_r(v2, v31);
	return (if any(&v33) { false } else { v32 });
}

/// `named_blocks_named_blocks_items_inner`, called.
pub(super) unsafe fn i9bc7663902392c45(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `packed_get`, called.
pub(super) unsafe fn i9bcfd36f5d3d6291(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i764572866529c852(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i747b321af022542f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `clif_f17_end_stated`, called.
#[inline]
pub(super) unsafe fn i9be0de23282536c1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = idc21e6e352ac81cb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i57ab55579344ceab(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `phase_enc`, called.
pub(super) unsafe fn i9c14c5b971c670e3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v19: i64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: i64;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v174: bool;
	let mut v167: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v176: R<2>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v201: bool;
	let mut v315: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v289: R<4>;
	let mut v293: R<4>;
	let mut v295: R<4>;
	let mut v297: R<4>;
	let mut v299: R<4>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v323: R<4>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v334: R<2>;
	let mut v335: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v344: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v404: R<2>;
	v6 = k;
	v19 = 0i64;
	v31 = add64(a0, splat64(336u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v32); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v36 = add64(a0, splat64(248u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = if40ab59e0b199fe9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v48 = lda_u32(add64(a0, splat64(320u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v56 = (l64(v36)[first(&v43) & 7] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				i188e6830dfb1bddf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			} else {
				ia70b6dd09f3788f7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, v56, v33, 0u32, v54);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12560), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12564), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = i8df10c72552638ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = ib13d432105be6e87(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, splat(0u32 as u32), v82);
			v85 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v87 = i8df10c72552638ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v85, splat(1u32 as u32)));
			v88 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v90 = ib13d432105be6e87(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v43, a0, v46, sub_r(v88, splat(1u32 as u32)), v82);
			v91 = cgt_r(v74, splat(0u32 as u32));
			v92 = v91;
			v93 = and_r(v43, v92);
			v94 = bic_r(v43, v92);
			v95 = any(&v93);
			if v95 {
				v98 = i8df10c72552638ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v101 = v98;
				break 'b8;
			} else {
				v101 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v102 = bsl_w(v94, splat64((0i64 as i64) as u64), v101);
			if v95 {
				v105 = ib13d432105be6e87(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v93, a0, v46, sub_r(v74, splat(1u32 as u32)), v82);
				v108 = v105;
				break 'b11;
			} else {
				v108 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v109 = bsl_w(v94, splat64((0i64 as i64) as u64), v108);
		(v111, v112) = (v43, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v113 = any(&v111);
				if v113 {
					v116 = clt_r(v112, v39);
					v117 = and_r(v111, v116);
					v118 = any(&v117);
					if v118 {
						v121 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v122 = cat_w(v112, R([vdupq_n_u32(0); 2]));
						v123 = mul64(v122, splat64(8u64 as u64));
						v124 = add64(v121, v123);
						v125 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v83, v84);
						sta_u64(v124, v117, v125);
						v127 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v128 = add64(v127, v123);
						v129 = lda_u64(v124, v117);
						v130 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v87, v90);
						v131 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
						v132 = i2b87ff4839c94f00(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v129, v130, v131);
						sta_u64(v128, v117, v132);
						v134 = fla((cx.fp as u64).wrapping_add(18432), 48);
						sta_u64(add64(v134, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v137 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v138 = add64(v137, v123);
						v139 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v138, v117, splat64(v139 as u64));
						v141 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v142 = add64(v141, v123);
						v143 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v117, v112, v102, v109);
						sta_u64(v142, v117, v143);
						v145 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v146 = add64(v145, v123);
						sta_u64(v146, v117, splat64(((!0u64)) as u64));
						v149 = fla((cx.fp as u64).wrapping_add(26112), 48);
						sta_u64(add64(v149, v123), v117, splat64((9223372036854775807i64 as i64) as u64));
						v152 = fla((cx.fp as u64).wrapping_add(24576), 48);
						sta_u64(add64(v152, v123), v117, splat64(0u64 as u64));
						v155 = fla((cx.fp as u64).wrapping_add(27648), 48);
						sta_u64(add64(v155, v123), v117, splat64(v139 as u64));
						v158 = fla((cx.fp as u64).wrapping_add(29184), 24);
						sta_u32(add64(v158, mul64(v122, splat64(4u64 as u64))), v117, splat(0u32 as u32));
						v162 = bic_r(v117, v42);
						v163 = any(&v162);
						if v163 {
							v167 = bsl_r(v162, add_r(v112, splat(1u32 as u32)), v112);
							(v111, v112) = (v162, v167);
							continue 'l12;
						} else {
							(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
							break 'b17;
						}
					} else {
						(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
						break 'b17;
					}
				} else {
					(v170, v171, v172, v173) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v91);
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v174 = any(&v170);
					if v174 {
						v179 = clt_r(v171, v81);
						v180 = and_r(v170, v179);
						v181 = any(&v180);
						if v181 {
							v184 = i8df10c72552638ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171);
							v185 = ib13d432105be6e87(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v180, a0, v46, v171, v82);
							v186 = v184;
							v189 = sub64(v186, v185);
							v190 = eor_r(v184, v185);
							v196 = bsl_r(v180, orr_r(v172, and_r(v82, lt64s(and_r(v190, eor_r(v184, v189)), splat64((0i64 as i64) as u64)))), v172);
							(v199, v200) = (v180, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v201 = any(&v199);
									if v201 {
										v208 = clt_r(v200, v39);
										v209 = and_r(v199, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v200, v184, v185);
											v214 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v215 = cat_w(v200, R([vdupq_n_u32(0); 2]));
											v216 = mul64(v215, splat64(8u64 as u64));
											v217 = add64(v214, v216);
											v218 = lda_u64(v217, v209);
											v220 = lt64s(v213, v218);
											v221 = bic_r(v209, v220);
											v222 = lda_u64(v217, v221);
											sta_u64(v217, v209, bsl_w(v221, v222, v213));
											v225 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v226 = add64(v225, v216);
											v227 = lda_u64(v226, v209);
											v229 = lt64s(v227, v213);
											v230 = bic_r(v209, v229);
											v231 = lda_u64(v226, v230);
											sta_u64(v226, v209, bsl_w(v230, v231, v213));
											v234 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v236 = add64(v234, mul64(v215, splat64(4u64 as u64)));
											v237 = ceq_r(v173, R([vdupq_n_u32(0); 2]));
											v238 = v237;
											v239 = bic_r(v209, v238);
											v240 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v241 = add64(v240, v216);
											v242 = lda_u64(v241, v239);
											v245 = orr_r(v237, ne64(v213, v242));
											v246 = bic_r(v209, v245);
											v247 = bsl_r(v246, splat(0u32 as u32), splat(1u32 as u32));
											v248 = lda_u32(v236, v209);
											sta_u32(v236, v209, add_r(v248, v247));
											sta_u64(v241, v209, v213);
											v252 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v253 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v255 = lda_u64(add64(v253, v216), v209);
											v256 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v258 = lda_u64(add64(v256, v216), v209);
											v259 = fla((cx.fp as u64).wrapping_add(34048), 16);
											i4668f40c8816aaa1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v213, v255, v171, v258);
											v261 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v209, 16);
											v264 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v265 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v266 = add64(v265, v216);
											v267 = lda_u64(v266, v209);
											{ let i = words2(iota(0)); stj_u64(v209, v267, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v269 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v270 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v271 = add64(v270, v216);
											v272 = lda_u64(v271, v209);
											{ let i = words2(iota(0)); stj_u64(v209, v272, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v274 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v275 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v276 = add64(v275, v216);
											v277 = lda_u64(v276, v209);
											{ let i = words2(iota(0)); stj_u64(v209, v277, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v279 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v280 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v281 = add64(v280, v216);
											v282 = lda_u64(v281, v209);
											{ let i = words2(iota(0)); stj_u64(v209, v282, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v284 = fla((cx.fp as u64).wrapping_add(35584), 16);
											i209a5ef63f1fec6b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v264, v252);
											v286 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v209, 16);
											v289 = fla((cx.fp as u64).wrapping_add(36096), 16);
											ib7aa8e6ee3102187(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v274, v252);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v209, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v209, 16);
											v293 = ld_u64(((cx.fp as u64).wrapping_add(34560)) as *const u8, iota(0), 16);
											sta_u64(v266, v209, v293);
											v295 = ld_u64(((cx.fp as u64).wrapping_add(34568)) as *const u8, iota(0), 16);
											sta_u64(v271, v209, v295);
											v297 = ld_u64(((cx.fp as u64).wrapping_add(35072)) as *const u8, iota(0), 16);
											sta_u64(v276, v209, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(35080)) as *const u8, iota(0), 16);
											sta_u64(v281, v209, v299);
											v301 = bic_r(v209, v42);
											v302 = any(&v301);
											if v302 {
												v306 = bsl_r(v301, add_r(v200, splat(1u32 as u32)), v200);
												(v199, v200) = (v301, v306);
												continue 'l25;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
								v203 = bic_r(v180, v42);
								v204 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v173);
								v205 = any(&v203);
								if v205 {
									v310 = bsl_r(v203, add_r(v171, splat(1u32 as u32)), v171);
									(v170, v171, v172, v173) = (v203, v310, v196, v204);
									continue 'l17;
								} else {
									v176 = v196;
									break 'b24;
								}
							}
						} else {
							v176 = v172;
							break 'b24;
						}
					} else {
						v176 = v172;
						break 'b24;
					}
				}
				(v313, v314) = (v43, splat(0u32 as u32));
				'l26: loop {
					v315 = any(&v313);
					if v315 {
						v318 = clt_r(v314, v39);
						v319 = and_r(v313, v318);
						v320 = any(&v319);
						if v320 {
							v323 = fla((cx.fp as u64).wrapping_add(37376), 104);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v36), &v319, 104);
							v325 = fla((cx.fp as u64).wrapping_add(37412), 104);
							v326 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
							v327 = fla((cx.fp as u64).wrapping_add(37464), 104);
							v328 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
							v334 = add_r(v326, mul_r(add_r(mul_r(add_r(mul_r(v33, v328), v35), splat(6u32 as u32)), v314), splat(64u32 as u32)));
							v335 = lda_u64(v36, v319);
							v337 = add64(v335, cat_w(v334, R([vdupq_n_u32(0); 2])));
							v338 = fla((cx.fp as u64).wrapping_add(18432), 48);
							v339 = cat_w(v314, R([vdupq_n_u32(0); 2]));
							v340 = mul64(v339, splat64(8u64 as u64));
							v342 = lda_u64(add64(v338, v340), v319);
							sta_u64(v337, v319, v342);
							v344 = lda_u64(v36, v319);
							v347 = add64(v344, cat_w(add_r(v334, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v348 = fla((cx.fp as u64).wrapping_add(19968), 48);
							v350 = lda_u64(add64(v348, v340), v319);
							sta_u64(v347, v319, v350);
							v352 = lda_u64(v36, v319);
							v355 = add64(v352, cat_w(add_r(v334, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v356 = fla((cx.fp as u64).wrapping_add(23040), 48);
							v358 = lda_u64(add64(v356, v340), v319);
							sta_u64(v355, v319, v358);
							v360 = lda_u64(v36, v319);
							v363 = add64(v360, cat_w(add_r(v334, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
							v364 = fla((cx.fp as u64).wrapping_add(26112), 48);
							v366 = lda_u64(add64(v364, v340), v319);
							sta_u64(v363, v319, v366);
							v368 = lda_u64(v36, v319);
							v371 = add64(v368, cat_w(add_r(v334, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
							v372 = fla((cx.fp as u64).wrapping_add(24576), 48);
							v374 = lda_u64(add64(v372, v340), v319);
							sta_u64(v371, v319, v374);
							v376 = lda_u64(v36, v319);
							v379 = add64(v376, cat_w(add_r(v334, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
							v380 = fla((cx.fp as u64).wrapping_add(27648), 48);
							v382 = lda_u64(add64(v380, v340), v319);
							sta_u64(v379, v319, v382);
							v384 = lda_u64(v36, v319);
							v387 = add64(v384, cat_w(add_r(v334, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
							v388 = fla((cx.fp as u64).wrapping_add(29184), 24);
							v391 = lda_u32(add64(v388, mul64(v339, splat64(4u64 as u64))), v319);
							v394 = and_r(ceq_r(v314, splat(0u32 as u32)), v176);
							v395 = bic_r(v319, v394);
							sta_u32(v387, v319, orr_r(v391, bsl_r(v395, splat(0u32 as u32), splat(65536u32 as u32))));
							v399 = bic_r(v319, v42);
							v400 = any(&v399);
							if v400 {
								v404 = bsl_r(v399, add_r(v314, splat(1u32 as u32)), v314);
								(v313, v314) = (v399, v404);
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
			}
		}
	} else {
		return ;
	}
}

/// `probe_of`, called.
pub(super) unsafe fn i9c41be5a23e72066(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i64) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
	ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
	v9 = fla((cx.fp as u64).wrapping_add(59904), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v12 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe fn i9c582a1a688988ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
								v142 = ifb76c0ca8293a693(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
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

/// `wv_xval`, called.
pub(super) unsafe fn i9c8f216c0ed5ae16(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = i3b3a09fc7bafe0ea(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 2]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_lang_name`, called.
pub(super) unsafe fn i9cf0d7b4b7a4e42e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `merge_rowsout`'s chunk of every lane.
pub(super) unsafe fn i9d640b2e857431b6(cx: Cx) {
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
	ic545b1fa9cdacd72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_passes_items_inner`, called.
pub(super) unsafe fn i9d8770d4de8b7d5f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = ic2a7188c512b0ea9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `text_unicode`, called.
pub(super) unsafe fn i9d9214b7ca8a6e04(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i563a8c3082c7adc0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i14a767c6d31ff2da(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 2]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 2]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i563a8c3082c7adc0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i14a767c6d31ff2da(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i3e127bd947cb1134(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `phase_parts`, called.
pub(super) unsafe fn i9dbdbd6569b3caa8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u32;
	'b3: {
		v1 = k;
		v12 = fla((cx.fp as u64).wrapping_add(12800), 24);
		v13 = fla((cx.fp as u64).wrapping_add(13568), 24);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			ia06bf9be81d9b53b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
			v21 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			i495df60100717442(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v14, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(13568), &v1, 24);
	v29 = fla((cx.fp as u64).wrapping_add(14336), 48);
	zrob((cx.fp as u64).wrapping_add(14336), &v1, 48);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 24);
	v32 = ia651f28b7645402a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v31);
	{ let i = words2(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(14344), 48);
	v35 = fla((cx.fp as u64).wrapping_add(12804), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(12804)) as *const u8, iota(0), 24);
	v37 = i1e9233bd37033c86(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v36);
	v38 = ld_u32(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 24);
	v39 = i1e9233bd37033c86(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v38);
	{ let i = words2(iota(0)); stj_u64(v1, sub64(v37, v39), |j| (((cx.fp as u64).wrapping_add(14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14352), 48);
	v44 = fla((cx.fp as u64).wrapping_add(12812), 24);
	v45 = ld_u32(((cx.fp as u64).wrapping_add(12812)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v45, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14360), 48);
	v49 = fla((cx.fp as u64).wrapping_add(12816), 24);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v50, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = fla((cx.fp as u64).wrapping_add(14368), 48);
	v54 = fla((cx.fp as u64).wrapping_add(12808), 24);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v55, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(14376), 48);
	v59 = fla((cx.fp as u64).wrapping_add(12820), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(12820)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v60, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v64 = 0u32;
	'l4: loop {
		v66 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v67 = lo::<2, 4>(v66);
		v69 = ((v64 as u64)).wrapping_mul(8u64);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(14336).wrapping_add((v69 as u64))) as *const u8, iota(0), 48);
		v72 = add_r(v67, splat(40u32 as u32));
		v74 = i3068a3214a870a52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v72, a4, v64, v71);
		v75 = any(&v1);
		if v75 {
			v77 = v64.wrapping_add(1u32);
			if v75 {
				if ((v77 < 6u32)) {
					v64 = v77;
					continue 'l4;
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

/// `wv_xprobe`, called.
pub(super) unsafe fn i9e2d2ee1afa77603(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v120: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(v20, v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = (words2(v20)[first(&v69) & 7] as u32);
							v74 = ide57045d07f6fe7f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v73);
							v76 = bsl_r(v69, ceq_r(v74, R([vdupq_n_u32(0); 2])), v67);
							v79 = v76;
							break 'b9;
						} else {
							v79 = v67;
							break 'b9;
						}
					}
					'b14: {
						v80 = v79;
						v81 = and_r(v62, v80);
						v82 = bic_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							'b15: {
								v86 = ceq_r(v21, splat(0u32 as u32));
								v87 = and_r(v82, v86);
								v88 = bic_r(v82, v86);
								v89 = any(&v87);
								if v89 {
									v98 = bsl_r(v87, v66, v22);
									v99 = (words2(v20)[first(&v87) & 7] as u32);
									v100 = i4720ac28812adcf6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v99);
									v101 = bsl_w(v87, v100, v23);
									(v104, v105) = (v98, v101);
									break 'b15;
								} else {
									(v104, v105) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v106 = any(&v88);
								if v106 {
									v108 = bsl_r(v88, v66, v24);
									v109 = (words2(v20)[first(&v88) & 7] as u32);
									v110 = i4720ac28812adcf6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v88, a0, a1, v109);
									v111 = bsl_w(v88, v110, v25);
									(v114, v115) = (v108, v111);
									break 'b20;
								} else {
									(v114, v115) = (v24, v25);
									break 'b20;
								}
							}
							v117 = bsl_r(v82, add_r(v21, splat(1u32 as u32)), v21);
							(v92, v93, v94, v95, v96) = (v117, v104, v105, v114, v115);
							break 'b14;
						} else {
							(v92, v93, v94, v95, v96) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v120 = bsl_r(v62, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v120, v92, v93, v94, v95, v96);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v92, v93, v95, v94, v96);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((cx.fp as u64).wrapping_add(11264), 368);
		v34 = fla((cx.fp as u64).wrapping_add(23040), 368);
		ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla((cx.fp as u64).wrapping_add(64512), 368);
		cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v39 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words2(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `chains_names_items_inner`, called.
pub(super) unsafe fn i9e6c46dfb3291951(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `delta_refer`, called.
pub(super) unsafe fn i9ea3d6a1763f9dd0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v61: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v58 = v21.wrapping_add(1u32);
								v34 = v58;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v61 = v20.wrapping_add(1u32);
					if v35 {
						if ((v61 < a2)) {
							(v20, v21) = (v61, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `by_cols`, called.
pub(super) unsafe fn i9ea89687498ac90a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v52: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = (cx.fp as u64).wrapping_add(96);
				v26 = (((v25 as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v14, splat(v26 as u32));
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = v10.wrapping_add(80u64);
					v36 = add64(splat64(v33 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v37 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v38 = if686491c24154f1d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v40 = if686491c24154f1d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `enc_join`, called.
pub(super) unsafe fn i9eccb06c33400d01(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: i64;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	v4 = k;
	v33 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
	v34 = fla((cx.fp as u64).wrapping_add(13056), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(13064), 88);
	v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(13072), 88);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
	{ let i = words2(iota(0)); stj_u64(v4, v40, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v42 = add64(v34, splat64(40u64 as u64));
	v43 = (cx.fp as u64).wrapping_add(21504);
	(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
	v46 = (cx.fp as u64).wrapping_add(21512);
	(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v48 = (cx.fp as u64).wrapping_add(22016);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v50 = (cx.fp as u64).wrapping_add(15872);
	core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v50 as u64); 8], &v4, 16);
	v53 = add64(v34, splat64(56u64 as u64));
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	(((v46 as u64)) as *mut i64).write_unaligned(v37);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v57 = (cx.fp as u64).wrapping_add(16384);
	core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(13128), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(13136), 88);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(13140), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words2(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = mul_r(v70, splat(128u32 as u32));
				v83 = lda_u32(v65, v69);
				v85 = clt_r(v82, v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(v70, v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, v82);
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v33, cat_w(v95, R([vdupq_n_u32(0); 2]))), v86);
					v108 = lda_u64(add64(v33, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 16);
					v113 = lda_u64(add64(v33, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18440), 16);
					v119 = lda_u64(add64(v33, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18944), 16);
					v125 = lda_u64(add64(v33, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18952), 16);
					v131 = lda_u64(add64(v33, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v33, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v139 = add64(v33, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v33, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19712), 16);
					i209a5ef63f1fec6b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v42, v109);
					v170 = fla((cx.fp as u64).wrapping_add(23040), 16);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19712), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(20224), 16);
					ib7aa8e6ee3102187(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v53, v121);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(20224), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 2]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v185))), R([vdupq_n_u32(0); 2])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v200 = bsl_r(v86, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70, v71) = (v86, v200, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(13080), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v203 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v204 = bsl_w(v79, v203, splat64((0i64 as i64) as u64));
				v207 = v204;
				break 'b11;
			} else {
				v207 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words2(iota(0)); stj_u64(v4, v207, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v209 = fla((cx.fp as u64).wrapping_add(13088), 88);
			v210 = lda_u32(v65, v4);
			v212 = ceq_r(v210, splat(0u32 as u32));
			v213 = bic_r(v4, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
				v217 = lda_u32(v65, v213);
				v219 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v213, a0, a1, sub_r(v217, splat(1u32 as u32)));
				v220 = lda_u32(v65, v213);
				v221 = i2b87ff4839c94f00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v213, v216, v219, v220);
				v222 = bsl_w(v213, v221, splat64((0i64 as i64) as u64));
				v225 = v222;
				break 'b14;
			} else {
				v225 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v4, v225, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v228 = add64(v33, cat_w(a2, R([vdupq_n_u32(0); 2])));
		v229 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
		sta_u64(v228, v4, v229);
		v233 = add64(v33, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v234 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		sta_u64(v233, v4, v234);
		v238 = add64(v33, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v239 = fla((cx.fp as u64).wrapping_add(13096), 88);
		v240 = ld_u64(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64(v238, v4, v240);
		v244 = add64(v33, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v245 = fla((cx.fp as u64).wrapping_add(13104), 88);
		v246 = ld_u64(((cx.fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64(v244, v4, v246);
		v250 = add64(v33, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v251 = fla((cx.fp as u64).wrapping_add(13112), 88);
		v252 = ld_u64(((cx.fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64(v250, v4, v252);
		v256 = add64(v33, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v257 = fla((cx.fp as u64).wrapping_add(13120), 88);
		v258 = ld_u64(((cx.fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64(v256, v4, v258);
		v262 = add64(v33, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
		v263 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
		sta_u64(v262, v4, v263);
		v267 = add64(v33, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
		v268 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
		sta_u32(v267, v4, v268);
		v272 = add64(v33, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
		v273 = ld_u32(((cx.fp as u64).wrapping_add(13140)) as *const u8, iota(0), 88);
		sta_u32(v272, v4, v273);
		v277 = add64(v33, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
		v278 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
		sta_u64(v277, v4, v278);
		v282 = add64(v33, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
		v283 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
		sta_u64(v282, v4, v283);
		v287 = add64(v33, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
		v288 = ld_u64(((cx.fp as u64).wrapping_add(13088)) as *const u8, iota(0), 88);
		sta_u64(v287, v4, v288);
		v292 = add64(v33, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v293 = v74;
		v294 = bic_r(v4, v293);
		sta_u32(v292, v4, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `cache_hash`, called.
pub(super) unsafe fn i9f249a47b5000a1b(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wv_fits`, called.
pub(super) unsafe fn i9fa694fcc31e43b4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2) & 7] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a3)[first(&v2) & 7] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v41 = and_r(v40, splat(255u32 as u32));
			v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v46 = ib7e92f042f8b83fc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v41, a6);
			v48 = ceq_r(v46, R([vdupq_n_u32(0); 2]));
			v49 = and_r(v2, v48);
			v50 = bic_r(v2, v49);
			v51 = any(&v50);
			if v51 {
				(v59, v60, v61, v62) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v63 = any(&v59);
						if v63 {
							v71 = clt_r(v60, v45);
							v72 = and_r(v59, v71);
							v73 = any(&v72);
							if v73 {
								'b14: {
									v79 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v60))));
									v81 = add64(a0, cat_w(v79, R([vdupq_n_u32(0); 2])));
									v82 = lda_u32(v81, v72);
									v84 = ceq_r(v82, splat(3u32 as u32));
									v85 = and_r(v72, v84);
									v86 = any(&v85);
									if v86 {
										v89 = i6b976c3d2817095a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, v60);
										v93 = lda_u32(add64(a0, cat_w(add_r(v79, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v85);
										v96 = i6b976c3d2817095a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v98 = ne64(v89, v96);
										v99 = and_r(v85, v98);
										v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v61);
										v101 = orr_r(v62, v99);
										v102 = bic_r(v85, v101);
										(v105, v106, v107) = (v102, v101, v100);
										break 'b14;
									} else {
										(v105, v106, v107) = (v10, v62, v61);
										break 'b14;
									}
								}
								'b19: {
									v108 = bic_r(v72, v105);
									v109 = bic_r(v108, v106);
									v110 = any(&v109);
									if v110 {
										'b20: {
											v112 = lda_u32(v81, v109);
											v113 = ceq_r(v112, splat(2u32 as u32));
											v115 = orr_r(v113, ceq_r(v112, splat(4u32 as u32)));
											v117 = orr_r(v115, ceq_r(v112, splat(5u32 as u32)));
											v118 = v117;
											v119 = and_r(v109, v118);
											v120 = any(&v119);
											if v120 {
												v128 = i6b976c3d2817095a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, v41, a6, v60);
												v129 = icff3c734d16609c6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, a3, a4, v79);
												v131 = bsl_r(v119, ne64(v128, v129), v117);
												v134 = v131;
												break 'b20;
											} else {
												v134 = v117;
												break 'b20;
											}
										}
										v135 = v134;
										v136 = and_r(v109, v135);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v107);
										v138 = orr_r(v106, v136);
										(v123, v124) = (v138, v137);
										break 'b19;
									} else {
										(v123, v124) = (v106, v107);
										break 'b19;
									}
								}
								v125 = bic_r(v72, v123);
								v126 = any(&v125);
								if v126 {
									v141 = bsl_r(v125, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62) = (v125, v141, v124, v123);
									continue 'l6;
								} else {
									(v65, v66) = (v123, v124);
									break 'b11;
								}
							} else {
								(v65, v66) = (v62, v61);
								break 'b11;
							}
						} else {
							(v65, v66) = (v62, v61);
							break 'b11;
						}
					}
					v67 = bic_r(v50, v65);
					v68 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
					v55 = v68;
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = ide28bc8e45c3f05d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, v30, a4, a5, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `wv_xany`, called.
pub(super) unsafe fn i9fea403a7c86e9a8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = idfda41f6d24d20f1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v56 = fla((cx.fp as u64).wrapping_add(22016), 368);
				i9e2d2ee1afa77603(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla((cx.fp as u64).wrapping_add(69632), 368);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v49, 368);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v49, 368);
				v61 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = if7f4d4cc136aa9a1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}


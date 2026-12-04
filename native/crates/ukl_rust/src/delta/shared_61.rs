//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_ranges_items_inner`, called.
pub(super) unsafe fn i88566f9fa5ae94c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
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
								v150 = if55c3cebd26d98c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `named_blocks_named_blocks_items_inner`, called.
pub(super) unsafe fn i88730ff9b4203597(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_size`, called.
pub(super) unsafe fn i88b04306784da41f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = ie19e363f98a3cd67(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `consolidate_passes_more`, called.
pub(super) unsafe fn i88bb22ebbd9e82a0(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v4, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v4, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, splat(v64 as u32));
			v66 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
			v67 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
			v68 = add64(v66, splat64(12u64 as u64));
			v69 = lda_u32(v68, v4);
			v71 = cge_r(v69, v67);
			v72 = and_r(v4, v71);
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(16u32 as u32), v69);
				sta_u32(v68, v73, v76);
				v78 = add64(v66, splat64(16u64 as u64));
				v79 = lda_u32(v78, v73);
				sta_u32(v78, v73, eor_r(v79, splat(1u32 as u32)));
				v83 = bsl_r(v73, clt_r(v76, v67), splat(if false { u32::MAX } else { 0 }));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = i971df32cd0bc6b69(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_xpasses_items_n`, called.
pub(super) unsafe fn i88dbc090ae4a7787(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25600, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v77 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32512, 216);
				if v67 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v88 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `wv_px_code`, called.
pub(super) unsafe fn i88f8c0cb75cb61a4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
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
		v20 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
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
							v57 = i19a9770fe090169d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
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
											v90 = i876484710c5a5a4c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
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

/// `merge_segments_inner`, called.
pub(super) unsafe fn i88fb230625084e27(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55808);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 216);
					v123 = fla(cx.fp as u64 + 26880, 216);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v124, v125, false);
					v127 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v119, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v119, 216);
					v130 = fla(cx.fp as u64 + 33792, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20180, 216);
					v135 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v136 = fla(cx.fp as u64 + 35840, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v153);
				iaa5694c8e51a5874(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9000bc071eadfcd3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe fn i891f14eefd8cbf5b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v11: R<2>;
	let mut v21: i64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i32;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0i64;
		v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = and_r(a1, splat(255u32 as u32));
		v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v35 = v27.wrapping_add(324u64);
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v43 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i13d4ca10833bde3c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v25, v43, v32);
		v45 = add_r(v44, splat(4u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v45), 1);
		v49 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v31, v48);
		v50 = add_r(v44, splat(12u32 as u32));
		v52 = add64(splat64(v25 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
		v53 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v50), 1);
		v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v58 = and_r(v1, v57);
		v59 = bic_r(v1, v57);
		v60 = any(&v58);
		if v60 {
			v63 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v58, v31, a0.wrapping_add(208u64), v49);
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = bsl_r(v59, splat(4294967295u32 as u32), v66);
		v69 = cne_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v1, v69);
		v71 = any(&v70);
		if v71 {
			v73 = a0.wrapping_add(208u64);
			v74 = fla(cx.fp as u64 + 17920, 48);
			cpy(at((cx.fp as u64 + 17920), iota(0), 48), [(v73 as u64); 8], &v70, 48);
			v76 = ld_u64(((cx.fp as u64 + 17920)) as *const u8, iota(0), 48);
			v77 = fla(cx.fp as u64 + 17944, 48);
			v78 = ld_u32(((cx.fp as u64 + 17944)) as *const u8, iota(0), 48);
			v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v70);
			v84 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v70, a0, v83);
			v85 = add_r(splat(4u32 as u32), v32);
			v86 = (((v35 as u64)) as *const u32).read_unaligned();
			v90 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v86.wrapping_mul(v29) as u32), v85)));
			v93 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v70, v90), 1);
			v94 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v70, v84, v93, v34);
			(v97, v98) = (v70, v94);
			break 'b6;
		} else {
			(v97, v98) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v99 = bic_r(v1, v97);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = (((v35 as u64)) as *const u32).read_unaligned();
				v109 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v29).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = (v109 as i32);
				v111 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v99, v50), 1);
				v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v115 = v114;
				v116 = and_r(v99, v115);
				v117 = any(&v116);
				if v117 {
					v122 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v116, v50), 1);
					v126 = bsl_r(v116, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v122.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v114);
					v129 = v126;
					break 'b12;
				} else {
					v129 = v114;
					break 'b12;
				}
			}
			'b15: {
				v130 = v129;
				v131 = and_r(v99, v130);
				v133 = bsl_r(v131, splat(v110.wrapping_neg() as u32), splat(v110 as u32));
				v134 = add_r(splat(4u32 as u32), v32);
				v135 = (((v35 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v135.wrapping_mul(v29) as u32), v134)));
				v142 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v99, v139), 1);
				v143 = a0.wrapping_add(208u64);
				v144 = id930446662487097(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v99, v31, v143, v49);
				v146 = cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v149 = and_r(v146, cne_r(v144, splat(4294967295u32 as u32)));
				v150 = and_r(v99, v149);
				v151 = any(&v150);
				if v151 {
					v153 = ica25cc158bf2c36b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v150, a0, v143, v144, v142, v34);
					v154 = bsl_w(v150, v153, v98);
					v155 = orr_r(v97, v150);
					(v158, v159) = (v155, v154);
					break 'b15;
				} else {
					(v158, v159) = (v97, v98);
					break 'b15;
				}
			}
			v160 = bic_r(v99, v158);
			v161 = any(&v160);
			if v161 {
				v163 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v160, v50), 1);
				v166 = i3f251f07eb1a85c9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v160, a0, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v133);
				v167 = iae27eab62c49c334(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v160, a0, v31, v49, v166, v142, v34);
				v168 = bsl_w(v160, v167, v159);
				v120 = v168;
				break 'b11;
			} else {
				v120 = v159;
				break 'b11;
			}
		} else {
			v120 = v98;
			break 'b11;
		}
	}
	return v120;
}

/// `wv_xv`, called.
pub(super) unsafe fn i893bb4f6dd994ae0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v23 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v28 = lda_u32(add64(v25, cat_w(v23, R([vdupq_n_u32(0); 2]))), v0);
				v30 = ceq_r(v28, splat(1u32 as u32));
				v31 = and_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v31);
					v41 = lda_u32(add64(a0, splat64(264u64 as u64)), v31);
					v43 = lda_u32(add64(a0, splat64(268u64 as u64)), v31);
					v45 = lda_u32(add64(a0, splat64(272u64 as u64)), v31);
					v46 = ia3f384a46647a28d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, a2);
					v47 = id4c26f86e95fced7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, v39, v41, v43, v45, v46);
					(v50, v51) = (v31, v47);
					break 'b6;
				} else {
					(v50, v51) = (v4, splat64(v13 as u64));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				v55 = i7b2a7756b65fad08(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, v23);
				v56 = bsl_w(v52, v55, v51);
				v36 = v56;
				break 'b5;
			} else {
				v36 = v51;
				break 'b5;
			}
		} else {
			v34 = i48624104ce598780(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i894bb5cd708ff0bc(cx: Cx) {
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
	i479ea19bdfab49a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `part_at`, called.
pub(super) unsafe fn i894d67b08ff66216(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `plan_lines_list_inner`, called.
pub(super) unsafe fn i8961b3d3ea47dfaa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v80: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v142: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	v10 = k;
	v51 = (l64(a3)[first(&v10)] as u64);
	v53 = eq64(a3, splat64(v51 as u64));
	v54 = bic_r(v10, v53);
	v55 = any(&v54);
	if v55 {
		v57 = (cx.fp as u64 + 7936);
		v58 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v60 = (cx.fp as u64 + 38912);
		{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
		v63 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v10, v65);
		v67 = bic_r(v10, v66);
		v68 = any(&v67);
		if v68 {
			'b7: {
				v72 = (words2(v63)[first(&v67)] as u32);
				v73 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v67, a5, a3, v72);
				v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v67);
				v80 = bsl_w(v67, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v63, v75), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = mul64(cat_w(mul_r(v63, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v88 = bsl_w(v67, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v67, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v67);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v67);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v67, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v67, v119);
			v121 = orr_r(v66, v120);
			v122 = bic_r(v67, v121);
			v123 = any(&v122);
			if v123 {
				v126 = lda_u32(add64(v80, splat64(44u64 as u64)), v122);
				v127 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v122, v57, v126);
				v129 = lda_u32(add64(v80, splat64(52u64 as u64)), v122);
				v130 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v122, v57, v129);
				v132 = lda_u32(add64(v127, splat64(452u64 as u64)), v122);
				v134 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v132));
				(v137, v138, v139) = (v122, splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v140 = any(&v137);
						if v140 {
							v151 = clt_r(v138, v132);
							v152 = and_r(v137, v151);
							v153 = any(&v152);
							if v153 {
								'b18: {
									v161 = lda_u32(add64(v130, cat_w(add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v138)), splat(416u32 as u32)), R([vdupq_n_u32(0); 2]))), v152);
									v163 = cne_r(v161, splat(0u32 as u32));
									v164 = and_r(v152, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(add64(v130, cat_w(add_r(v134, mul_r(splat(4u32 as u32), v139)), R([vdupq_n_u32(0); 2]))), v164, v138);
										v174 = bsl_r(v164, add_r(v139, splat(1u32 as u32)), v139);
										v177 = v174;
										break 'b18;
									} else {
										v177 = v139;
										break 'b18;
									}
								}
								v178 = bic_r(v152, v121);
								v179 = any(&v178);
								if v179 {
									v182 = bsl_r(v178, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138, v139) = (v178, v182, v177);
									continue 'l10;
								} else {
									v142 = v177;
									break 'b15;
								}
							} else {
								v142 = v139;
								break 'b15;
							}
						} else {
							v142 = v139;
							break 'b15;
						}
					}
					sta_u32(add64(v130, splat64(320u64 as u64)), v122, v142);
					sta_u32(add64(v130, splat64(324u64 as u64)), v122, splat(0u32 as u32));
					sta_u32(add64(v130, splat64(328u64 as u64)), v122, v132);
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i89e76de66857f0da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v51, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
pub(super) unsafe fn i89bd5517373f3704(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) {
	let mut v6: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v126: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	v6 = k;
	v19 = (l64(a0)[first(&v6)] as u64);
	v21 = eq64(a0, splat64(v19 as u64));
	v22 = bic_r(v6, v21);
	v23 = any(&v22);
	if v23 {
		v26 = cne_r(a3, splat(0u32 as u32));
		v27 = and_r(v6, v26);
		v28 = bic_r(v6, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v34 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				if v35 {
					v39 = lda_u32(add64(a0, splat64(8u64 as u64)), v28);
					v40 = add_r(splat(8u32 as u32), v39);
					{ let i = words2(v40); stj_u32(v28, splat(1u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					(v51, v52) = (v28, splat(0u32 as u32));
					break 'b7;
				} else {
					v46 = a2.wrapping_add(8u64);
					v47 = (((v46 as u64)) as *const u32).read_unaligned();
					(((v46 as u64)) as *mut u32).write_unaligned(v47.wrapping_add(1u32));
					(v51, v52) = (v28, splat(0u32 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				v53 = any(&v51);
				if v53 {
					v55 = lda_u32(a0, v51);
					v57 = clt_r(v52, v55);
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						'b14: {
							v65 = mul_r(v52, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v68 = add64(splat64(a1 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							if v35 {
								{ let i = words2(v65); stj_u32(v58, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v75, v76) = (v58, splat(0u32 as u32));
								break 'b14;
							} else {
								(v75, v76) = (v58, splat(0u32 as u32));
								break 'b14;
							}
						}
						'l14: loop {
							'b19: {
								v77 = any(&v75);
								if v77 {
									v82 = add64(a0, splat64(4u64 as u64));
									v83 = lda_u32(v82, v75);
									v85 = clt_r(v76, v83);
									v86 = and_r(v75, v85);
									v87 = any(&v86);
									if v87 {
										'b24: {
											v91 = lda_u32(add64(a0, splat64(12u64 as u64)), v86);
											v92 = lda_u32(v82, v86);
											v95 = add_r(add_r(v91, mul_r(v52, v92)), v76);
											v99 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v86, v95), 4);
											v101 = cne_r(v99, splat(4294967295u32 as u32));
											v102 = and_r(v86, v101);
											v103 = any(&v102);
											if v103 {
												v109 = add64(v68, mul64(cat_w(add_r(splat(60u32 as u32), v76), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v110 = add_r(splat(72u32 as u32), v99);
												v114 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v102, v110), 4);
												sta_u32(v109, v102, v114);
												break 'b24;
											} else {
												break 'b24;
											}
										}
										v118 = bic_r(v86, v27);
										v119 = any(&v118);
										if v119 {
											v122 = bsl_r(v118, add_r(v76, splat(1u32 as u32)), v76);
											(v75, v76) = (v118, v122);
											continue 'l14;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
							v79 = bic_r(v58, v27);
							v80 = any(&v79);
							if v80 {
								v126 = bsl_r(v79, add_r(v52, splat(1u32 as u32)), v52);
								(v51, v52) = (v79, v126);
								continue 'l7;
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
		} else {
			return ;
		}
	} else {
		i0586aa4f98b03d5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v19, a1, a2, a3);
		return ;
	}
}

/// `plan_lines_list_inner`, called.
pub(super) unsafe fn i89e76de66857f0da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v126: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 38912);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words2(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn i89f6d1db711224bf(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v21: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v132: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v130: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v161: bool;
	let mut v193: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v205: R<4>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v265: R<4>;
	let mut v244: bool;
	let mut v256: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<4>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v285: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v335: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v347: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v370: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v435: R<4>;
	let mut v438: R<4>;
	let mut v360: R<4>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v439: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v534: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<4>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v549: R<4>;
	let mut v550: R<2>;
	let mut v553: R<4>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v563: R<4>;
	let mut v566: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	'b5: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v21 = R([vdupq_n_u32(0); 2]);
		v35 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v39), 1);
		v43 = cat_w(v42, R([vdupq_n_u32(0); 2]));
		v44 = add_r(a1, splat(24u32 as u32));
		v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v44), 1);
		v51 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v42, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v55 = cne_r(and_r(ge64(v43, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v56 = bic_r(v8, v55);
		v57 = bsl_w(v56, v51, splat64(18446744073709551615u64 as u64));
		v61 = cne_r(and_r(ceq_r(v38, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v62 = and_r(v8, v61);
		v63 = bic_r(v8, v61);
		v64 = bsl_w(v62, v47, splat64(0u64 as u64));
		v65 = any(&v63);
		if v65 {
			'b6: {
				v67 = add_r(a1, splat(48u32 as u32));
				v70 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v67), 1);
				v72 = v70;
				v73 = (18446744073709551608u64 as u32);
				v74 = and_r(v67, splat(v73 as u32));
				v77 = bsl_r(v63, add_r(v74, mul_r(v72, splat(8u32 as u32))), splat(0u32 as u32));
				v81 = cne_r(and_r(ceq_r(v38, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v82 = and_r(v63, v81);
				v83 = bic_r(v63, v81);
				v84 = any(&v82);
				if v84 {
					v89 = mul64(v35, v43);
					v91 = lo::<2, 4>(shr64(v89, (6u64 as u32) % 64));
					v93 = and_r((lo::<2, 4>(v89)), splat(63u32 as u32));
					v95 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v98 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v95), 1);
					v99 = add_r(v95, splat(8u32 as u32));
					v102 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
					v105 = shrv64(v98, and_r(lo::<2, 4>(cat_w(and_r(v93, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v106 = shl64(v102, (1u64 as u32) % 64);
					v114 = bsl_w(v82, add64(v47, and_r(orr_r(v105, shlv64(v106, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v93), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
					v117 = v114;
					break 'b6;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v118 = any(&v83);
				if v118 {
					'b14: {
						v123 = cne_r(and_r(ceq_r(v38, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v124 = and_r(v83, v123);
						v125 = bic_r(v83, v123);
						v126 = any(&v124);
						if v126 {
							'b15: {
								v132 = add_r(a1, splat(32u32 as u32));
								v135 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v132), 1);
								v136 = add_r(a1, splat(40u32 as u32));
								v139 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v136), 1);
								v140 = bsl_w(v124, v139, splat64(0u64 as u64));
								v143 = sar64(v135, ((16i64 as i64) as u32) % 64);
								v144 = and_r(v135, splat64(65535u64 as u64));
								v145 = mul64(v35, v143);
								v149 = bsl_w(v124, add64(v145, shr64(mul64(v35, v144), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v151 = and_r(eq64(v43, splat64(0u64 as u64)), splat(1));
								v153 = bsl_w(v124, mul64(v35, v43), splat64(0u64 as u64));
								v155 = cne_r(v151, splat((0i64 as i32) as u32));
								v156 = bic_r(v124, v155);
								v157 = any(&v156);
								if v157 {
									v164 = lo::<2, 4>(shr64(v153, (6u64 as u32) % 64));
									v166 = and_r((lo::<2, 4>(v153)), splat(63u32 as u32));
									v168 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v171 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v168), 1);
									v172 = add_r(v168, splat(8u32 as u32));
									v175 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v172), 1);
									v178 = shrv64(v171, and_r(lo::<2, 4>(cat_w(and_r(v166, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v179 = shl64(v175, (1u64 as u32) % 64);
									v186 = bsl_w(v156, and_r(orr_r(v178, shlv64(v179, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v166), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57), splat64(0u64 as u64));
									v189 = v186;
									break 'b15;
								} else {
									v189 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v193 = bsl_w(v124, add64(add64(add64(v47, v149), v140), v189), splat64(0u64 as u64));
							v160 = v193;
							break 'b14;
						} else {
							v160 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v161 = any(&v125);
						if v161 {
							'b23: {
								v198 = cne_r(and_r(ceq_r(v38, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v199 = and_r(v125, v198);
								v200 = bic_r(v125, v198);
								v201 = any(&v199);
								if v201 {
									'b25: {
										v207 = add_r(a1, splat(12u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v207), 1);
										v212 = bsl_w(v199, cat_w(v210, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v217 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v212)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v221 = cne_r(and_r(ge64(v212, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v222 = bic_r(v199, v221);
										v224 = bsl_w(v199, bsl_w(v222, v217, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v225 = add_r(a1, splat(16u32 as u32));
										v228 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v225), 1);
										v229 = cat_w(v228, R([vdupq_n_u32(0); 2]));
										v230 = add_r(a1, splat(56u32 as u32));
										v233 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v230), 1);
										v235 = v233;
										v236 = and_r(v230, splat(v73 as u32));
										v239 = bsl_r(v199, add_r(v236, mul_r(v235, splat(8u32 as u32))), splat(0u32 as u32));
										v240 = bsl_w(v199, v229, splat64(0u64 as u64));
										if v201 {
											(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v199, v240, splat64(0u64 as u64), splat64(0u64 as u64), splat(v13 as u32), splat64(v14 as u64), splat64(v14 as u64), splat64(0u64 as u64), v21);
											'l24: loop {
												'b35: {
													v256 = bsl_w(v246, sub64(v247, v248), v249);
													v260 = cne_r(and_r(lt64(splat64(1u64 as u64), v256), splat(1)), splat((0i64 as i32) as u32));
													v261 = and_r(v246, v260);
													v262 = bic_r(v246, v260);
													v263 = any(&v261);
													if v263 {
														v270 = add64(v248, shr64(v256, (1u64 as u32) % 64));
														v271 = mul64(v270, v212);
														v273 = lo::<2, 4>(shr64(v271, (6u64 as u32) % 64));
														v275 = and_r((lo::<2, 4>(v271)), splat(63u32 as u32));
														v277 = bsl_r(v261, R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v250);
														v278 = add_r(v239, v277);
														v281 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v278), 1);
														v282 = add_r(v278, splat(8u32 as u32));
														v285 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v282), 1);
														v288 = shrv64(v281, and_r(lo::<2, 4>(cat_w(and_r(v275, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v289 = shl64(v285, (1u64 as u32) % 64);
														v299 = cne_r(and_r(ge64(v35, and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v275), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v224)), splat(1)), splat((0i64 as i32) as u32));
														v300 = and_r(v261, v299);
														v301 = bic_r(v261, v299);
														v303 = bsl_w(v301, v248, bsl_w(v300, v270, v251));
														v305 = bsl_w(v301, v270, bsl_w(v300, v247, v252));
														v306 = bsl_w(v261, v303, v248);
														v307 = bsl_w(v261, v305, v247);
														(v310, v311, v312, v313, v314) = (v306, v307, v277, v303, v305);
														break 'b35;
													} else {
														(v310, v311, v312, v313, v314) = (v248, v247, v250, v251, v252);
														break 'b35;
													}
												}
												v315 = bsl_w(v262, v310, v253);
												v316 = orr_r(v254, v262);
												v317 = bic_r(v246, v316);
												v318 = any(&v317);
												if v318 {
													(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v317, v311, v310, v256, v312, v313, v314, v315, v316);
													continue 'l24;
												} else {
													v265 = v315;
													break 'b25;
												}
											}
										} else {
											v265 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v201 {
										v322 = mul64(v265, v43);
										v324 = lo::<2, 4>(shr64(v322, (6u64 as u32) % 64));
										v326 = and_r((lo::<2, 4>(v322)), splat(63u32 as u32));
										v328 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v331 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v328), 1);
										v332 = add_r(v328, splat(8u32 as u32));
										v335 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v332), 1);
										v338 = shrv64(v331, and_r(lo::<2, 4>(cat_w(and_r(v326, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v339 = shl64(v335, (1u64 as u32) % 64);
										v347 = bsl_w(v199, add64(v47, and_r(orr_r(v338, shlv64(v339, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v326), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
										v243 = v347;
										break 'b23;
									} else {
										v243 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v243 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v244 = any(&v200);
								if v244 {
									'b36: {
										v353 = cne_r(and_r(ceq_r(v38, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v354 = and_r(v200, v353);
										v355 = bic_r(v200, v353);
										v356 = any(&v354);
										if v356 {
											v362 = add_r(a1, splat(12u32 as u32));
											v365 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v362), 1);
											v366 = cat_w(v365, R([vdupq_n_u32(0); 2]));
											v370 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v365, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v374 = cne_r(and_r(ge64(v366, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v375 = bic_r(v354, v374);
											v376 = bsl_w(v375, v370, splat64(18446744073709551615u64 as u64));
											v377 = mul64(v35, v366);
											v379 = lo::<2, 4>(shr64(v377, (6u64 as u32) % 64));
											v381 = and_r((lo::<2, 4>(v377)), splat(63u32 as u32));
											v383 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v379.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v386 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v383), 1);
											v387 = add_r(v383, splat(8u32 as u32));
											v390 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v387), 1);
											v393 = shrv64(v386, and_r(lo::<2, 4>(cat_w(and_r(v381, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v394 = shl64(v390, (1u64 as u32) % 64);
											v400 = and_r(orr_r(v393, shlv64(v394, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v381), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v376);
											v401 = add_r(a1, splat(56u32 as u32));
											v404 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v401), 1);
											v406 = v404;
											v407 = and_r(v401, splat(v73 as u32));
											v409 = add_r(v407, mul_r(v406, splat(8u32 as u32)));
											v410 = mul64(v400, v43);
											v412 = lo::<2, 4>(shr64(v410, (6u64 as u32) % 64));
											v414 = and_r((lo::<2, 4>(v410)), splat(63u32 as u32));
											v416 = add_r(v409, R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v419 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v416), 1);
											v420 = add_r(v416, splat(8u32 as u32));
											v423 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v420), 1);
											v426 = shrv64(v419, and_r(lo::<2, 4>(cat_w(and_r(v414, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v427 = shl64(v423, (1u64 as u32) % 64);
											v435 = bsl_w(v354, add64(v47, and_r(orr_r(v426, shlv64(v427, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v414), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
											v438 = v435;
											break 'b36;
										} else {
											v438 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v439 = any(&v355);
										if v439 {
											v441 = add_r(a1, splat(12u32 as u32));
											v444 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v441), 1);
											v445 = cat_w(v444, R([vdupq_n_u32(0); 2]));
											v449 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v444, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v453 = cne_r(and_r(ge64(v445, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v454 = bic_r(v355, v453);
											v455 = bsl_w(v454, v449, splat64(18446744073709551615u64 as u64));
											v456 = add_r(a1, splat(16u32 as u32));
											v459 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v456), 1);
											v460 = cat_w(v459, R([vdupq_n_u32(0); 2]));
											v461 = add_r(a1, splat(56u32 as u32));
											v464 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v461), 1);
											v466 = v464;
											v467 = and_r(v461, splat(v73 as u32));
											v469 = add_r(v467, mul_r(v466, splat(8u32 as u32)));
											v474 = shl64(add64(shr64(add64(mul64(v460, v43), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v475 = shr64(v35, (7u64 as u32) % 64);
											v476 = mul64(v475, v43);
											v478 = lo::<2, 4>(shr64(v476, (6u64 as u32) % 64));
											v480 = and_r((lo::<2, 4>(v476)), splat(63u32 as u32));
											v482 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v478.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v485 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v482), 1);
											v486 = add_r(v482, splat(8u32 as u32));
											v489 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v486), 1);
											v492 = shrv64(v485, and_r(lo::<2, 4>(cat_w(and_r(v480, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v493 = shl64(v489, (1u64 as u32) % 64);
											v499 = and_r(orr_r(v492, shlv64(v493, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v480), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57);
											v501 = add64(v474, mul64(v475, v445));
											v503 = lo::<2, 4>(shr64(v501, (6u64 as u32) % 64));
											v505 = and_r((lo::<2, 4>(v501)), splat(63u32 as u32));
											v507 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v503.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v510 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v507), 1);
											v511 = add_r(v507, splat(8u32 as u32));
											v514 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v511), 1);
											v517 = shrv64(v510, and_r(lo::<2, 4>(cat_w(and_r(v505, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v518 = shl64(v514, (1u64 as u32) % 64);
											v524 = and_r(orr_r(v517, shlv64(v518, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v505), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v455);
											v525 = and_r(v524, splat64(127u64 as u64));
											v526 = shr64(v524, (7u64 as u32) % 64);
											v529 = add64(v526, mul64(and_r(v35, splat64(127u64 as u64)), v525));
											v534 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v525)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v538 = cne_r(and_r(ge64(v525, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v539 = bic_r(v355, v538);
											v540 = bsl_w(v539, v534, splat64(18446744073709551615u64 as u64));
											v542 = lo::<2, 4>(shr64(v529, (6u64 as u32) % 64));
											v544 = and_r((lo::<2, 4>(v529)), splat(63u32 as u32));
											v546 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v542.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v549 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v546), 1);
											v550 = add_r(v546, splat(8u32 as u32));
											v553 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v550), 1);
											v556 = shrv64(v549, and_r(lo::<2, 4>(cat_w(and_r(v544, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v557 = shl64(v553, (1u64 as u32) % 64);
											v563 = and_r(orr_r(v556, shlv64(v557, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v544), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v540);
											v566 = bsl_w(v355, add64(add64(v47, v499), v563), v438);
											v569 = v566;
											break 'b41;
										} else {
											v569 = v438;
											break 'b41;
										}
									}
									v570 = bsl_w(v200, v569, v243);
									v359 = v570;
									break 'b34;
								} else {
									v359 = v243;
									break 'b34;
								}
							}
							v360 = bsl_w(v125, v359, v160);
							v204 = v360;
							break 'b20;
						} else {
							v204 = v160;
							break 'b20;
						}
					}
					v205 = bsl_w(v83, v204, v117);
					v129 = v205;
					break 'b11;
				} else {
					v129 = v117;
					break 'b11;
				}
			}
			v130 = bsl_w(v63, v129, v64);
			v87 = v130;
			break 'b5;
		} else {
			v87 = v64;
			break 'b5;
		}
	}
	return v87;
}

/// `merge_encwords`'s chunk of every lane.
pub(super) unsafe fn i8a180ec91a4c89b5(cx: Cx) {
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
	i77a4679368ee56c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_proposed`, called.
pub(super) unsafe fn i8a186a0d6c1fc995(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v174: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v259: R<4>;
	let mut v263: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a3)[first(&v2)] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v2);
				v36 = add64(a0, splat64(176u64 as u64));
				v37 = lda_u64(v36, v2);
				v41 = lda_u32(add64(v37, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v42 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v35, v41);
				v43 = lda_u64(v36, v2);
				v47 = lda_u32(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v49 = and_r(R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v50 = fla(cx.fp as u64 + 10752, 280);
				v51 = lda_u64(v36, v2);
				v52 = lda_u64(v34, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u32(v55, v2);
				v57 = add64(a0, splat64(208u64 as u64));
				v58 = lda_u64(v36, v2);
				v60 = cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v62 = lda_u32(add64(v58, v60), v2);
				v63 = fla(cx.fp as u64 + 19712, 280);
				v64 = (l64(v51)[first(&v2)] as u64);
				v66 = eq64(v51, splat64(v64 as u64));
				v67 = bic_r(v2, v66);
				v68 = orr_r(v26, v67);
				v69 = (l64(v52)[first(&v2)] as u64);
				v71 = eq64(v52, splat64(v69 as u64));
				v72 = bic_r(v2, v71);
				v73 = orr_r(v68, v72);
				v74 = (l64(v54)[first(&v2)] as u64);
				v76 = eq64(v54, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = orr_r(v73, v77);
				v79 = (l64(v57)[first(&v2)] as u64);
				v81 = eq64(v57, splat64(v79 as u64));
				v82 = bic_r(v2, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					ied80495d42b27efc(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, a0, v51, v52, v54, v56, v57, v62, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v91 = fla(cx.fp as u64 + 81920, 280);
					cpy(at((cx.fp as u64 + 19712), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v2, 280);
					break 'b6;
				} else {
					ia1acd384e6efd766(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v23, v64, v69, v74, v56, v79, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v95 = fla(cx.fp as u64 + 81920, 280);
					cpy(at((cx.fp as u64 + 19712), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v2, 280);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 10752), iota(0), 280), at((cx.fp as u64 + 19712), iota(0), 280), &v2, 280);
			v99 = lda_u64(v53, v2);
			v100 = lda_u64(v53, v2);
			v101 = lda_u32(v55, v2);
			v103 = lda_u32(add64(v100, splat64(324u64 as u64)), v2);
			v110 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v103, v101), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v112 = ie953ac538a852a99(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v50, v42, v49, v110);
			v114 = ceq_r(v112, splat(4294967295u32 as u32));
			v115 = and_r(v2, v114);
			v116 = bic_r(v2, v115);
			v117 = any(&v116);
			if v117 {
				v119 = ceq_r(v49, splat(4u32 as u32));
				v120 = lda_u64(v34, v116);
				v127 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v116);
				v130 = and_r(v119, ceq_r(v127, splat(4294967295u32 as u32)));
				v131 = and_r(v116, v130);
				v132 = orr_r(v115, v131);
				v133 = bic_r(v116, v132);
				v134 = any(&v133);
				if v134 {
					'b13: {
						v137 = v119;
						v138 = and_r(v133, v137);
						v139 = bic_r(v133, v137);
						v140 = any(&v138);
						if v140 {
							v143 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v138, a0, v127);
							v146 = v143;
							break 'b13;
						} else {
							v146 = splat(v11 as u32);
							break 'b13;
						}
					}
					'b16: {
						v147 = bsl_r(v139, splat(0u32 as u32), v146);
						v148 = fla(cx.fp as u64 + 29696, 368);
						v149 = fla(cx.fp as u64 + 41472, 368);
						v150 = (l64(v50)[first(&v133)] as u64);
						v152 = eq64(v50, splat64(v150 as u64));
						v153 = bic_r(v133, v152);
						v154 = any(&v153);
						if v154 {
							ifeaabd2696311032(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v133, v50, a2, v42, v112);
							v157 = fla(cx.fp as u64 + 97792, 368);
							cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v133, 368);
							break 'b16;
						} else {
							if591bf01b5c3752d(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v133, v150, a2, v42, v112);
							v161 = fla(cx.fp as u64 + 97792, 368);
							cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v133, 368);
							break 'b16;
						}
					}
					cpy(at((cx.fp as u64 + 29696), iota(0), 368), at((cx.fp as u64 + 41472), iota(0), 368), &v133, 368);
					v165 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v133, v148);
					(v167, v168, v169, v170) = (v133, v165, splat(v11 as u32), splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v171 = any(&v167);
							if v171 {
								v177 = cne_r(v168, splat(4294967295u32 as u32));
								v178 = and_r(v167, v177);
								v179 = any(&v178);
								if v179 {
									'b27: {
										v182 = and_r(v178, v137);
										v183 = any(&v182);
										if v183 {
											'b28: {
												v186 = cge_r(v168, v147);
												v187 = v186;
												v188 = bic_r(v182, v187);
												v189 = any(&v188);
												if v189 {
													v199 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v188, a0, v127, v168);
													v201 = bsl_r(v188, ceq_r(v199, R([vdupq_n_u32(0); 2])), v186);
													v204 = v201;
													break 'b28;
												} else {
													v204 = v186;
													break 'b28;
												}
											}
											v205 = bsl_r(v182, v204, v119);
											v192 = v205;
											break 'b27;
										} else {
											v192 = v119;
											break 'b27;
										}
									}
									'b33: {
										v193 = v192;
										v194 = and_r(v178, v193);
										v195 = bic_r(v178, v194);
										v196 = bic_r(v195, v132);
										v197 = any(&v196);
										if v197 {
											v207 = i7e0963757f7050f1(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v196, v50, a2, v42, v112, v168);
											v209 = ceq_r(v207, R([vdupq_n_u32(0); 2]));
											v210 = and_r(v196, v209);
											v211 = orr_r(v194, v210);
											v212 = bic_r(v196, v211);
											v213 = bic_r(v212, v132);
											v214 = any(&v213);
											if v214 {
												'b38: {
													v222 = lda_u64(v36, v213);
													v223 = lda_u64(v34, v213);
													v224 = lda_u64(v53, v213);
													v225 = lda_u32(v55, v213);
													v226 = lda_u64(v36, v213);
													v228 = lda_u32(add64(v226, v60), v213);
													v229 = bsl_r(v213, v228, v169);
													v230 = fla(cx.fp as u64 + 53504, 280);
													v231 = (l64(a0)[first(&v213)] as u64);
													v233 = eq64(a0, splat64(v231 as u64));
													v234 = bic_r(v213, v233);
													v235 = (l64(v222)[first(&v213)] as u64);
													v237 = eq64(v222, splat64(v235 as u64));
													v238 = bic_r(v213, v237);
													v239 = orr_r(v234, v238);
													v240 = (l64(v223)[first(&v213)] as u64);
													v242 = eq64(v223, splat64(v240 as u64));
													v243 = bic_r(v213, v242);
													v244 = orr_r(v239, v243);
													v245 = (l64(v224)[first(&v213)] as u64);
													v247 = eq64(v224, splat64(v245 as u64));
													v248 = bic_r(v213, v247);
													v249 = orr_r(v244, v248);
													v250 = (l64(v57)[first(&v213)] as u64);
													v252 = eq64(v57, splat64(v250 as u64));
													v253 = bic_r(v213, v252);
													v254 = orr_r(v249, v253);
													v255 = any(&v254);
													if v255 {
														ied80495d42b27efc(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v213, a0, v222, v223, v224, v225, v57, splat(4294967295u32 as u32), a2, v42, v112, v168, v229);
														v259 = fla(cx.fp as u64 + 81920, 280);
														cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v213, 280);
														break 'b38;
													} else {
														i104181feaf942e80(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v213, v231, v235, v240, v245, v225, v250, 4294967295u32, a2, v42, v112, v168, v229);
														v263 = fla(cx.fp as u64 + 81920, 280);
														cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v213, 280);
														break 'b38;
													}
												}
												v267 = iea0d9792a67c2df7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v213, v230, a1, false, a3, add_r(a4, v170));
												v269 = bsl_r(v213, add_r(v170, v267), v170);
												(v217, v218) = (v229, v269);
												break 'b33;
											} else {
												(v217, v218) = (v169, v170);
												break 'b33;
											}
										} else {
											(v217, v218) = (v169, v170);
											break 'b33;
										}
									}
									v219 = bic_r(v178, v132);
									v220 = any(&v219);
									if v220 {
										v271 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v219, v148);
										v272 = bsl_r(v219, v271, v168);
										(v167, v168, v169, v170) = (v219, v272, v217, v218);
										continue 'l17;
									} else {
										v173 = v218;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
						v174 = bsl_r(v133, v173, splat(0u32 as u32));
						v88 = v174;
						break 'b5;
					}
				} else {
					v88 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v88 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v86 = i20ca76dced9e1c10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1, a2, v27, a4);
			v88 = v86;
			break 'b5;
		}
	}
	return v88;
}

/// `wave_semi_write_items`'s chunk of every lane.
pub(super) unsafe fn i8a56fb08d94a835c(cx: Cx) {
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
	ie0dc9505ebfd17e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_unicode`, called.
pub(super) unsafe fn i8a7ee71bfb84b8a9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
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
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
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
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = if5d5023b332e41d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i56949a1cfa04f097(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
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
								v160 = if5d5023b332e41d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i56949a1cfa04f097(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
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
			v49 = iae23d0ef2ee058ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}


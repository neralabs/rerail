//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_sketch_items_inner`, called.
pub(super) unsafe fn i0e8e091274087113(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i6d5579e735116e7a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `consolidate_encruns_items_inner`, called.
pub(super) unsafe fn i0eb0c6d6d0c2235c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ie8bec19ee5e9ed5c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `one_chunk`, called.
pub(super) unsafe fn i0eef6a9b760dde19(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe fn i0f07fb044af3f06d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i0cf5ecc575275bd4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `pcol_whole`, called.
pub(super) unsafe fn i0fb2834b706d57df(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i8d5e749cd19053fb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i8d5e749cd19053fb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_head_count_inner`, called.
pub(super) unsafe fn i0fb9da9a528c434f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v201: u64;
	let mut v202: u32;
	let mut v204: R<4>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v210: u64;
	let mut v199: bool;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v222: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v247: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v256: R<2>;
	let mut v257: R<4>;
	v11 = k;
	v58 = (l64(a3)[first(&v11)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v11, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v11, v72);
		v74 = bic_r(v11, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words2(v70)[first(&v74)] as u32);
				v80 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				'b14: {
					v139 = lda_u32(add64(v87, splat64(4u64 as u64)), v135);
					v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
					v142 = lda_u32(add64(v87, splat64(56u64 as u64)), v135);
					v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v142);
					v145 = lda_u32(add64(v87, splat64(0u64 as u64)), v135);
					v146 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v145);
					v148 = lda_u32(add64(v87, splat64(52u64 as u64)), v135);
					v149 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v148);
					v151 = lda_u32(add64(v93, splat64(12u64 as u64)), v135);
					v152 = lda_u32(v93, v135);
					v153 = (words2(v152)[first(&v135)] as u32);
					v154 = (words2(v151)[first(&v135)] as u32);
					v155 = i59f8a4793265644b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v146, v149, v140, v106, v153, v154);
					v156 = add64(v140, splat64(324u64 as u64));
					v157 = lda_u32(v156, v135);
					v163 = add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v106), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
					v164 = cne_r(v155, splat(4294967295u32 as u32));
					v166 = and_r(v164, cne_r(v155, splat(4294967294u32 as u32)));
					v168 = and_r(v166, cne_r(v155, splat(4294967293u32 as u32)));
					v171 = and_r(v168, cne_r(v155, splat(4294967292u32 as u32)));
					v172 = bic_r(v135, v171);
					sta_u32(v163, v135, bsl_r(v172, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v176 = ceq_r(v155, splat(4294967294u32 as u32));
					v177 = and_r(v135, v176);
					v178 = bic_r(v135, v176);
					v179 = any(&v177);
					if v179 {
						'b15: {
							v182 = fla(cx.fp as u64 + 21504, 48);
							v184 = lda_u32(add64(v87, splat64(60u64 as u64)), v177);
							v185 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v177, v64, v184);
							v186 = fla(cx.fp as u64 + 23040, 48);
							v187 = (l64(v143)[first(&v177)] as u64);
							v189 = eq64(v143, splat64(v187 as u64));
							v190 = bic_r(v177, v189);
							v191 = (l64(v185)[first(&v177)] as u64);
							v193 = eq64(v185, splat64(v191 as u64));
							v194 = bic_r(v177, v193);
							v195 = orr_r(v190, v194);
							v196 = any(&v195);
							if v196 {
								v201 = (l64(v87)[first(&v177)] as u64);
								v202 = (words2(v151)[first(&v177)] as u32);
								i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v177, v201, v143, v185, 5u32, v202, 2u32);
								v204 = fla(cx.fp as u64 + 28672, 48);
								cpy(at((cx.fp as u64 + 23040), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v177, 48);
								break 'b15;
							} else {
								v207 = (l64(v87)[first(&v177)] as u64);
								v208 = (words2(v151)[first(&v177)] as u32);
								i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v177, v207, v187, v191, 5u32, v208, 2u32);
								v210 = (cx.fp as u64 + 28672);
								cpy(at((cx.fp as u64 + 23040), iota(0), 48), [(v210 as u64); 8], &v177, 48);
								break 'b15;
							}
						}
						cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 23040), iota(0), 48), &v177, 48);
						v214 = add64(v143, splat64(448u64 as u64));
						v215 = lda_u32(v156, v177);
						v222 = lda_u32(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, v106), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v177);
						v227 = add64(v214, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v222), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
						v228 = i429e708e847049f2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v177, splat64(v64 as u64), v146, v149, v182, v140, v106);
						{ let a = l64(v227); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v228)))); let ys = [0; 8]; let b = bits(&v177); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v199 = any(&v178);
				if v199 {
					'b20: {
						v234 = ceq_r(v155, splat(4294967293u32 as u32));
						v235 = and_r(v178, v234);
						v236 = bic_r(v178, v234);
						v237 = any(&v235);
						if v237 {
							{ let a = l64(add64(v143, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v235); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v242 = add64(v103, splat64(360u64 as u64));
							sta_u32(v242, v235, splat(((2147483648u32 | 1u32)) as u32));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v247 = any(&v236);
					if v247 {
						v250 = ceq_r(v155, splat(4294967292u32 as u32));
						v251 = and_r(v236, v250);
						v252 = any(&v251);
						if v252 {
							{ let a = l64(add64(v143, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v251); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v257 = add64(v103, splat64(360u64 as u64));
							sta_u32(v257, v251, splat(((2147483648u32 | 4u32)) as u32));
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
		ic1ac8cf2f69ba926(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `runs_set`, called.
pub(super) unsafe fn i0fe545df1ea0fa13(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `wv_xemit`, called.
pub(super) unsafe fn i0fef901881d33152(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			ice1c1b2e54a1ef2a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `phase_open`, called.
pub(super) unsafe fn i0ffaa66418e759d2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v14: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v60: u64;
	let mut v64: u8;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u8;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: u32;
	let mut v109: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v111: u32;
	let mut v155: R<4>;
	let mut v157: u64;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: bool;
	let mut v192: bool;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v223: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v234: u32;
	let mut v242: u32;
	let mut v250: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v262: u32;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v280: bool;
	let mut v288: bool;
	'b4: {
		v14 = k;
		v41 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a1 as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v53 = v50.wrapping_sub(v52);
		if ((0u32 < v48)) {
			v56 = 0u32;
			'l3: loop {
				'b9: {
					v57 = (cx.fp as u64 + 13824);
					v60 = v57.wrapping_add((((v56 as u64)).wrapping_mul(4u64)));
					v64 = (((v41.wrapping_add(((32u32.wrapping_add(v56) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v64 as u32)) == 1u32)) {
						v107 = 8u32;
						break 'b9;
					} else {
						v107 = 65540u32;
						break 'b9;
					}
				}
				(((v60 as u64)) as *mut u32).write_unaligned(v107);
				v109 = any(&v14);
				if v109 {
					v111 = v56.wrapping_add(1u32);
					if v109 {
						if ((v111 < v48)) {
							v56 = v111;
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
		} else {
			break 'b4;
		}
	}
	v68 = (cx.fp as u64 + 15872);
	core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 24);
	(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
	v71 = (cx.fp as u64 + 15876);
	(((v71 as u64)) as *mut u32).write_unaligned(8u32);
	v73 = (cx.fp as u64 + 15880);
	(((v73 as u64)) as *mut u32).write_unaligned(4u32);
	v75 = (cx.fp as u64 + 15884);
	(((v75 as u64)) as *mut u32).write_unaligned(4u32);
	v77 = (cx.fp as u64 + 15888);
	(((v77 as u64)) as *mut u32).write_unaligned(4u32);
	v79 = (cx.fp as u64 + 15892);
	(((v79 as u64)) as *mut u32).write_unaligned(4u32);
	v81 = (cx.fp as u64 + 16640);
	core::ptr::write_bytes((v81 as u64) as *mut u8, 0, 8);
	(((v81 as u64)) as *mut u32).write_unaligned(65540u32);
	v84 = (cx.fp as u64 + 16644);
	(((v84 as u64)) as *mut u32).write_unaligned(4u32);
	v86 = (cx.fp as u64 + 13824);
	v88 = (((v41.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v90 = i83ca5213ec1a0c17(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v86, v48, ((v88 as u32)), v52);
	v91 = i83ca5213ec1a0c17(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v68, 6u32, 0u32, v50);
	v92 = i83ca5213ec1a0c17(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v81, 2u32, 0u32, v53);
	v93 = ceq_r(v90, splat(4294967295u32 as u32));
	v95 = orr_r(v93, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = orr_r(v95, ceq_r(v92, splat(4294967295u32 as u32)));
	v99 = and_r(v14, v98);
	v100 = bic_r(v14, v99);
	v101 = any(&v100);
	if v101 {
		'b14: {
			if ((v44 != 4294967295u32)) {
				v122 = fla(cx.fp as u64 + 17664, 80);
				v123 = fla(cx.fp as u64 + 20224, 80);
				i2a0b774dcd9e11fe(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0, v44);
				v125 = fla(cx.fp as u64 + 34304, 80);
				cpy(at((cx.fp as u64 + 20224), iota(0), 80), at((cx.fp as u64 + 34304), iota(0), 80), &v100, 80);
				cpy(at((cx.fp as u64 + 17664), iota(0), 80), at((cx.fp as u64 + 20224), iota(0), 80), &v100, 80);
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0, v44);
				v130 = (((v128.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v131 = (v130 as u32);
				v132 = fla(cx.fp as u64 + 17712, 80);
				v133 = ld_u32(((cx.fp as u64 + 17712)) as *const u8, iota(0), 80);
				v134 = add_r(v90, splat(8u32 as u32));
				{ let i = words2(v134); stj_u32(v100, v133, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v138 = add_r(v90, splat(208u32 as u32));
				{ let i = words2(v138); stj_u32(v100, splat(v44 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v142 = add_r(v90, splat(144u32 as u32));
				v144 = add64(splat64(a2 as u64), cat_w(v142, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v142); stj_u64(v100, splat64(((v131 as i64)) as u64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v147 = add_r(v90, splat(4u32 as u32));
				v149 = add64(splat64(a2 as u64), cat_w(v147, R([vdupq_n_u32(0); 2])));
				v150 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v147), 1);
				{ let i = words2(v147); stj_u32(v100, orr_r(v150, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v155 = fla(cx.fp as u64 + 17664, 216);
			i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0);
			v157 = (cx.fp as u64 + 40960);
			cpy(at((cx.fp as u64 + 17664), iota(0), 216), [(v157 as u64); 8], &v100, 216);
			v159 = ld_u32(((cx.fp as u64 + 17664)) as *const u8, iota(0), 216);
			v160 = (((cx.fp as u64 + 17664).wrapping_add(first(&v100) as u64 * 216)) as *const u32).read_unaligned();
			v161 = ib55e1b814db820b4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a2, a5, 1u32, v90, v160, true);
			v162 = ceq_r(v161, R([vdupq_n_u32(0); 2]));
			v163 = v162;
			v164 = bic_r(v100, v163);
			v165 = any(&v164);
			if v165 {
				v167 = ib55e1b814db820b4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v164, a2, a5, 1u32, v91, 0u32, false);
				v169 = bsl_r(v164, ceq_r(v167, R([vdupq_n_u32(0); 2])), v162);
				v172 = v169;
				break 'b21;
			} else {
				v172 = v162;
				break 'b21;
			}
		}
		'b24: {
			v173 = v172;
			v174 = bic_r(v100, v173);
			v175 = any(&v174);
			if v175 {
				v177 = ib55e1b814db820b4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v174, a2, a5, 1u32, v92, 0u32, false);
				v179 = bsl_r(v174, ceq_r(v177, R([vdupq_n_u32(0); 2])), v172);
				v182 = v179;
				break 'b24;
			} else {
				v182 = v172;
				break 'b24;
			}
		}
		v183 = v182;
		v184 = and_r(v100, v183);
		v185 = orr_r(v99, v184);
		v186 = bic_r(v100, v185);
		v187 = any(&v186);
		if v187 {
			'b29: {
				v190 = (((v41.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v191 = (v190 != 0u32);
				v192 = (!v191);
				if v192 {
					v195 = i632c6b10c470f465(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v186, a2, a5, 1u32, v90, v52);
					v197 = bsl_r(v186, ceq_r(v195, R([vdupq_n_u32(0); 2])), splat(if v192 { u32::MAX } else { 0 }));
					v200 = v197;
					break 'b29;
				} else {
					v200 = splat(if v192 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v201 = v200;
				v202 = bic_r(v186, v201);
				v203 = any(&v202);
				if v203 {
					v205 = i632c6b10c470f465(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v202, a2, a5, 1u32, v92, v53);
					v207 = bsl_r(v202, ceq_r(v205, R([vdupq_n_u32(0); 2])), v200);
					v210 = v207;
					break 'b32;
				} else {
					v210 = v200;
					break 'b32;
				}
			}
			v211 = v210;
			v212 = and_r(v186, v211);
			v213 = orr_r(v185, v212);
			v214 = bic_r(v186, v213);
			v215 = any(&v214);
			if v215 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v223 = a2.wrapping_add(336u64);
					(((v223 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 2])))[last(&v214)] as u64));
					v226 = a2.wrapping_add(344u64);
					(((v226 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 2])))[last(&v214)] as u64));
					v229 = a2.wrapping_add(352u64);
					(((v229 as u64)) as *mut u64).write_unaligned((l64(cat_w(v92, R([vdupq_n_u32(0); 2])))[last(&v214)] as u64));
					if v215 {
						v234 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v234 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v215 {
								v242 = v234.wrapping_add(4u32);
								if v215 {
									if ((v242 < 432u32)) {
										v234 = v242;
										continue 'l37;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							} else {
								break 'b38;
							}
						}
					} else {
						break 'b38;
					}
				}
				'b46: {
					if v215 {
						v250 = 0u32;
						'l45: loop {
							v253 = a2.wrapping_add(((432u32.wrapping_add(v250) as u64)));
							v256 = (((v41.wrapping_add(((v250 as u64))) as u64)) as *const u32).read_unaligned();
							(((v253 as u64)) as *mut u32).write_unaligned(v256);
							if v215 {
								v262 = v250.wrapping_add(4u32);
								if v215 {
									if ((v262 < 128u32)) {
										v250 = v262;
										continue 'l45;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							} else {
								break 'b46;
							}
						}
					} else {
						break 'b46;
					}
				}
				'b57: {
					if v191 {
						v270 = i7efe95c3947635db(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v214, a0, a2, v52, a5);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = and_r(v214, v272);
						v274 = orr_r(v213, v273);
						v275 = bic_r(v214, v274);
						v276 = any(&v275);
						if v276 {
							v282 = a2.wrapping_add(392u64);
							(((v282 as u64)) as *mut u64).write_unaligned((l64(cat_w(v270, R([vdupq_n_u32(0); 2])))[last(&v275)] as u64));
							v279 = v275;
							break 'b57;
						} else {
							v279 = v275;
							break 'b57;
						}
					} else {
						v279 = v214;
						break 'b57;
					}
				}
				v280 = any(&v279);
				if v280 {
					v288 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v279, a5, a4, ((v46 as u64)));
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
}

/// `probe_may`, called.
pub(super) unsafe fn i101071e3cbabc606(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v23: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v145: R<4>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v159: bool;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v188: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v161: R<4>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v184: R<2>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v23 = false;
		v24 = (l64(a0)[first(&v8)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v31 = add64(v30, splat64(432u64 as u64));
			v33 = lda_u32(add64(v31, splat64(24u64 as u64)), v8);
			(v39, v40, v41, v42, v43) = (v8, splat(0u32 as u32), splat(v13 as u32), v11, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, v33);
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							v58 = add_r(splat(64u32 as u32), mul_r(v40, splat(16u32 as u32)));
							v62 = lda_u32(add64(v31, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v67 = lda_u64(add64(v30, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v40)), R([vdupq_n_u32(0); 2]))), v53);
							v70 = lda_u32(add64(v31, cat_w(v58, R([vdupq_n_u32(0); 2]))), v53);
							v72 = cne_r(and_r(v70, splat(16u32 as u32)), splat(0u32 as u32));
							v73 = v72;
							v74 = and_r(v53, v73);
							v75 = add64(a0, splat64(300u64 as u64));
							v76 = lda_u32(v75, v74);
							v78 = and_r(v72, ceq_r(v62, v76));
							v80 = and_r(v78, ne64(v67, splat64(0u64 as u64)));
							(v83, v84, v85, v86) = (v53, splat(0u32 as u32), v80, v41);
							'l10: loop {
								'b15: {
									v87 = any(&v83);
									if v87 {
										v101 = and_r(clt_r(v84, v62), v85);
										v102 = and_r(v83, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v31, cat_w(add_r(add_r(v58, splat(8u32 as u32)), v84), R([vdupq_n_u32(0); 2]))), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v119 = bsl_r(v102, and_r((lo::<2, 4>(shrv64(v113, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v84), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v86);
											v121 = bsl_r(v102, ceq_r(v111, v119), v85);
											v122 = bic_r(v102, v42);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v84, splat(1u32 as u32)), v84);
												(v83, v84, v85, v86) = (v122, v127, v121, v119);
												continue 'l10;
											} else {
												(v89, v90) = (v121, v119);
												break 'b15;
											}
										} else {
											(v89, v90) = (v85, v86);
											break 'b15;
										}
									} else {
										(v89, v90) = (v85, v86);
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v53, v42);
									v93 = ceq_r(v89, R([vdupq_n_u32(0); 2]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v42);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v130 = iaedc779769513f5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
											v131 = lda_u32(v75, v96);
											v133 = cgt_r(v131, splat(1u32 as u32));
											v134 = and_r(v96, v133);
											v135 = any(&v134);
											if v135 {
												(v156, v157, v158) = (v134, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v159 = any(&v156);
														if v159 {
															v167 = lda_u32(v75, v156);
															v169 = clt_r(v157, v167);
															v170 = and_r(v156, v169);
															v171 = any(&v170);
															if v171 {
																v174 = (words2(v157)[first(&v170)] as u32);
																v175 = iaedc779769513f5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
																v178 = bsl_w(v170, v177, v158);
																v179 = bic_r(v170, v42);
																v180 = any(&v179);
																if v180 {
																	v184 = bsl_r(v179, add_r(v157, splat(1u32 as u32)), v157);
																	(v156, v157, v158) = (v179, v184, v178);
																	continue 'l23;
																} else {
																	v161 = v178;
																	break 'b31;
																}
															} else {
																v161 = v158;
																break 'b31;
															}
														} else {
															v161 = v158;
															break 'b31;
														}
													}
													v162 = bic_r(v134, v42);
													v163 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
													v165 = bsl_w(v162, v163, v130);
													v145 = v165;
													break 'b24;
												}
											} else {
												v145 = v130;
												break 'b24;
											}
										}
										v146 = lo::<2, 4>(v67);
										v148 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = ib52f4a3264e78c49(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
										v151 = ceq_r(v149, splat(0u32 as u32));
										v152 = and_r(v96, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v43);
										v154 = orr_r(v42, v152);
										(v138, v139) = (v154, v153);
										break 'b22;
									} else {
										(v138, v139) = (v42, v43);
										break 'b22;
									}
								}
								v140 = bic_r(v53, v138);
								v141 = any(&v140);
								if v141 {
									v188 = bsl_r(v140, add_r(v40, splat(1u32 as u32)), v40);
									(v39, v40, v41, v42, v43) = (v140, v188, v90, v138, v139);
									continue 'l3;
								} else {
									(v46, v47) = (v138, v139);
									break 'b9;
								}
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v8, v46);
				v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v47);
				v37 = v49;
				break 'b4;
			}
		} else {
			v35 = i278dbb7e70b18177(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `one_level`, called.
pub(super) unsafe fn i101e912f4585e695(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v85: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v79: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v121: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v114: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v212: bool;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v214: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = false;
		v19 = (l64(a0)[first(&v3)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = (l64(a1)[first(&v3)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v3);
			v33 = lda_u32(add64(v31, splat64(0u64 as u64)), v3);
			v34 = sub_r(v33, splat(1u32 as u32));
			v35 = lda_u64(a1, v3);
			v36 = add64(a1, splat64(36u64 as u64));
			v37 = lda_u32(v36, v3);
			v42 = lda_u32(add64(v35, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
			v43 = add_r(a2, splat(1u32 as u32));
			v44 = lda_u64(v30, v3);
			v45 = i192e9258a0a176dc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v44, v34);
			(v51, v52) = (v3, a2);
			'l3: loop {
				'b9: {
					v53 = any(&v51);
					if v53 {
						'b10: {
							v55 = cgt_r(v52, splat(0u32 as u32));
							v56 = v55;
							v57 = and_r(v51, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(a1, v57);
								v62 = lda_u32(v36, v57);
								v68 = lda_u32(add64(v61, cat_w(add_r(v62, mul_r(splat(4u32 as u32), sub_r(v52, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
								v69 = i4ffc32c07c0737f7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v57, a0, v45, v34, v68, v42);
								v70 = bsl_r(v57, v69, v55);
								v73 = v70;
								break 'b10;
							} else {
								v73 = v55;
								break 'b10;
							}
						}
						v74 = v73;
						v75 = and_r(v51, v74);
						v76 = any(&v75);
						if v76 {
							v79 = bsl_r(v75, sub_r(v52, splat(1u32 as u32)), v52);
							(v51, v52) = (v75, v79);
							continue 'l3;
						} else {
							(v82, v83, v84) = (v3, v43, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v82, v83, v84) = (v3, v43, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v85 = any(&v82);
						if v85 {
							'b18: {
								v87 = lda_u64(a1, v82);
								v89 = lda_u32(add64(v87, splat64(0u64 as u64)), v82);
								v90 = bsl_r(v82, v89, v84);
								v91 = clt_r(v83, v90);
								v92 = v91;
								v93 = and_r(v82, v92);
								v94 = any(&v93);
								if v94 {
									v97 = lda_u64(a1, v93);
									v98 = lda_u32(v36, v93);
									v103 = lda_u32(add64(v97, cat_w(add_r(v98, mul_r(splat(4u32 as u32), v83)), R([vdupq_n_u32(0); 2]))), v93);
									v104 = i4ffc32c07c0737f7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v93, a0, v45, v34, v103, v42);
									v105 = bsl_r(v93, v104, v91);
									v108 = v105;
									break 'b18;
								} else {
									v108 = v91;
									break 'b18;
								}
							}
							v109 = v108;
							v110 = and_r(v82, v109);
							v111 = any(&v110);
							if v111 {
								v114 = bsl_r(v110, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84) = (v110, v114, v90);
								continue 'l9;
							} else {
								(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v121 = any(&v117);
							if v121 {
								v129 = clt_r(v118, v83);
								v130 = and_r(v117, v129);
								v131 = any(&v130);
								if v131 {
									v134 = cne_r(v118, a2);
									v135 = v134;
									v136 = and_r(v130, v135);
									v137 = lda_u64(a1, v136);
									v139 = lda_u32(add64(a1, splat64(40u64 as u64)), v136);
									v144 = lda_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v118)), R([vdupq_n_u32(0); 2]))), v136);
									v147 = and_r(v134, ceq_r(v144, splat(1u32 as u32)));
									v148 = and_r(v130, v147);
									v149 = bsl_r(v148, splat(if false { u32::MAX } else { 0 }), v119);
									v150 = orr_r(v120, v148);
									v151 = bic_r(v130, v150);
									v152 = any(&v151);
									if v152 {
										v156 = bsl_r(v151, add_r(v118, splat(1u32 as u32)), v118);
										(v117, v118, v119, v120) = (v151, v156, v149, v150);
										continue 'l17;
									} else {
										(v123, v124) = (v150, v149);
										break 'b25;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b25;
								}
							} else {
								(v123, v124) = (v120, v119);
								break 'b25;
							}
						}
						v125 = bic_r(v3, v123);
						v126 = any(&v125);
						if v126 {
							'b32: {
								v159 = fla(cx.fp as u64 + 10240, 352);
								v160 = add64(a0, splat64(200u64 as u64));
								v161 = lda_u32(v160, v125);
								v163 = lda_u64(add64(a0, splat64(176u64 as u64)), v125);
								v164 = fla(cx.fp as u64 + 21504, 352);
								v165 = (l64(a0)[first(&v125)] as u64);
								v167 = eq64(a0, splat64(v165 as u64));
								v168 = bic_r(v125, v167);
								v169 = (l64(v163)[first(&v125)] as u64);
								v171 = eq64(v163, splat64(v169 as u64));
								v172 = bic_r(v125, v171);
								v173 = orr_r(v168, v172);
								v174 = any(&v173);
								if v174 {
									i078a8328e84e0ba8(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, a0, v161, v163, v42, v45, v34);
									v178 = fla(cx.fp as u64 + 64000, 352);
									cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v125, 352);
									break 'b32;
								} else {
									i4fde680b472e2c16(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, v165, v161, v169, v42, v45, v34);
									v182 = fla(cx.fp as u64 + 64000, 352);
									cpy(at((cx.fp as u64 + 21504), iota(0), 352), at((cx.fp as u64 + 64000), iota(0), 352), &v125, 352);
									break 'b32;
								}
							}
							cpy(at((cx.fp as u64 + 10240), iota(0), 352), at((cx.fp as u64 + 21504), iota(0), 352), &v125, 352);
							v186 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v125, v159);
							(v188, v189, v190, v191) = (v125, v186, v123, v124);
							'l33: loop {
								'b38: {
									v192 = any(&v188);
									if v192 {
										v200 = cne_r(v189, splat(4294967295u32 as u32));
										v201 = and_r(v188, v200);
										v202 = any(&v201);
										if v202 {
											v205 = lda_u32(v160, v201);
											v206 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v201, a0, v205, v189, v34);
											(v209, v210, v211) = (v201, v52, splat(if false { u32::MAX } else { 0 }));
											'l39: loop {
												'b44: {
													v212 = any(&v209);
													if v212 {
														v224 = clt_r(v210, v83);
														v227 = and_r(v224, ceq_r(v211, R([vdupq_n_u32(0); 2])));
														v228 = and_r(v209, v227);
														v229 = any(&v228);
														if v229 {
															'b49: {
																v232 = lda_u64(a1, v228);
																v234 = lda_u32(add64(a1, splat64(40u64 as u64)), v228);
																v235 = mul_r(splat(4u32 as u32), v210);
																v239 = lda_u32(add64(v232, cat_w(add_r(v234, v235), R([vdupq_n_u32(0); 2]))), v228);
																v240 = cne_r(v239, splat(1u32 as u32));
																v241 = v240;
																v242 = and_r(v228, v241);
																v243 = any(&v242);
																if v243 {
																	v246 = lda_u64(a1, v242);
																	v247 = lda_u32(v36, v242);
																	v251 = lda_u32(add64(v246, cat_w(add_r(v247, v235), R([vdupq_n_u32(0); 2]))), v242);
																	v252 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v242, a0, v251, v34);
																	v254 = bsl_r(v242, eq64(v252, v206), v240);
																	v257 = v254;
																	break 'b49;
																} else {
																	v257 = v240;
																	break 'b49;
																}
															}
															v258 = bsl_r(v228, v257, v211);
															v259 = bic_r(v228, v190);
															v260 = any(&v259);
															if v260 {
																v263 = bsl_r(v259, add_r(v210, splat(1u32 as u32)), v210);
																(v209, v210, v211) = (v259, v263, v258);
																continue 'l39;
															} else {
																v214 = v258;
																break 'b44;
															}
														} else {
															v214 = v211;
															break 'b44;
														}
													} else {
														v214 = v211;
														break 'b44;
													}
												}
												v215 = bic_r(v201, v190);
												v217 = ceq_r(v214, R([vdupq_n_u32(0); 2]));
												v218 = and_r(v215, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v191);
												v220 = orr_r(v190, v218);
												v221 = bic_r(v201, v220);
												v222 = any(&v221);
												if v222 {
													v266 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v221, v159);
													v267 = bsl_r(v221, v266, v189);
													(v188, v189, v190, v191) = (v221, v267, v220, v219);
													continue 'l33;
												} else {
													(v194, v195) = (v220, v219);
													break 'b38;
												}
											}
										} else {
											(v194, v195) = (v190, v191);
											break 'b38;
										}
									} else {
										(v194, v195) = (v190, v191);
										break 'b38;
									}
								}
								v196 = bic_r(v125, v194);
								v197 = bsl_r(v196, splat(if true { u32::MAX } else { 0 }), v195);
								v49 = v197;
								break 'b4;
							}
						} else {
							v49 = v124;
							break 'b4;
						}
					}
				}
			}
		} else {
			v47 = i66362894c49490cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, v23, a2);
			v49 = v47;
			break 'b4;
		}
	}
	return v49;
}

/// `wave_retract_clear`'s chunk of every lane.
pub(super) unsafe fn i1046946f668d5a28(cx: Cx) {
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
	i94b2e89cb0ca4238(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i1049ccfca49ec8be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v199: R<2>;
	let mut v202: u32;
	let mut v207: u32;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v216: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v227: u32;
	let mut v235: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 40448);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			v125 = fla(cx.fp as u64 + 23808, 176);
			cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v66 as u64); 8], &v113, 176);
			v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v129 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, splat(v128 as u32));
			v130 = (((v83 as u64)) as *const u64).read_unaligned();
			v132 = add64(v129, splat64(((v130 as u64)) as u64));
			v134 = lda_u32(add64(v132, splat64(336u64 as u64)), v113);
			v136 = lda_u32(add64(v132, splat64(332u64 as u64)), v113);
			v138 = clt_r(v134, v136);
			v139 = bic_r(v113, v138);
			v142 = cge_r(v94, bsl_r(v139, v136, v134));
			v143 = and_r(v113, v142);
			v144 = orr_r(v112, v143);
			v145 = bic_r(v113, v144);
			v146 = any(&v145);
			if v146 {
				v149 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(0u32 as u32));
				v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v66, (lo::<2, 4>(v149)));
				v152 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(1u32 as u32));
				v153 = lo::<2, 4>(v152);
				v154 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v132, v94, splat(2u32 as u32));
				v155 = lo::<2, 4>(v154);
				v156 = fla(cx.fp as u64 + 20992, 32);
				zro(at((cx.fp as u64 + 20992), iota(0), 32), &v145, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v159 = fla(cx.fp as u64 + 20996, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v161 = fla(cx.fp as u64 + 21000, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v163 = fla(cx.fp as u64 + 21004, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v165 = fla(cx.fp as u64 + 21008, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v167 = fla(cx.fp as u64 + 21012, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v169 = fla(cx.fp as u64 + 21016, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v171 = fla(cx.fp as u64 + 21020, 32);
				{ let i = words2(iota(0)); stj_u32(v145, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v175 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v155, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v178, v179) = (v145, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v180 = any(&v178);
						if v180 {
							v187 = clt_r(v179, v175);
							v188 = and_r(v178, v187);
							v189 = any(&v188);
							if v189 {
								v192 = (words2(v179)[first(&v188)] as u32);
								i483c67b270f6ccc2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v188, v156, v151, v153, v155, v192);
								v194 = bic_r(v188, v144);
								v195 = any(&v194);
								if v195 {
									v199 = bsl_r(v194, add_r(v179, splat(1u32 as u32)), v179);
									(v178, v179) = (v194, v199);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v183 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v184 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v145, v66, v183);
					if v146 {
						v202 = 0u32;
						'l23: loop {
							'b27: {
								if v146 {
									v207 = 0u32;
									'l26: loop {
										v209 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v210 = 4u32.wrapping_mul(v202);
										v212 = add_r(add_r(v209, splat(v210 as u32)), splat(v207 as u32));
										v214 = add64(splat64(v184 as u64), cat_w(v212, R([vdupq_n_u32(0); 2])));
										v216 = ((v202 as u64)).wrapping_mul(4u64);
										v218 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v216 as u64))) as *const u8, iota(0), 32);
										v220 = 24u32.wrapping_sub(8u32.wrapping_mul(v207));
										{ let i = words2(v212); stj_u8(v145, and_r(R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-(((v220 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v146 {
											v227 = v207.wrapping_add(1u32);
											if v146 {
												if ((v227 < 4u32)) {
													v207 = v227;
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
							if v146 {
								v235 = v202.wrapping_add(1u32);
								if v146 {
									if ((v235 < 8u32)) {
										v202 = v235;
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

/// `clif_f17_end_stated`, called.
pub(super) unsafe fn i10af19d303f29807(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i956be356d50b8474(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = iab7effc9b5834a2a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i71186cf65daee9a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe fn i11021d492f409e03(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v5 = k;
		v16 = (l64(a0)[first(&v5)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v5, v18);
		v20 = (l64(a3)[first(&v5)] as u64);
		v22 = eq64(a3, splat64(v20 as u64));
		v23 = bic_r(v5, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = a2.wrapping_add(60u64);
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((((v28.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v38 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v39 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, splat(v38 as u32));
					v41 = lda_u32(add64(v39, splat64(320u64 as u64)), v5);
					v42 = add_r(splat(320u32 as u32), v41);
					v44 = lda_u32(add64(v39, splat64(616u64 as u64)), v5);
					v46 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v42, v44).0[r], vdupq_n_s32(-2))));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v51 = cgt_r(v49, splat(0u32 as u32));
				v52 = and_r(v5, v51);
				v53 = bsl_r(v52, v49, splat(0u32 as u32));
				v54 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((((v54.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v60 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v61 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, splat(v60 as u32));
					v63 = lda_u32(add64(v61, splat64(320u64 as u64)), v5);
					v64 = add_r(splat(320u32 as u32), v63);
					v66 = lda_u32(add64(v61, splat64(616u64 as u64)), v5);
					v68 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v64, v66).0[r], vdupq_n_s32(-2))));
					v71 = v68;
					break 'b9;
				} else {
					v71 = splat(0u32 as u32);
					break 'b9;
				}
			}
			v73 = cgt_r(v71, v53);
			v74 = and_r(v5, v73);
			v75 = bsl_r(v74, v71, v53);
			v35 = v75;
			break 'b5;
		} else {
			v33 = ifb76c0ca8293a693(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v16, a1, a2, v20, a4, a5);
			v35 = splat(v33 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `ow_hash`, called.
pub(super) unsafe fn i1102552412406f55(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v32);
						v41 = i7c6238b9c4656a69(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = i4bc72a77ee4fbb82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `extra_col`, called.
pub(super) unsafe fn i110ea30c6984e83b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v29: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v72: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v23);
					if v29 {
						v38 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v40 = clt_r(v24, v38);
						v41 = and_r(v23, v40);
						v42 = any(&v41);
						if v42 {
							v46 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v49 = lda_u32(add64(a0, cat_w(v46, R([vdupq_n_u32(0); 2]))), v41);
							v50 = bsl_r(v41, v49, v25);
							v51 = ceq_r(v50, splat(32u32 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v55 = bsl_r(v53, sub_r(v26, splat(1u32 as u32)), v26);
							v58 = bsl_r(v53, ceq_r(v26, splat(0u32 as u32)), v51);
							v59 = and_r(v41, v58);
							v63 = lda_u8(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v59);
							v65 = bsl_r(v59, v63, v27);
							v66 = orr_r(v28, v59);
							v67 = bic_r(v41, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27, v28) = (v67, v72, v50, v55, v65, v66);
								continue 'l3;
							} else {
								(v31, v32, v33) = (v66, v55, v65);
								break 'b9;
							}
						} else {
							(v31, v32, v33) = (v28, v26, v27);
							break 'b9;
						}
					} else {
						(v31, v32, v33) = (v28, v26, v27);
						break 'b9;
					}
				}
				v34 = bic_r(v1, v31);
				v35 = bsl_r(v34, v32, v33);
				v21 = v35;
				break 'b4;
			}
		} else {
			v19 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}


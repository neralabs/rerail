//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_open`'s chunk of every lane.
pub(super) unsafe fn i1684ab32b6e03131(cx: Cx) {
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
	i8c7664dba2c9524a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i16f491706e1367a5(cx: Cx) {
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
	i519f82138c2e03e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_free_count`, called.
pub(super) unsafe fn i172eeef90af05400(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: bool;
	let mut v57: bool;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v10 = (v9 as u32);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (0u32 < a1);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a0.wrapping_add(((v10.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 8u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v23;
			break 'b6;
		}
	}
	'b10: {
		if v32 {
			(v13, v14) = (0u32, v10);
			'l9: loop {
				v15 = v13.wrapping_add(1u32);
				v16 = any(&v1);
				if v16 {
					v39 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v16 {
						'b17: {
							v42 = (v39 != 0u32);
							if v42 {
								v45 = (v15 < a1);
								v48 = v45;
								break 'b17;
							} else {
								v48 = v42;
								break 'b17;
							}
						}
						'b20: {
							if v48 {
								v53 = (((a0.wrapping_add(((v39.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v54 = (v53 == 8u32);
								v57 = v54;
								break 'b20;
							} else {
								v57 = v48;
								break 'b20;
							}
						}
						if v57 {
							(v13, v14) = (v15, v39);
							continue 'l9;
						} else {
							v18 = v15;
							break 'b10;
						}
					} else {
						v18 = v15;
						break 'b10;
					}
				} else {
					v18 = v15;
					break 'b10;
				}
			}
		} else {
			v18 = 0u32;
			break 'b10;
		}
	}
	return v18;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn i173394294d992690(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `runs_index`, called.
pub(super) unsafe fn i1766998323a8b9e9(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: i32) {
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
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v131: u64;
	let mut v189: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v170: R<4>;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v322: u64;
	let mut v324: R<2>;
	let mut v177: u32;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: u8;
	let mut v239: bool;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: u64;
	let mut v341: R<2>;
	let mut v251: R<2>;
	let mut v258: R<2>;
	let mut v256: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: R<2>;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v303: u64;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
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
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
				v88 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), a1);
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
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b27: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b27;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v114, a0, a1, v123);
											v155 = bsl_r(v114, and_r((lo::<2, 4>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v114); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, v108)), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b27;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b27;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
											continue 'l19;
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
			v121 = any(&v18);
			if v121 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v189)) {
								(v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
								'l36: loop {
									'b44: {
										v232 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1, v225);
										v233 = v232;
										v237 = (((a0.wrapping_add(((376u32.wrapping_add(v225) as u64))) as u64)) as *const u8).read_unaligned();
										v239 = (((v237 as u32)) == 1u32);
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										if v239 {
											v251 = bsl_r(v18, (lo::<2, 4>(v242)), v226);
											v258 = v251;
											break 'b44;
										} else {
											v256 = bsl_r(v18, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v226);
											v258 = v256;
											break 'b44;
										}
									}
									'b47: {
										if v239 {
											v262 = bsl_r(v18, (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))), v227);
											v266 = v262;
											break 'b47;
										} else {
											v264 = bsl_r(v18, splat(0u32 as u32), v227);
											v266 = v264;
											break 'b47;
										}
									}
									'b50: {
										v267 = a0.wrapping_add(776u64);
										v270 = v267.wrapping_add(((16u32.wrapping_mul(v225) as u64)));
										v271 = { let a = [(v270 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v272 = bsl_r(v18, v271, v228);
										v274 = clt_r(v258, v272);
										v275 = and_r(v18, v274);
										v276 = any(&v275);
										if v276 {
											{ let b = bits(&v275); let xs = words2(v258); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v281 = v270.wrapping_add(4u64);
										v282 = { let a = [(v281 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v283 = bsl_r(v18, v282, v229);
										v285 = cgt_r(v258, v283);
										v286 = and_r(v18, v285);
										v287 = any(&v286);
										if v287 {
											{ let b = bits(&v286); let xs = words2(v258); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v292 = v270.wrapping_add(8u64);
										v293 = { let a = [(v292 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v294 = bsl_r(v18, v293, v230);
										v296 = clt_r(v266, v294);
										v297 = and_r(v18, v296);
										v298 = any(&v297);
										if v298 {
											{ let b = bits(&v297); let xs = words2(v266); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v292 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v303 = v270.wrapping_add(12u64);
										v304 = { let a = [(v303 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v305 = bsl_r(v18, v304, v231);
										v307 = cgt_r(v266, v305);
										v308 = and_r(v18, v307);
										v309 = any(&v308);
										if v309 {
											{ let b = bits(&v308); let xs = words2(v266); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v303 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v121 {
										v314 = v225.wrapping_add(1u32);
										if v121 {
											if ((v314 < v189)) {
												(v225, v226, v227, v228, v229, v230, v231) = (v314, v258, v266, v272, v283, v294, v305);
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v193 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v195 = a0.wrapping_add(((v193 as u64)));
					v198 = add64(splat64(v195 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v200 = { let a = at(0u64.wrapping_add((v195 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v203 = v200;
					v204 = ceq_r(v203, splat((0i64 as i32) as u32));
					v207 = and_r(v204, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v208 = bic_r(v18, v207);
					v209 = bsl_r(v208, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v210 = cne_r(v203, splat((0i64 as i32) as u32));
					v214 = and_r(v210, ceq_r(add_r(v203, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v215 = bic_r(v18, v214);
					v219 = sub_r(v209, bsl_r(v215, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = and_r(v18, v221);
					v223 = any(&v222);
					if v223 {
						v322 = a0.wrapping_add(644u64);
						{ let a = [(v322 as u64); 8]; let xs = words2(v219); let ys = [0; 8]; let b = bits(&v222); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v328 = mul64(v40, splat64(((a2 as u64)) as u64));
				v329 = a0.wrapping_add(636u64);
				v330 = lo::<2, 4>(v328);
				v331 = { let a = [(v329 as u64); 8]; let xs = words2(v330); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v334 = clt_r(add_r(v331, v330), v331);
				v335 = bic_r(v18, v334);
				v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
				v337 = a0.wrapping_add(640u64);
				{ let a = [(v337 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v328, (32u64 as u32) % 64))), v336)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `blk`, called.
pub(super) unsafe fn i1787f558a85c28fe(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v73: R<4>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v101: R<4>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v125: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v138: R<4>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v162: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<4>;
	let mut v186: R<4>;
	let mut v175: R<4>;
	let mut v187: bool;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<4>;
	let mut v199: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v223: R<4>;
	let mut v212: R<4>;
	let mut v224: bool;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<4>;
	let mut v236: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v249: R<4>;
	let mut v261: bool;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v272: R<4>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v285: R<4>;
	let mut v273: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v292: R<2>;
	let mut v294: R<4>;
	let mut v297: R<4>;
	let mut v286: R<4>;
	let mut v298: bool;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<4>;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<4>;
	let mut v310: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v334: R<4>;
	let mut v323: R<4>;
	let mut v335: bool;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v346: R<4>;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<4>;
	let mut v347: R<4>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v371: R<4>;
	let mut v360: R<4>;
	let mut v372: bool;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<4>;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v396: R<4>;
	let mut v384: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<4>;
	let mut v408: R<4>;
	let mut v397: R<4>;
	let mut v409: bool;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v420: R<4>;
	let mut v423: R<4>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v433: R<4>;
	let mut v421: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v442: R<4>;
	let mut v445: R<4>;
	let mut v434: R<4>;
	let mut v446: bool;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: R<4>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v470: R<4>;
	let mut v458: R<4>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v477: R<2>;
	let mut v479: R<4>;
	let mut v482: R<4>;
	let mut v471: R<4>;
	let mut v483: bool;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v494: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v495: R<4>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v514: R<2>;
	let mut v516: R<4>;
	let mut v519: R<4>;
	let mut v508: R<4>;
	let mut v520: bool;
	let mut v522: R<4>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<4>;
	let mut v534: R<4>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v544: R<4>;
	let mut v532: R<4>;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v551: R<2>;
	let mut v553: R<4>;
	let mut v556: R<4>;
	let mut v545: R<4>;
	let mut v557: bool;
	let mut v559: R<4>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<4>;
	let mut v571: R<4>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v581: R<4>;
	let mut v569: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v588: R<2>;
	let mut v590: R<4>;
	let mut v593: R<4>;
	let mut v582: R<4>;
	let mut v594: bool;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v605: R<4>;
	let mut v608: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v618: R<4>;
	let mut v606: R<4>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v625: R<2>;
	let mut v627: R<4>;
	let mut v630: R<4>;
	let mut v619: R<4>;
	let mut v631: bool;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v642: R<4>;
	let mut v645: R<4>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v655: R<4>;
	let mut v643: R<4>;
	let mut v659: R<4>;
	let mut v660: R<4>;
	let mut v662: R<2>;
	let mut v664: R<4>;
	let mut v667: R<4>;
	let mut v656: R<4>;
	let mut v668: bool;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v679: R<4>;
	let mut v682: R<4>;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v692: R<4>;
	let mut v680: R<4>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v701: R<4>;
	let mut v704: R<4>;
	let mut v693: R<4>;
	let mut v705: bool;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v716: R<4>;
	let mut v719: R<4>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v729: R<4>;
	let mut v717: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v736: R<2>;
	let mut v738: R<4>;
	let mut v741: R<4>;
	let mut v730: R<4>;
	let mut v742: bool;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: R<4>;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: R<4>;
	let mut v754: R<4>;
	let mut v770: R<4>;
	let mut v771: R<4>;
	let mut v773: R<2>;
	let mut v775: R<4>;
	let mut v778: R<4>;
	let mut v767: R<4>;
	let mut v779: bool;
	let mut v781: R<4>;
	let mut v784: R<4>;
	let mut v785: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = lda_u64(a0, v21);
		v49 = i2ca2093c1347537d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v51 = lda_u64(add64(v49, splat64(16u64 as u64)), v21);
		v52 = add64(a0, splat64(168u64 as u64));
		v53 = lda_u64(v52, v21);
		v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v21);
		v57 = lo::<2, 4>(shr64(v51, (32u64 as u32) % 64));
		v59 = ceq_r(v55, v57);
		v60 = and_r(v21, v59);
		v61 = bic_r(v21, v59);
		v62 = any(&v60);
		if v62 {
			v65 = lda_u64(add64(a0, splat64(8u64 as u64)), v60);
			v66 = lda_u64(v52, v60);
			v68 = lda_u32(add64(v66, splat64(4u64 as u64)), v60);
			v70 = sub64(v65, cat_w(v68, R([vdupq_n_u32(0); 2])));
			v73 = v70;
			break 'b3;
		} else {
			v73 = splat64(v29 as u64);
			break 'b3;
		}
	}
	'b8: {
		v74 = any(&v61);
		if v74 {
			'b11: {
				v76 = lda_u64(v52, v61);
				v78 = lda_u32(add64(v76, splat64(0u64 as u64)), v61);
				v80 = ceq_r(v78, splat(0u32 as u32));
				v81 = bic_r(v61, v80);
				v82 = any(&v81);
				if v82 {
					'b12: {
						v90 = lda_u64(v52, v81);
						v92 = lda_u32(add64(v90, splat64(8u64 as u64)), v81);
						v94 = ceq_r(v92, v57);
						v95 = and_r(v81, v94);
						v96 = bic_r(v81, v94);
						v97 = any(&v95);
						if v97 {
							v104 = lda_u64(add64(a0, splat64(16u64 as u64)), v95);
							v105 = lda_u64(v52, v95);
							v107 = lda_u32(add64(v105, splat64(12u64 as u64)), v95);
							v109 = sub64(v104, cat_w(v107, R([vdupq_n_u32(0); 2])));
							v112 = v109;
							break 'b12;
						} else {
							v112 = splat64(v29 as u64);
							break 'b12;
						}
					}
					'b17: {
						v113 = any(&v96);
						if v113 {
							'b20: {
								v115 = lda_u64(v52, v96);
								v117 = lda_u32(add64(v115, splat64(8u64 as u64)), v96);
								v119 = ceq_r(v117, splat(0u32 as u32));
								v120 = bic_r(v96, v119);
								v121 = any(&v120);
								if v121 {
									'b21: {
										v127 = lda_u64(v52, v120);
										v129 = lda_u32(add64(v127, splat64(16u64 as u64)), v120);
										v131 = ceq_r(v129, v57);
										v132 = and_r(v120, v131);
										v133 = bic_r(v120, v131);
										v134 = any(&v132);
										if v134 {
											v141 = lda_u64(add64(a0, splat64(24u64 as u64)), v132);
											v142 = lda_u64(v52, v132);
											v144 = lda_u32(add64(v142, splat64(20u64 as u64)), v132);
											v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 2])));
											v149 = v146;
											break 'b21;
										} else {
											v149 = splat64(v29 as u64);
											break 'b21;
										}
									}
									'b26: {
										v150 = any(&v133);
										if v150 {
											'b29: {
												v152 = lda_u64(v52, v133);
												v154 = lda_u32(add64(v152, splat64(16u64 as u64)), v133);
												v156 = ceq_r(v154, splat(0u32 as u32));
												v157 = bic_r(v133, v156);
												v158 = any(&v157);
												if v158 {
													'b30: {
														v164 = lda_u64(v52, v157);
														v166 = lda_u32(add64(v164, splat64(24u64 as u64)), v157);
														v168 = ceq_r(v166, v57);
														v169 = and_r(v157, v168);
														v170 = bic_r(v157, v168);
														v171 = any(&v169);
														if v171 {
															v178 = lda_u64(add64(a0, splat64(32u64 as u64)), v169);
															v179 = lda_u64(v52, v169);
															v181 = lda_u32(add64(v179, splat64(28u64 as u64)), v169);
															v183 = sub64(v178, cat_w(v181, R([vdupq_n_u32(0); 2])));
															v186 = v183;
															break 'b30;
														} else {
															v186 = splat64(v29 as u64);
															break 'b30;
														}
													}
													'b35: {
														v187 = any(&v170);
														if v187 {
															'b38: {
																v189 = lda_u64(v52, v170);
																v191 = lda_u32(add64(v189, splat64(24u64 as u64)), v170);
																v193 = ceq_r(v191, splat(0u32 as u32));
																v194 = bic_r(v170, v193);
																v195 = any(&v194);
																if v195 {
																	'b39: {
																		v201 = lda_u64(v52, v194);
																		v203 = lda_u32(add64(v201, splat64(32u64 as u64)), v194);
																		v205 = ceq_r(v203, v57);
																		v206 = and_r(v194, v205);
																		v207 = bic_r(v194, v205);
																		v208 = any(&v206);
																		if v208 {
																			v215 = lda_u64(add64(a0, splat64(40u64 as u64)), v206);
																			v216 = lda_u64(v52, v206);
																			v218 = lda_u32(add64(v216, splat64(36u64 as u64)), v206);
																			v220 = sub64(v215, cat_w(v218, R([vdupq_n_u32(0); 2])));
																			v223 = v220;
																			break 'b39;
																		} else {
																			v223 = splat64(v29 as u64);
																			break 'b39;
																		}
																	}
																	'b44: {
																		v224 = any(&v207);
																		if v224 {
																			'b47: {
																				v226 = lda_u64(v52, v207);
																				v228 = lda_u32(add64(v226, splat64(32u64 as u64)), v207);
																				v230 = ceq_r(v228, splat(0u32 as u32));
																				v231 = bic_r(v207, v230);
																				v232 = any(&v231);
																				if v232 {
																					'b48: {
																						v238 = lda_u64(v52, v231);
																						v240 = lda_u32(add64(v238, splat64(40u64 as u64)), v231);
																						v242 = ceq_r(v240, v57);
																						v243 = and_r(v231, v242);
																						v244 = bic_r(v231, v242);
																						v245 = any(&v243);
																						if v245 {
																							v252 = lda_u64(add64(a0, splat64(48u64 as u64)), v243);
																							v253 = lda_u64(v52, v243);
																							v255 = lda_u32(add64(v253, splat64(44u64 as u64)), v243);
																							v257 = sub64(v252, cat_w(v255, R([vdupq_n_u32(0); 2])));
																							v260 = v257;
																							break 'b48;
																						} else {
																							v260 = splat64(v29 as u64);
																							break 'b48;
																						}
																					}
																					'b53: {
																						v261 = any(&v244);
																						if v261 {
																							'b56: {
																								v263 = lda_u64(v52, v244);
																								v265 = lda_u32(add64(v263, splat64(40u64 as u64)), v244);
																								v267 = ceq_r(v265, splat(0u32 as u32));
																								v268 = bic_r(v244, v267);
																								v269 = any(&v268);
																								if v269 {
																									'b57: {
																										v275 = lda_u64(v52, v268);
																										v277 = lda_u32(add64(v275, splat64(48u64 as u64)), v268);
																										v279 = ceq_r(v277, v57);
																										v280 = and_r(v268, v279);
																										v281 = bic_r(v268, v279);
																										v282 = any(&v280);
																										if v282 {
																											v289 = lda_u64(add64(a0, splat64(56u64 as u64)), v280);
																											v290 = lda_u64(v52, v280);
																											v292 = lda_u32(add64(v290, splat64(52u64 as u64)), v280);
																											v294 = sub64(v289, cat_w(v292, R([vdupq_n_u32(0); 2])));
																											v297 = v294;
																											break 'b57;
																										} else {
																											v297 = splat64(v29 as u64);
																											break 'b57;
																										}
																									}
																									'b62: {
																										v298 = any(&v281);
																										if v298 {
																											'b65: {
																												v300 = lda_u64(v52, v281);
																												v302 = lda_u32(add64(v300, splat64(48u64 as u64)), v281);
																												v304 = ceq_r(v302, splat(0u32 as u32));
																												v305 = bic_r(v281, v304);
																												v306 = any(&v305);
																												if v306 {
																													'b66: {
																														v312 = lda_u64(v52, v305);
																														v314 = lda_u32(add64(v312, splat64(56u64 as u64)), v305);
																														v316 = ceq_r(v314, v57);
																														v317 = and_r(v305, v316);
																														v318 = bic_r(v305, v316);
																														v319 = any(&v317);
																														if v319 {
																															v326 = lda_u64(add64(a0, splat64(64u64 as u64)), v317);
																															v327 = lda_u64(v52, v317);
																															v329 = lda_u32(add64(v327, splat64(60u64 as u64)), v317);
																															v331 = sub64(v326, cat_w(v329, R([vdupq_n_u32(0); 2])));
																															v334 = v331;
																															break 'b66;
																														} else {
																															v334 = splat64(v29 as u64);
																															break 'b66;
																														}
																													}
																													'b71: {
																														v335 = any(&v318);
																														if v335 {
																															'b74: {
																																v337 = lda_u64(v52, v318);
																																v339 = lda_u32(add64(v337, splat64(56u64 as u64)), v318);
																																v341 = ceq_r(v339, splat(0u32 as u32));
																																v342 = bic_r(v318, v341);
																																v343 = any(&v342);
																																if v343 {
																																	'b75: {
																																		v349 = lda_u64(v52, v342);
																																		v351 = lda_u32(add64(v349, splat64(64u64 as u64)), v342);
																																		v353 = ceq_r(v351, v57);
																																		v354 = and_r(v342, v353);
																																		v355 = bic_r(v342, v353);
																																		v356 = any(&v354);
																																		if v356 {
																																			v363 = lda_u64(add64(a0, splat64(72u64 as u64)), v354);
																																			v364 = lda_u64(v52, v354);
																																			v366 = lda_u32(add64(v364, splat64(68u64 as u64)), v354);
																																			v368 = sub64(v363, cat_w(v366, R([vdupq_n_u32(0); 2])));
																																			v371 = v368;
																																			break 'b75;
																																		} else {
																																			v371 = splat64(v29 as u64);
																																			break 'b75;
																																		}
																																	}
																																	'b80: {
																																		v372 = any(&v355);
																																		if v372 {
																																			'b83: {
																																				v374 = lda_u64(v52, v355);
																																				v376 = lda_u32(add64(v374, splat64(64u64 as u64)), v355);
																																				v378 = ceq_r(v376, splat(0u32 as u32));
																																				v379 = bic_r(v355, v378);
																																				v380 = any(&v379);
																																				if v380 {
																																					'b84: {
																																						v386 = lda_u64(v52, v379);
																																						v388 = lda_u32(add64(v386, splat64(72u64 as u64)), v379);
																																						v390 = ceq_r(v388, v57);
																																						v391 = and_r(v379, v390);
																																						v392 = bic_r(v379, v390);
																																						v393 = any(&v391);
																																						if v393 {
																																							v400 = lda_u64(add64(a0, splat64(80u64 as u64)), v391);
																																							v401 = lda_u64(v52, v391);
																																							v403 = lda_u32(add64(v401, splat64(76u64 as u64)), v391);
																																							v405 = sub64(v400, cat_w(v403, R([vdupq_n_u32(0); 2])));
																																							v408 = v405;
																																							break 'b84;
																																						} else {
																																							v408 = splat64(v29 as u64);
																																							break 'b84;
																																						}
																																					}
																																					'b89: {
																																						v409 = any(&v392);
																																						if v409 {
																																							'b92: {
																																								v411 = lda_u64(v52, v392);
																																								v413 = lda_u32(add64(v411, splat64(72u64 as u64)), v392);
																																								v415 = ceq_r(v413, splat(0u32 as u32));
																																								v416 = bic_r(v392, v415);
																																								v417 = any(&v416);
																																								if v417 {
																																									'b93: {
																																										v423 = lda_u64(v52, v416);
																																										v425 = lda_u32(add64(v423, splat64(80u64 as u64)), v416);
																																										v427 = ceq_r(v425, v57);
																																										v428 = and_r(v416, v427);
																																										v429 = bic_r(v416, v427);
																																										v430 = any(&v428);
																																										if v430 {
																																											v437 = lda_u64(add64(a0, splat64(88u64 as u64)), v428);
																																											v438 = lda_u64(v52, v428);
																																											v440 = lda_u32(add64(v438, splat64(84u64 as u64)), v428);
																																											v442 = sub64(v437, cat_w(v440, R([vdupq_n_u32(0); 2])));
																																											v445 = v442;
																																											break 'b93;
																																										} else {
																																											v445 = splat64(v29 as u64);
																																											break 'b93;
																																										}
																																									}
																																									'b98: {
																																										v446 = any(&v429);
																																										if v446 {
																																											'b101: {
																																												v448 = lda_u64(v52, v429);
																																												v450 = lda_u32(add64(v448, splat64(80u64 as u64)), v429);
																																												v452 = ceq_r(v450, splat(0u32 as u32));
																																												v453 = bic_r(v429, v452);
																																												v454 = any(&v453);
																																												if v454 {
																																													'b102: {
																																														v460 = lda_u64(v52, v453);
																																														v462 = lda_u32(add64(v460, splat64(88u64 as u64)), v453);
																																														v464 = ceq_r(v462, v57);
																																														v465 = and_r(v453, v464);
																																														v466 = bic_r(v453, v464);
																																														v467 = any(&v465);
																																														if v467 {
																																															v474 = lda_u64(add64(a0, splat64(96u64 as u64)), v465);
																																															v475 = lda_u64(v52, v465);
																																															v477 = lda_u32(add64(v475, splat64(92u64 as u64)), v465);
																																															v479 = sub64(v474, cat_w(v477, R([vdupq_n_u32(0); 2])));
																																															v482 = v479;
																																															break 'b102;
																																														} else {
																																															v482 = splat64(v29 as u64);
																																															break 'b102;
																																														}
																																													}
																																													'b107: {
																																														v483 = any(&v466);
																																														if v483 {
																																															'b110: {
																																																v485 = lda_u64(v52, v466);
																																																v487 = lda_u32(add64(v485, splat64(88u64 as u64)), v466);
																																																v489 = ceq_r(v487, splat(0u32 as u32));
																																																v490 = bic_r(v466, v489);
																																																v491 = any(&v490);
																																																if v491 {
																																																	'b111: {
																																																		v497 = lda_u64(v52, v490);
																																																		v499 = lda_u32(add64(v497, splat64(96u64 as u64)), v490);
																																																		v501 = ceq_r(v499, v57);
																																																		v502 = and_r(v490, v501);
																																																		v503 = bic_r(v490, v501);
																																																		v504 = any(&v502);
																																																		if v504 {
																																																			v511 = lda_u64(add64(a0, splat64(104u64 as u64)), v502);
																																																			v512 = lda_u64(v52, v502);
																																																			v514 = lda_u32(add64(v512, splat64(100u64 as u64)), v502);
																																																			v516 = sub64(v511, cat_w(v514, R([vdupq_n_u32(0); 2])));
																																																			v519 = v516;
																																																			break 'b111;
																																																		} else {
																																																			v519 = splat64(v29 as u64);
																																																			break 'b111;
																																																		}
																																																	}
																																																	'b116: {
																																																		v520 = any(&v503);
																																																		if v520 {
																																																			'b119: {
																																																				v522 = lda_u64(v52, v503);
																																																				v524 = lda_u32(add64(v522, splat64(96u64 as u64)), v503);
																																																				v526 = ceq_r(v524, splat(0u32 as u32));
																																																				v527 = bic_r(v503, v526);
																																																				v528 = any(&v527);
																																																				if v528 {
																																																					'b120: {
																																																						v534 = lda_u64(v52, v527);
																																																						v536 = lda_u32(add64(v534, splat64(104u64 as u64)), v527);
																																																						v538 = ceq_r(v536, v57);
																																																						v539 = and_r(v527, v538);
																																																						v540 = bic_r(v527, v538);
																																																						v541 = any(&v539);
																																																						if v541 {
																																																							v548 = lda_u64(add64(a0, splat64(112u64 as u64)), v539);
																																																							v549 = lda_u64(v52, v539);
																																																							v551 = lda_u32(add64(v549, splat64(108u64 as u64)), v539);
																																																							v553 = sub64(v548, cat_w(v551, R([vdupq_n_u32(0); 2])));
																																																							v556 = v553;
																																																							break 'b120;
																																																						} else {
																																																							v556 = splat64(v29 as u64);
																																																							break 'b120;
																																																						}
																																																					}
																																																					'b125: {
																																																						v557 = any(&v540);
																																																						if v557 {
																																																							'b128: {
																																																								v559 = lda_u64(v52, v540);
																																																								v561 = lda_u32(add64(v559, splat64(104u64 as u64)), v540);
																																																								v563 = ceq_r(v561, splat(0u32 as u32));
																																																								v564 = bic_r(v540, v563);
																																																								v565 = any(&v564);
																																																								if v565 {
																																																									'b129: {
																																																										v571 = lda_u64(v52, v564);
																																																										v573 = lda_u32(add64(v571, splat64(112u64 as u64)), v564);
																																																										v575 = ceq_r(v573, v57);
																																																										v576 = and_r(v564, v575);
																																																										v577 = bic_r(v564, v575);
																																																										v578 = any(&v576);
																																																										if v578 {
																																																											v585 = lda_u64(add64(a0, splat64(120u64 as u64)), v576);
																																																											v586 = lda_u64(v52, v576);
																																																											v588 = lda_u32(add64(v586, splat64(116u64 as u64)), v576);
																																																											v590 = sub64(v585, cat_w(v588, R([vdupq_n_u32(0); 2])));
																																																											v593 = v590;
																																																											break 'b129;
																																																										} else {
																																																											v593 = splat64(v29 as u64);
																																																											break 'b129;
																																																										}
																																																									}
																																																									'b134: {
																																																										v594 = any(&v577);
																																																										if v594 {
																																																											'b137: {
																																																												v596 = lda_u64(v52, v577);
																																																												v598 = lda_u32(add64(v596, splat64(112u64 as u64)), v577);
																																																												v600 = ceq_r(v598, splat(0u32 as u32));
																																																												v601 = bic_r(v577, v600);
																																																												v602 = any(&v601);
																																																												if v602 {
																																																													'b138: {
																																																														v608 = lda_u64(v52, v601);
																																																														v610 = lda_u32(add64(v608, splat64(120u64 as u64)), v601);
																																																														v612 = ceq_r(v610, v57);
																																																														v613 = and_r(v601, v612);
																																																														v614 = bic_r(v601, v612);
																																																														v615 = any(&v613);
																																																														if v615 {
																																																															v622 = lda_u64(add64(a0, splat64(128u64 as u64)), v613);
																																																															v623 = lda_u64(v52, v613);
																																																															v625 = lda_u32(add64(v623, splat64(124u64 as u64)), v613);
																																																															v627 = sub64(v622, cat_w(v625, R([vdupq_n_u32(0); 2])));
																																																															v630 = v627;
																																																															break 'b138;
																																																														} else {
																																																															v630 = splat64(v29 as u64);
																																																															break 'b138;
																																																														}
																																																													}
																																																													'b143: {
																																																														v631 = any(&v614);
																																																														if v631 {
																																																															'b146: {
																																																																v633 = lda_u64(v52, v614);
																																																																v635 = lda_u32(add64(v633, splat64(120u64 as u64)), v614);
																																																																v637 = ceq_r(v635, splat(0u32 as u32));
																																																																v638 = bic_r(v614, v637);
																																																																v639 = any(&v638);
																																																																if v639 {
																																																																	'b147: {
																																																																		v645 = lda_u64(v52, v638);
																																																																		v647 = lda_u32(add64(v645, splat64(128u64 as u64)), v638);
																																																																		v649 = ceq_r(v647, v57);
																																																																		v650 = and_r(v638, v649);
																																																																		v651 = bic_r(v638, v649);
																																																																		v652 = any(&v650);
																																																																		if v652 {
																																																																			v659 = lda_u64(add64(a0, splat64(136u64 as u64)), v650);
																																																																			v660 = lda_u64(v52, v650);
																																																																			v662 = lda_u32(add64(v660, splat64(132u64 as u64)), v650);
																																																																			v664 = sub64(v659, cat_w(v662, R([vdupq_n_u32(0); 2])));
																																																																			v667 = v664;
																																																																			break 'b147;
																																																																		} else {
																																																																			v667 = splat64(v29 as u64);
																																																																			break 'b147;
																																																																		}
																																																																	}
																																																																	'b152: {
																																																																		v668 = any(&v651);
																																																																		if v668 {
																																																																			'b155: {
																																																																				v670 = lda_u64(v52, v651);
																																																																				v672 = lda_u32(add64(v670, splat64(128u64 as u64)), v651);
																																																																				v674 = ceq_r(v672, splat(0u32 as u32));
																																																																				v675 = bic_r(v651, v674);
																																																																				v676 = any(&v675);
																																																																				if v676 {
																																																																					'b156: {
																																																																						v682 = lda_u64(v52, v675);
																																																																						v684 = lda_u32(add64(v682, splat64(136u64 as u64)), v675);
																																																																						v686 = ceq_r(v684, v57);
																																																																						v687 = and_r(v675, v686);
																																																																						v688 = bic_r(v675, v686);
																																																																						v689 = any(&v687);
																																																																						if v689 {
																																																																							v696 = lda_u64(add64(a0, splat64(144u64 as u64)), v687);
																																																																							v697 = lda_u64(v52, v687);
																																																																							v699 = lda_u32(add64(v697, splat64(140u64 as u64)), v687);
																																																																							v701 = sub64(v696, cat_w(v699, R([vdupq_n_u32(0); 2])));
																																																																							v704 = v701;
																																																																							break 'b156;
																																																																						} else {
																																																																							v704 = splat64(v29 as u64);
																																																																							break 'b156;
																																																																						}
																																																																					}
																																																																					'b161: {
																																																																						v705 = any(&v688);
																																																																						if v705 {
																																																																							'b164: {
																																																																								v707 = lda_u64(v52, v688);
																																																																								v709 = lda_u32(add64(v707, splat64(136u64 as u64)), v688);
																																																																								v711 = ceq_r(v709, splat(0u32 as u32));
																																																																								v712 = bic_r(v688, v711);
																																																																								v713 = any(&v712);
																																																																								if v713 {
																																																																									'b165: {
																																																																										v719 = lda_u64(v52, v712);
																																																																										v721 = lda_u32(add64(v719, splat64(144u64 as u64)), v712);
																																																																										v723 = ceq_r(v721, v57);
																																																																										v724 = and_r(v712, v723);
																																																																										v725 = bic_r(v712, v723);
																																																																										v726 = any(&v724);
																																																																										if v726 {
																																																																											v733 = lda_u64(add64(a0, splat64(152u64 as u64)), v724);
																																																																											v734 = lda_u64(v52, v724);
																																																																											v736 = lda_u32(add64(v734, splat64(148u64 as u64)), v724);
																																																																											v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 2])));
																																																																											v741 = v738;
																																																																											break 'b165;
																																																																										} else {
																																																																											v741 = splat64(v29 as u64);
																																																																											break 'b165;
																																																																										}
																																																																									}
																																																																									'b170: {
																																																																										v742 = any(&v725);
																																																																										if v742 {
																																																																											'b173: {
																																																																												v744 = lda_u64(v52, v725);
																																																																												v746 = lda_u32(add64(v744, splat64(144u64 as u64)), v725);
																																																																												v748 = ceq_r(v746, splat(0u32 as u32));
																																																																												v749 = bic_r(v725, v748);
																																																																												v750 = any(&v749);
																																																																												if v750 {
																																																																													'b174: {
																																																																														v756 = lda_u64(v52, v749);
																																																																														v758 = lda_u32(add64(v756, splat64(152u64 as u64)), v749);
																																																																														v760 = ceq_r(v758, v57);
																																																																														v761 = and_r(v749, v760);
																																																																														v762 = bic_r(v749, v760);
																																																																														v763 = any(&v761);
																																																																														if v763 {
																																																																															v770 = lda_u64(add64(a0, splat64(160u64 as u64)), v761);
																																																																															v771 = lda_u64(v52, v761);
																																																																															v773 = lda_u32(add64(v771, splat64(156u64 as u64)), v761);
																																																																															v775 = sub64(v770, cat_w(v773, R([vdupq_n_u32(0); 2])));
																																																																															v778 = v775;
																																																																															break 'b174;
																																																																														} else {
																																																																															v778 = splat64(v29 as u64);
																																																																															break 'b174;
																																																																														}
																																																																													}
																																																																													'b177: {
																																																																														v779 = any(&v762);
																																																																														if v779 {
																																																																															v781 = bsl_w(v762, splat64(0u64 as u64), v778);
																																																																															v784 = v781;
																																																																															break 'b177;
																																																																														} else {
																																																																															v784 = v778;
																																																																															break 'b177;
																																																																														}
																																																																													}
																																																																													v785 = bsl_w(v749, v784, splat64(0u64 as u64));
																																																																													v766 = v785;
																																																																													break 'b173;
																																																																												} else {
																																																																													v766 = splat64(0u64 as u64);
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v767 = bsl_w(v725, v766, v741);
																																																																											v753 = v767;
																																																																											break 'b170;
																																																																										} else {
																																																																											v753 = v741;
																																																																											break 'b170;
																																																																										}
																																																																									}
																																																																									v754 = bsl_w(v712, v753, splat64(0u64 as u64));
																																																																									v729 = v754;
																																																																									break 'b164;
																																																																								} else {
																																																																									v729 = splat64(0u64 as u64);
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v730 = bsl_w(v688, v729, v704);
																																																																							v716 = v730;
																																																																							break 'b161;
																																																																						} else {
																																																																							v716 = v704;
																																																																							break 'b161;
																																																																						}
																																																																					}
																																																																					v717 = bsl_w(v675, v716, splat64(0u64 as u64));
																																																																					v692 = v717;
																																																																					break 'b155;
																																																																				} else {
																																																																					v692 = splat64(0u64 as u64);
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v693 = bsl_w(v651, v692, v667);
																																																																			v679 = v693;
																																																																			break 'b152;
																																																																		} else {
																																																																			v679 = v667;
																																																																			break 'b152;
																																																																		}
																																																																	}
																																																																	v680 = bsl_w(v638, v679, splat64(0u64 as u64));
																																																																	v655 = v680;
																																																																	break 'b146;
																																																																} else {
																																																																	v655 = splat64(0u64 as u64);
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v656 = bsl_w(v614, v655, v630);
																																																															v642 = v656;
																																																															break 'b143;
																																																														} else {
																																																															v642 = v630;
																																																															break 'b143;
																																																														}
																																																													}
																																																													v643 = bsl_w(v601, v642, splat64(0u64 as u64));
																																																													v618 = v643;
																																																													break 'b137;
																																																												} else {
																																																													v618 = splat64(0u64 as u64);
																																																													break 'b137;
																																																												}
																																																											}
																																																											v619 = bsl_w(v577, v618, v593);
																																																											v605 = v619;
																																																											break 'b134;
																																																										} else {
																																																											v605 = v593;
																																																											break 'b134;
																																																										}
																																																									}
																																																									v606 = bsl_w(v564, v605, splat64(0u64 as u64));
																																																									v581 = v606;
																																																									break 'b128;
																																																								} else {
																																																									v581 = splat64(0u64 as u64);
																																																									break 'b128;
																																																								}
																																																							}
																																																							v582 = bsl_w(v540, v581, v556);
																																																							v568 = v582;
																																																							break 'b125;
																																																						} else {
																																																							v568 = v556;
																																																							break 'b125;
																																																						}
																																																					}
																																																					v569 = bsl_w(v527, v568, splat64(0u64 as u64));
																																																					v544 = v569;
																																																					break 'b119;
																																																				} else {
																																																					v544 = splat64(0u64 as u64);
																																																					break 'b119;
																																																				}
																																																			}
																																																			v545 = bsl_w(v503, v544, v519);
																																																			v531 = v545;
																																																			break 'b116;
																																																		} else {
																																																			v531 = v519;
																																																			break 'b116;
																																																		}
																																																	}
																																																	v532 = bsl_w(v490, v531, splat64(0u64 as u64));
																																																	v507 = v532;
																																																	break 'b110;
																																																} else {
																																																	v507 = splat64(0u64 as u64);
																																																	break 'b110;
																																																}
																																															}
																																															v508 = bsl_w(v466, v507, v482);
																																															v494 = v508;
																																															break 'b107;
																																														} else {
																																															v494 = v482;
																																															break 'b107;
																																														}
																																													}
																																													v495 = bsl_w(v453, v494, splat64(0u64 as u64));
																																													v470 = v495;
																																													break 'b101;
																																												} else {
																																													v470 = splat64(0u64 as u64);
																																													break 'b101;
																																												}
																																											}
																																											v471 = bsl_w(v429, v470, v445);
																																											v457 = v471;
																																											break 'b98;
																																										} else {
																																											v457 = v445;
																																											break 'b98;
																																										}
																																									}
																																									v458 = bsl_w(v416, v457, splat64(0u64 as u64));
																																									v433 = v458;
																																									break 'b92;
																																								} else {
																																									v433 = splat64(0u64 as u64);
																																									break 'b92;
																																								}
																																							}
																																							v434 = bsl_w(v392, v433, v408);
																																							v420 = v434;
																																							break 'b89;
																																						} else {
																																							v420 = v408;
																																							break 'b89;
																																						}
																																					}
																																					v421 = bsl_w(v379, v420, splat64(0u64 as u64));
																																					v396 = v421;
																																					break 'b83;
																																				} else {
																																					v396 = splat64(0u64 as u64);
																																					break 'b83;
																																				}
																																			}
																																			v397 = bsl_w(v355, v396, v371);
																																			v383 = v397;
																																			break 'b80;
																																		} else {
																																			v383 = v371;
																																			break 'b80;
																																		}
																																	}
																																	v384 = bsl_w(v342, v383, splat64(0u64 as u64));
																																	v359 = v384;
																																	break 'b74;
																																} else {
																																	v359 = splat64(0u64 as u64);
																																	break 'b74;
																																}
																															}
																															v360 = bsl_w(v318, v359, v334);
																															v346 = v360;
																															break 'b71;
																														} else {
																															v346 = v334;
																															break 'b71;
																														}
																													}
																													v347 = bsl_w(v305, v346, splat64(0u64 as u64));
																													v322 = v347;
																													break 'b65;
																												} else {
																													v322 = splat64(0u64 as u64);
																													break 'b65;
																												}
																											}
																											v323 = bsl_w(v281, v322, v297);
																											v309 = v323;
																											break 'b62;
																										} else {
																											v309 = v297;
																											break 'b62;
																										}
																									}
																									v310 = bsl_w(v268, v309, splat64(0u64 as u64));
																									v285 = v310;
																									break 'b56;
																								} else {
																									v285 = splat64(0u64 as u64);
																									break 'b56;
																								}
																							}
																							v286 = bsl_w(v244, v285, v260);
																							v272 = v286;
																							break 'b53;
																						} else {
																							v272 = v260;
																							break 'b53;
																						}
																					}
																					v273 = bsl_w(v231, v272, splat64(0u64 as u64));
																					v248 = v273;
																					break 'b47;
																				} else {
																					v248 = splat64(0u64 as u64);
																					break 'b47;
																				}
																			}
																			v249 = bsl_w(v207, v248, v223);
																			v235 = v249;
																			break 'b44;
																		} else {
																			v235 = v223;
																			break 'b44;
																		}
																	}
																	v236 = bsl_w(v194, v235, splat64(0u64 as u64));
																	v211 = v236;
																	break 'b38;
																} else {
																	v211 = splat64(0u64 as u64);
																	break 'b38;
																}
															}
															v212 = bsl_w(v170, v211, v186);
															v198 = v212;
															break 'b35;
														} else {
															v198 = v186;
															break 'b35;
														}
													}
													v199 = bsl_w(v157, v198, splat64(0u64 as u64));
													v174 = v199;
													break 'b29;
												} else {
													v174 = splat64(0u64 as u64);
													break 'b29;
												}
											}
											v175 = bsl_w(v133, v174, v149);
											v161 = v175;
											break 'b26;
										} else {
											v161 = v149;
											break 'b26;
										}
									}
									v162 = bsl_w(v120, v161, splat64(0u64 as u64));
									v137 = v162;
									break 'b20;
								} else {
									v137 = splat64(0u64 as u64);
									break 'b20;
								}
							}
							v138 = bsl_w(v96, v137, v112);
							v124 = v138;
							break 'b17;
						} else {
							v124 = v112;
							break 'b17;
						}
					}
					v125 = bsl_w(v81, v124, splat64(0u64 as u64));
					v100 = v125;
					break 'b11;
				} else {
					v100 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v101 = bsl_w(v61, v100, v73);
			v85 = v101;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	return add64(v85, cat_w((lo::<2, 4>(v51)), R([vdupq_n_u32(0); 2])));
}

/// `merge_segments_items_n`, called.
pub(super) unsafe fn i17b3602d852d0fbb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	v7 = (cx.fp as u64).wrapping_add(14080);
	if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 208);
	v12 = (cx.fp as u64).wrapping_add(20736);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = (cx.fp as u64).wrapping_add(7628);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(22784);
	id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
	core::ptr::copy((v18 as u64) as *const u8, (v12 as u64) as *mut u8, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = (((v16 as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `layer_kills_n`, called.
pub(super) unsafe fn i17d5ea36d93c24c6(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	'b3: {
		v1 = k;
		v7 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v8 = v7;
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(16u64 as u64));
			v13 = lda_u64(v12, v9);
			v14 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, v13);
			v15 = lda_u64(v12, v9);
			v17 = lda_u32(add64(v15, splat64(8u64 as u64)), v9);
			v19 = bsl_r(v9, sub_r(v14, v17), splat(0u32 as u32));
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v22;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn i184d97cffda88a39(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i9c4fb28211db882f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i71488c286de1c216(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn i186aaa1fc7f1cfe9(cx: Cx) {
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
	id7fccf27032c2de9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes_items`'s chunk of every lane.
pub(super) unsafe fn i186c23a2a8ae54ad(cx: Cx) {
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
	i0d8b1f764332ac20(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_line`, called.
pub(super) unsafe fn i188e6830dfb1bddf(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla((cx.fp as u64).wrapping_add(4116), 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v100 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `chains_place`'s chunk of every lane.
pub(super) unsafe fn i18eb97a935366d8e(cx: Cx) {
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
	i2f28f709923071f0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_clear_items_inner`, called.
pub(super) unsafe fn i19096304947466fe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i38ea60f592ff8f1c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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


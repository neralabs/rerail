//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `categoricalBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i740e1e284206461a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<8>;
	let mut v53: R<4>;
	let mut v54: R<8>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 4]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v44), 4);
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = ld_u32((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v47, v58), 4);
		stj_u32(v47, v62, |j| ((0u64.wrapping_add((v5 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i77b3dde741a12d51(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v13: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<4>;
	let mut v642: bool;
	let mut v644: R<4>;
	let mut v649: R<4>;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v658: u32;
	let mut v659: R<4>;
	let mut v660: R<4>;
	let mut v678: R<4>;
	let mut v683: R<4>;
	let mut v663: R<4>;
	let mut v667: R<4>;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v673: R<4>;
	let mut v674: R<4>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 4]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<4>).read_unaligned();
	v108 = (st.add(672) as *const R<4>).read_unaligned();
	v116 = (st.add(736) as *const R<4>).read_unaligned();
	v117 = (st.add(800) as *const R<4>).read_unaligned();
	v118 = (st.add(864) as *const R<4>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<4>).read_unaligned();
	v126 = (st.add(1008) as *const R<4>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v644); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let i = words4(v649); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v641, v663), 4);
							v668 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v659.0[r], v667.0[r]); r += 1; } R(_o) };
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v641, v669), 4);
							v674 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v660.0[r], v673.0[r]); r += 1; } R(_o) };
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v678); stj_u32(v641, v676, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let i = words4(v683); stj_u32(v641, v677, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i79d9999c59e69870(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<4>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<4>;
	let mut v643: R<4>;
	let mut v644: bool;
	let mut v646: R<4>;
	let mut v651: R<4>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v660: u32;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v680: R<4>;
	let mut v685: R<4>;
	let mut v665: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v675: R<4>;
	let mut v676: R<4>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<4>).read_unaligned();
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<4>).read_unaligned();
	v108 = (st.add(176) as *const R<4>).read_unaligned();
	v116 = (st.add(240) as *const R<4>).read_unaligned();
	v117 = (st.add(304) as *const R<4>).read_unaligned();
	v119 = (st.add(368) as *const R<4>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<4>).read_unaligned();
	v127 = (st.add(512) as *const R<4>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v646); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let i = words4(v651); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v665), 4);
							v670 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v661.0[r], v669.0[r]); r += 1; } R(_o) };
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v671), 4);
							v676 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v662.0[r], v675.0[r]); r += 1; } R(_o) };
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v680); stj_u32(v643, v678, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let i = words4(v685); stj_u32(v643, v679, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i8319a3b93c9eb26c(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v79: u64;
	let mut v58: R<4>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<4>).read_unaligned();
	v79 = (st.add(80) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `rowBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i831ab029b6376fb2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<4>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<4>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v68: R<8>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: u32;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 4]);
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 4]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = bsl_r(v60, { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v65 = mul_r(bsl_r(v60, { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
			v70 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v60, v65), 4);
			v72 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v60, v65), 4);
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = bsl_r(v75, { let w0 = words4(v79); let w1 = words4(v70); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
				if v76 {
					(v85, v86, v87, v88) = (v75, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v89 = add_r(v80, splat(v86 as u32));
							v90 = cge_r(v89, splat(v21 as u32));
							v91 = mul_r(v89, v70);
							v95 = orr_r(v90, cge_r(v91, add_r(v79, splat(32u32 as u32))));
							v96 = and_r(v85, v95);
							v97 = orr_r(v87, v96);
							v98 = bic_r(v85, v97);
							v99 = bic_r(v98, v59);
							v100 = any(&v99);
							if v100 {
								v104 = v91;
								v106 = sub_r(v104, v79);
								v107 = i5d7bbc7b9872cbd1(cx, fp.wrapping_add(11264), v99[0], v99[1], v99[2], v99[3], v68[0], v68[1], v68[2], v68[3], v68[4], v68[5], v68[6], v68[7], v89[0], v89[1], v89[2], v89[3]);
								v109 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v110 = bic_r(v99, v109);
								v112 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 4]), v106).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v112)), v88);
								v121 = v118;
								break 'b22;
							} else {
								v121 = v88;
								break 'b22;
							}
						}
						if v100 {
							v123 = v86.wrapping_add(1u32);
							if v100 {
								if ((v123 < 34u32)) {
									(v85, v86, v87, v88) = (v99, v123, v97, v121);
									continue 'l17;
								} else {
									v83 = v121;
									break 'b16;
								}
							} else {
								v83 = v121;
								break 'b16;
							}
						} else {
							v83 = v121;
							break 'b16;
						}
					}
				} else {
					v83 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v61 {
			stj_u32(v60, v83, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of every lane.
pub(super) unsafe fn i8be5769c05736a6c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 4]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
								continue 'l16;
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `markCodesKernel`'s chunk of some lanes.
pub(super) unsafe fn i939461cc69e63159(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = and_r(v1, v45);
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v43), 4);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let i = words4(v57); stj_u32(v47, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i93e88d58095724bc(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<4>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v263: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v448: u32;
	let mut v450: u64;
	let mut v452: u64;
	let mut v454: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v267: u64;
	let mut v272: u32;
	let mut v274: bool;
	let mut v236: u32;
	let mut v237: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v458: u64;
	let mut v459: i16;
	let mut v476: bool;
	let mut v477: u32;
	let mut v223: bool;
	let mut v278: u32;
	let mut v286: i32;
	let mut v298: i32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v294: u8;
	let mut v464: u64;
	let mut v467: u64;
	let mut v469: i16;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v276: u32;
	let mut v300: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v310: u64;
	let mut v317: u64;
	let mut v479: u32;
	let mut v480: i16;
	let mut v482: u32;
	let mut v485: u64;
	let mut v486: u64;
	let mut v488: u64;
	let mut v489: u32;
	let mut v531: u64;
	let mut v532: u64;
	let mut v537: u64;
	let mut v542: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u64;
	let mut v548: i32;
	let mut v550: f32;
	let mut v551: u64;
	let mut v552: i32;
	let mut v554: f32;
	let mut v555: f32;
	let mut v556: u32;
	let mut v559: u64;
	let mut v565: u64;
	let mut v571: u64;
	let mut v321: i16;
	let mut v338: bool;
	let mut v339: u32;
	let mut v494: u64;
	let mut v495: i16;
	let mut v326: u64;
	let mut v329: u64;
	let mut v331: i16;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v500: u64;
	let mut v501: i16;
	let mut v341: u32;
	let mut v342: i16;
	let mut v344: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v398: u64;
	let mut v399: u64;
	let mut v404: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v412: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: i32;
	let mut v417: f32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v421: f32;
	let mut v422: f32;
	let mut v423: u32;
	let mut v426: u64;
	let mut v432: u64;
	let mut v435: u64;
	let mut v506: u64;
	let mut v507: i32;
	let mut v508: u64;
	let mut v509: i32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v514: u64;
	let mut v515: i32;
	let mut v516: u64;
	let mut v517: i32;
	let mut v362: u64;
	let mut v363: i16;
	let mut v522: u64;
	let mut v523: i32;
	let mut v524: u64;
	let mut v525: i32;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: i32;
	let mut v372: u64;
	let mut v373: i32;
	let mut v380: u64;
	let mut v381: i32;
	let mut v382: u64;
	let mut v383: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	'b5: {
		v6 = k;
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b24: {
								v191 = (fp as u64).wrapping_add(21248);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(21252);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(21254);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									v225 = v112.wrapping_add(v171);
									v226 = (((v110 as u64)) as *const u32).read_unaligned();
									v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
									v229 = (fp as u64).wrapping_add(21284);
									v230 = (((v229 as u64)) as *const u32).read_unaligned();
									v231 = v230.wrapping_mul(16u32);
									v263 = 0u32;
									'l23: loop {
										'b39: {
											v267 = v18.wrapping_add((((v228.wrapping_add(v263) as u64)).wrapping_mul(4u64)));
											v272 = (((v13.wrapping_add((((v231.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v267 as u64)) as *mut u32).write_unaligned(v272);
											v274 = any(&v6);
											if v274 {
												v278 = v263.wrapping_add(1u32);
												if v274 {
													if ((v278 < 16u32)) {
														v263 = v278;
														continue 'l23;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										}
										v276 = v171.wrapping_add(1u32);
										(v234, v235) = (v225, v276);
										break 'b24;
									}
								} else {
									(v234, v235) = (v212, v171);
									break 'b24;
								}
							}
							'b40: {
								v236 = v172.wrapping_add(1u32);
								v237 = (((v84 as u64)) as *const u32).read_unaligned();
								v238 = v237.wrapping_add(v172);
								v241 = (((v106.wrapping_add(v172) as i32)) as u32);
								v242 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 16);
								(((v242 as u64)) as *mut u16).write_unaligned(v203);
								v245 = (fp as u64).wrapping_add(24578);
								(((v245 as u64)) as *mut u8).write_unaligned(v206);
								v247 = (fp as u64).wrapping_add(24579);
								(((v247 as u64)) as *mut u8).write_unaligned(v209);
								v249 = (fp as u64).wrapping_add(24580);
								(((v249 as u64)) as *mut u32).write_unaligned(v234);
								v251 = (fp as u64).wrapping_add(24584);
								(((v251 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = (fp as u64).wrapping_add(24588);
								(((v253 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v257 = v16.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v242 as u64) as *const u8, (v257 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v177) as u64)) as *mut u32).write_unaligned(v238);
								if ((v170 == 1u32)) {
									v286 = (v241 as i32);
									v298 = v286;
									break 'b40;
								} else {
									v289 = (v175.wrapping_sub(1u32) as u64);
									v292 = (((v27.wrapping_add(v289.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v294 = (((v29.wrapping_add(v289) as u64)) as *const u8).read_unaligned();
									if ((((v294 as u32)) == 1u32)) {
										v310 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v310 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									} else {
										v317 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v317 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									}
								}
							}
							'b58: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v300 = (fp as u64).wrapping_add(25344);
								v302 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 4);
								v304 = v182.wrapping_add(1u32);
								if ((v304 < v158)) {
									v321 = (((v300 as u64)) as *const i16).read_unaligned();
									if ((((v321 as i32)) >= (0i64 as i32))) {
										v326 = (fp as u64).wrapping_add(26112);
										v329 = v157.wrapping_add((((v304 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v329 as u64) as *const u8, (v326 as u64) as *mut u8, 8);
										v331 = (((v300 as u64)) as *const i16).read_unaligned();
										v332 = (v331 as u32);
										v333 = (fp as u64).wrapping_add(26116);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										if ((v332 < v334)) {
											v341 = (((v326 as u64)) as *const u32).read_unaligned();
											v342 = (((v300 as u64)) as *const i16).read_unaligned();
											v344 = v341.wrapping_add(((v342 as u32)));
											v347 = v12.wrapping_add((((v344 as u64)).wrapping_mul(40u64)));
											v348 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v347 as u64) as *const u8, (v348 as u64) as *mut u8, 40);
											v350 = (fp as u64).wrapping_add(28192);
											v351 = (((v350 as u64)) as *const u32).read_unaligned();
											if ((v351 == 0u32)) {
												(v338, v339) = (false, v344);
												break 'b58;
											} else {
												v356 = (fp as u64).wrapping_add(28164);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) < (0i64 as i32))) {
													(v338, v339) = (false, v344);
													break 'b58;
												} else {
													v362 = (fp as u64).wrapping_add(28166);
													v363 = (((v362 as u64)) as *const i16).read_unaligned();
													if ((((v363 as i32)) < (0i64 as i32))) {
														(v338, v339) = (false, v344);
														break 'b58;
													} else {
														v368 = any(&v6);
														if v368 {
															v370 = (fp as u64).wrapping_add(28176);
															v371 = (((v370 as u64)) as *const i32).read_unaligned();
															v372 = (fp as u64).wrapping_add(28188);
															v373 = (((v372 as u64)) as *const i32).read_unaligned();
															if ((v371.wrapping_add(v373) == (0i64 as i32))) {
																(v338, v339) = (false, v344);
																break 'b58;
															} else {
																if v368 {
																	v380 = (fp as u64).wrapping_add(28168);
																	v381 = (((v380 as u64)) as *const i32).read_unaligned();
																	v382 = (fp as u64).wrapping_add(28180);
																	v383 = (((v382 as u64)) as *const i32).read_unaligned();
																	if ((v381.wrapping_add(v383) == (0i64 as i32))) {
																		(v338, v339) = (false, v344);
																		break 'b58;
																	} else {
																		v389 = (fp as u64).wrapping_add(28172);
																		v390 = (((v389 as u64)) as *const i32).read_unaligned();
																		v391 = (fp as u64).wrapping_add(28184);
																		v392 = (((v391 as u64)) as *const i32).read_unaligned();
																		if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																			(v338, v339) = (false, v344);
																			break 'b58;
																		} else {
																			(v338, v339) = (true, v344);
																			break 'b58;
																		}
																	}
																} else {
																	(v338, v339) = (v44, v344);
																	break 'b58;
																}
															}
														} else {
															(v338, v339) = (v44, v344);
															break 'b58;
														}
													}
												}
											}
										} else {
											(v338, v339) = (false, 0u32);
											break 'b58;
										}
									} else {
										(v338, v339) = (false, 0u32);
										break 'b58;
									}
								} else {
									(v338, v339) = (false, 0u32);
									break 'b58;
								}
							}
							if v338 {
								v398 = (v170 as u64);
								v399 = v398.wrapping_mul(4u64);
								(((v26.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(v339);
								(((v27.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(0u32);
								v404 = v28.wrapping_add(v398);
								(((v404 as u64)) as *mut u8).write_unaligned(((v304 as u8)));
								(((v29.wrapping_add(v398) as u64)) as *mut u8).write_unaligned(0u8);
								v409 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v409, v235, v236, v298, v174);
								break 'b27;
							} else {
								v411 = v174.wrapping_add(1u32);
								v412 = (((v107 as u64)) as *const u32).read_unaligned();
								v413 = v412.wrapping_add(v174);
								v414 = (fp as u64).wrapping_add(21256);
								v415 = (((v414 as u64)) as *const i32).read_unaligned();
								v417 = (((v415 as f32)) * f32::from_bits(813694976u32));
								v418 = (fp as u64).wrapping_add(21260);
								v419 = (((v418 as u64)) as *const i32).read_unaligned();
								v421 = (((v419 as f32)) * f32::from_bits(813694976u32));
								v422 = (v417 + v421);
								v423 = v413.wrapping_mul(2u32);
								v426 = v17.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
								(((v426 as u64)) as *mut f32).write_unaligned(((v417 / v422)));
								v432 = v17.wrapping_add((((v423.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v432 as u64)) as *mut f32).write_unaligned(((v421 / v422)));
								v435 = v257.wrapping_add(8u64);
								(((v435 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v235, v236, v298, v411);
								break 'b27;
							}
						} else {
							if ((v185 == 1u32)) {
								'b34: {
									v442 = (fp as u64).wrapping_add(21248);
									v443 = (v179 as u64);
									v445 = v12.wrapping_add(v443.wrapping_mul(40u64));
									core::ptr::copy((v445 as u64) as *const u8, (v442 as u64) as *mut u8, 40);
									v448 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v450 = (fp as u64).wrapping_add(24576);
									v452 = v14.wrapping_add(v443.wrapping_mul(4u64));
									core::ptr::copy((v452 as u64) as *const u8, (v450 as u64) as *mut u8, 4);
									v454 = v182.wrapping_add(1u32);
									if ((v454 < v158)) {
										v458 = (fp as u64).wrapping_add(24578);
										v459 = (((v458 as u64)) as *const i16).read_unaligned();
										if ((((v459 as i32)) >= (0i64 as i32))) {
											v464 = (fp as u64).wrapping_add(25344);
											v467 = v157.wrapping_add((((v454 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v467 as u64) as *const u8, (v464 as u64) as *mut u8, 8);
											v469 = (((v458 as u64)) as *const i16).read_unaligned();
											v470 = (v469 as u32);
											v471 = (fp as u64).wrapping_add(25348);
											v472 = (((v471 as u64)) as *const u32).read_unaligned();
											if ((v470 < v472)) {
												v479 = (((v464 as u64)) as *const u32).read_unaligned();
												v480 = (((v458 as u64)) as *const i16).read_unaligned();
												v482 = v479.wrapping_add(((v480 as u32)));
												v485 = v12.wrapping_add((((v482 as u64)).wrapping_mul(40u64)));
												v486 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v485 as u64) as *const u8, (v486 as u64) as *mut u8, 40);
												v488 = (fp as u64).wrapping_add(28192);
												v489 = (((v488 as u64)) as *const u32).read_unaligned();
												if ((v489 == 0u32)) {
													(v476, v477) = (false, v482);
													break 'b34;
												} else {
													v494 = (fp as u64).wrapping_add(28164);
													v495 = (((v494 as u64)) as *const i16).read_unaligned();
													if ((((v495 as i32)) < (0i64 as i32))) {
														(v476, v477) = (false, v482);
														break 'b34;
													} else {
														v500 = (fp as u64).wrapping_add(28166);
														v501 = (((v500 as u64)) as *const i16).read_unaligned();
														if ((((v501 as i32)) < (0i64 as i32))) {
															(v476, v477) = (false, v482);
															break 'b34;
														} else {
															v506 = (fp as u64).wrapping_add(28176);
															v507 = (((v506 as u64)) as *const i32).read_unaligned();
															v508 = (fp as u64).wrapping_add(28188);
															v509 = (((v508 as u64)) as *const i32).read_unaligned();
															if ((v507.wrapping_add(v509) == (0i64 as i32))) {
																(v476, v477) = (false, v482);
																break 'b34;
															} else {
																v514 = (fp as u64).wrapping_add(28168);
																v515 = (((v514 as u64)) as *const i32).read_unaligned();
																v516 = (fp as u64).wrapping_add(28180);
																v517 = (((v516 as u64)) as *const i32).read_unaligned();
																if ((v515.wrapping_add(v517) == (0i64 as i32))) {
																	(v476, v477) = (false, v482);
																	break 'b34;
																} else {
																	v522 = (fp as u64).wrapping_add(28172);
																	v523 = (((v522 as u64)) as *const i32).read_unaligned();
																	v524 = (fp as u64).wrapping_add(28184);
																	v525 = (((v524 as u64)) as *const i32).read_unaligned();
																	if ((v523.wrapping_add(v525) == (0i64 as i32))) {
																		(v476, v477) = (false, v482);
																		break 'b34;
																	} else {
																		(v476, v477) = (true, v482);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v476, v477) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v476, v477) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v476, v477) = (false, 0u32);
										break 'b34;
									}
								}
								if v476 {
									v531 = (v170 as u64);
									v532 = v531.wrapping_mul(4u64);
									(((v26.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(v477);
									(((v27.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(0u32);
									v537 = v28.wrapping_add(v531);
									(((v537 as u64)) as *mut u8).write_unaligned(((v454 as u8)));
									(((v29.wrapping_add(v531) as u64)) as *mut u8).write_unaligned(0u8);
									v542 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v542, v171, v172, v173, v174);
									break 'b27;
								} else {
									v544 = v174.wrapping_add(1u32);
									v545 = (((v107 as u64)) as *const u32).read_unaligned();
									v546 = v545.wrapping_add(v174);
									v547 = (fp as u64).wrapping_add(21268);
									v548 = (((v547 as u64)) as *const i32).read_unaligned();
									v550 = (((v548 as f32)) * f32::from_bits(813694976u32));
									v551 = (fp as u64).wrapping_add(21272);
									v552 = (((v551 as u64)) as *const i32).read_unaligned();
									v554 = (((v552 as f32)) * f32::from_bits(813694976u32));
									v555 = (v550 + v554);
									v556 = v546.wrapping_mul(2u32);
									v559 = v17.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
									(((v559 as u64)) as *mut f32).write_unaligned(((v550 / v555)));
									v565 = v17.wrapping_add((((v556.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v565 as u64)) as *mut f32).write_unaligned(((v554 / v555)));
									v571 = v16.wrapping_add((((v448 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v571 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v544);
									break 'b27;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b27;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i94c093e694c73778(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v121: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v19: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<4>;
	let mut v521: bool;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v537: u32;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v557: R<4>;
	let mut v562: R<4>;
	let mut v542: R<4>;
	let mut v546: R<4>;
	let mut v547: R<4>;
	let mut v548: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 4]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(576) as *const u32).read_unaligned();
	v110 = (st.add(592) as *const u32).read_unaligned();
	v112 = (st.add(608) as *const R<4>).read_unaligned();
	v113 = (st.add(672) as *const R<4>).read_unaligned();
	v121 = (st.add(736) as *const R<4>).read_unaligned();
	v126 = (st.add(800) as *const R<4>).read_unaligned();
	v127 = (st.add(864) as *const R<4>).read_unaligned();
	v128 = (st.add(928) as *const bool).read_unaligned();
	v134 = (st.add(944) as *const R<4>).read_unaligned();
	v135 = (st.add(1008) as *const R<4>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let i = words4(v523); stj_u32(v127, v134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let i = words4(v528); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v520 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v521 = any(&v520);
		if v521 {
			'b11: {
				if v521 {
					if ((0u32 < v73)) {
						(v537, v538, v539) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v542 = mul_r(splat(2u32 as u32), add_r(splat(v537.wrapping_mul(v110) as u32), v112));
							v546 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v520, v542), 4);
							v547 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v538.0[r], v546.0[r]); r += 1; } R(_o) };
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v520, v548), 4);
							v553 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v539.0[r], v552.0[r]); r += 1; } R(_o) };
							if v521 {
								v573 = v537.wrapping_add(1u32);
								if v521 {
									if ((v573 < v73)) {
										(v537, v538, v539) = (v573, v547, v553);
										continue 'l12;
									} else {
										(v555, v556) = (v547, v553);
										break 'b11;
									}
								} else {
									(v555, v556) = (v547, v553);
									break 'b11;
								}
							} else {
								(v555, v556) = (v547, v553);
								break 'b11;
							}
						}
					} else {
						(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v557 = mul_r(splat(2u32 as u32), v121);
			{ let i = words4(v557); stj_u32(v520, v555, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let i = words4(v562); stj_u32(v520, v556, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i94f9c9c00d996df9(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<4>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
			v98 = any(&v97);
			if v98 {
				v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 4]));
				v103 = mul64(v102, splat64(12u64 as u64));
				v104 = add64(splat64(v7 as u64), v103);
				cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
				v107 = mul64(v102, splat64(4u64 as u64));
				v108 = add64(splat64(v8 as u64), v107);
				cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
				return;
			} else {
				return;
			}
		}
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i990542909db7c1c6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v111: R<4>;
	let mut v112: bool;
	let mut v353: u64;
	let mut v357: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v246: u64;
	let mut v248: u64;
	let mut v250: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v121: u32;
	let mut v266: u32;
	let mut v127: u32;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: bool;
	let mut v152: u32;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v156: u16;
	let mut v157: u32;
	let mut v158: bool;
	let mut v283: R<4>;
	let mut v284: bool;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v288: u64;
	let mut v169: R<4>;
	let mut v170: bool;
	let mut v295: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v174: u64;
	let mut v306: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v276: u32;
	let mut v309: u32;
	let mut v192: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v326: u32;
	let mut v321: R<4>;
	let mut v322: bool;
	let mut v162: u32;
	let mut v195: u32;
	let mut v328: R<4>;
	let mut v330: R<4>;
	let mut v331: bool;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v212: u32;
	let mut v207: R<4>;
	let mut v208: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: bool;
	let mut v339: u32;
	let mut v225: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 4]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					v109 = v108;
					v110 = any(&v109);
					v111 = bic_r(v0, v109);
					v112 = any(&v111);
					if v112 {
						'b33: {
							if v110 {
								(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v121 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							return;
						} else {
							v127 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v128 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 8);
							(((v128 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v132 = (fp as u64).wrapping_add(13316);
							(((v132 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v134 = (fp as u64).wrapping_add(13320);
							(((v134 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v136 = v78.wrapping_mul(v30);
							v140 = v6.wrapping_add((((v136.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v141 = (v136 as u64);
							v143 = v7.wrapping_add(v141.wrapping_mul(12u64));
							v147 = v8.wrapping_add((((v136.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v149 = v4.wrapping_add(v141.wrapping_mul(2u64));
							if ((v65 < v121)) {
								v152 = v65;
								'l43: loop {
									'b49: {
										v156 = (((v149.wrapping_add((((v152 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v157 = (v156 as u32);
										v158 = (v63 == 0u32);
										if v158 {
											v165 = ceq_r(v64, splat(0u32 as u32));
											v168 = v165;
											break 'b49;
										} else {
											v168 = splat(if v158 { u32::MAX } else { 0 });
											break 'b49;
										}
									}
									'b55: {
										v169 = v168;
										v170 = any(&v169);
										if v170 {
											v174 = v143.wrapping_add((((v156 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v128 as u64) as *const u8, (v174 as u64) as *mut u8, 12);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b65: {
										v181 = v147.wrapping_add((((v157.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v184 = v181.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v185 = (((v184 as u64)) as *const u32).read_unaligned();
										if ((v185 == 0u32)) {
											break 'b65;
										} else {
											'b74: {
												v192 = v140.wrapping_add((((v157.wrapping_mul(v127) as u64)).wrapping_mul(12u64)));
												if ((v185 != 0u32)) {
													v195 = v185;
													'l73: loop {
														v198 = (((v195 & 0u32.wrapping_sub(v195))).leading_zeros() as u32);
														v199 = 31u32.wrapping_sub(v198);
														v201 = (v195 & v195.wrapping_sub(1u32));
														v204 = v63.wrapping_mul(32u32).wrapping_add(v199).wrapping_mul(32u32);
														v212 = 0u32;
														'l77: loop {
															'b85: {
																v214 = add_r(splat(v204.wrapping_add(v212) as u32), v64);
																v216 = clt_r(v214, splat(v127 as u32));
																v217 = any(&v216);
																if v217 {
																	cpy(at(0u64.wrapping_add((v192 as u64)), v214, 12), [(v128 as u64); 16], &v216, 12);
																	break 'b85;
																} else {
																	break 'b85;
																}
															}
															v225 = v212.wrapping_add(16u32);
															if ((v225 < 32u32)) {
																v212 = v225;
																continue 'l77;
															} else {
																if ((v201 != 0u32)) {
																	v195 = v201;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															}
														}
													}
												} else {
													break 'b74;
												}
											}
											v207 = ceq_r(v64, splat(0u32 as u32));
											v208 = any(&v207);
											if v208 {
												(((v184 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b65;
											} else {
												break 'b65;
											}
										}
									}
									v162 = v152.wrapping_add(v77);
									if ((v162 < v121)) {
										v152 = v162;
										continue 'l43;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					} else {
						v353 = v82.wrapping_mul(4u64);
						(((v9.wrapping_add(v353) as u64)) as *mut u32).write_unaligned(0u32);
						v357 = (((v5.wrapping_add(v353) as u64)) as *const u32).read_unaligned();
						if ((v357 == 0u32)) {
							return;
						} else {
							v241 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 8);
							(((v242 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v246 = (fp as u64).wrapping_add(13316);
							(((v246 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v248 = (fp as u64).wrapping_add(13320);
							(((v248 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v250 = v78.wrapping_mul(v30);
							v254 = v6.wrapping_add((((v250.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v255 = (v250 as u64);
							v257 = v7.wrapping_add(v255.wrapping_mul(12u64));
							v261 = v8.wrapping_add((((v250.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v263 = v4.wrapping_add(v255.wrapping_mul(2u64));
							if ((v65 < v357)) {
								v266 = v65;
								'l38: loop {
									'b44: {
										v270 = (((v263.wrapping_add((((v266 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v271 = (v270 as u32);
										v272 = (v63 == 0u32);
										if v272 {
											v279 = ceq_r(v64, splat(0u32 as u32));
											v282 = v279;
											break 'b44;
										} else {
											v282 = splat(if v272 { u32::MAX } else { 0 });
											break 'b44;
										}
									}
									'b50: {
										v283 = v282;
										v284 = any(&v283);
										if v284 {
											v288 = v257.wrapping_add((((v270 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v242 as u64) as *const u8, (v288 as u64) as *mut u8, 12);
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b56: {
										v295 = v261.wrapping_add((((v271.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v298 = v295.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v299 = (((v298 as u64)) as *const u32).read_unaligned();
										if ((v299 == 0u32)) {
											break 'b56;
										} else {
											'b64: {
												v306 = v254.wrapping_add((((v271.wrapping_mul(v241) as u64)).wrapping_mul(12u64)));
												if ((v299 != 0u32)) {
													v309 = v299;
													'l63: loop {
														v312 = (((v309 & 0u32.wrapping_sub(v309))).leading_zeros() as u32);
														v313 = 31u32.wrapping_sub(v312);
														v315 = (v309 & v309.wrapping_sub(1u32));
														v318 = v63.wrapping_mul(32u32).wrapping_add(v313).wrapping_mul(32u32);
														v326 = 0u32;
														'l68: loop {
															'b80: {
																v328 = add_r(splat(v318.wrapping_add(v326) as u32), v64);
																v330 = clt_r(v328, splat(v241 as u32));
																v331 = any(&v330);
																if v331 {
																	cpy(at(0u64.wrapping_add((v306 as u64)), v328, 12), [(v242 as u64); 16], &v330, 12);
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															v339 = v326.wrapping_add(16u32);
															if ((v339 < 32u32)) {
																v326 = v339;
																continue 'l68;
															} else {
																if ((v315 != 0u32)) {
																	v309 = v315;
																	continue 'l63;
																} else {
																	break 'b64;
																}
															}
														}
													}
												} else {
													break 'b64;
												}
											}
											v321 = ceq_r(v64, splat(0u32 as u32));
											v322 = any(&v321);
											if v322 {
												(((v298 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b56;
											} else {
												break 'b56;
											}
										}
									}
									v276 = v266.wrapping_add(v77);
									if ((v276 < v357)) {
										v266 = v276;
										continue 'l38;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn i9a8a323ceb6ce8f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1, k_2, k_3]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<4>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v79: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let (_a, _b) = (v23, and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v86, bsl_r(v89, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = idf4586624a147342(cx, fp.wrapping_add(0), v1[0], v1[1], v1[2], v1[3], v12, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i9ca68b1ecc70ea91(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ie67f5f71cb42a8cd(cx, k, st),
		1 => i8319a3b93c9eb26c(cx, k, st),
		_ => 4294967295,
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i9ca80070b60eb04b(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<4>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<4>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u16;
	let mut v116: u16;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v148: u64;
	let mut v150: R<4>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: bool;
	let mut v169: u32;
	let mut v178: bool;
	let mut v163: bool;
	let mut v467: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v199: u32;
	let mut v185: u32;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<8>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v200: bool;
	let mut v205: R<4>;
	let mut v209: R<4>;
	let mut v207: bool;
	let mut v449: R<4>;
	let mut v452: R<4>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: u16;
	let mut v213: i32;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v239: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: bool;
	let mut v248: R<8>;
	let mut v249: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: bool;
	let mut v262: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v460: u64;
	let mut v464: R<4>;
	let mut v277: R<8>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<8>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v290: R<8>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v309: R<4>;
	let mut v313: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v322: bool;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v273: bool;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v341: R<4>;
	let mut v345: R<8>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v355: R<4>;
	let mut v362: R<4>;
	let mut v365: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v338: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: u32;
	let mut v379: u32;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v382: u32;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v369: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: bool;
	let mut v396: R<4>;
	let mut v397: u32;
	let mut v398: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v408: R<4>;
	let mut v409: bool;
	let mut v441: u32;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v418: R<8>;
	let mut v424: R<8>;
	let mut v425: R<8>;
	let mut v426: R<4>;
	let mut v430: R<4>;
	let mut v432: R<8>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v44 = (((v3 as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v51 = (v19 != 0);
		if v51 {
			v53 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v57 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v53 >= v57)) {
				return;
			} else {
				v62 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v67 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v62 >= v67)) {
					return;
				} else {
					v71 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v76 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v71 >= v76)) {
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
	'b12: {
		v81 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v51 {
			v86 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v88 = v86.wrapping_mul(v87);
			v92 = v88;
			break 'b12;
		} else {
			v90 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v92 = v90;
			break 'b12;
		}
	}
	v93 = iota(cx.lid0);
	v94 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v94 >= v44)) {
		return;
	} else {
		v98 = (v94 as u64);
		v99 = v98.wrapping_mul(28u64);
		v100 = v5.wrapping_add(v99);
		v102 = (((v100.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v102 != 0u32)) {
			return;
		} else {
			v107 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v107 == 0u32)) {
				return;
			} else {
				v111 = v4.wrapping_add(v99);
				v112 = (((v100 as u64)) as *const u32).read_unaligned();
				v114 = (v112.wrapping_sub(1u32) as u16);
				v116 = (((v111.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v117 = (v116 as u32);
				v119 = v46.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v123 = v6.wrapping_add((((v94.wrapping_mul(v46) as u64)).wrapping_mul(2u64)));
				v127 = v7.wrapping_add((((v94.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
				v129 = v8.wrapping_add(v98.wrapping_mul(4u64));
				v133 = v9.wrapping_add((((v94.wrapping_mul(v119) as u64)).wrapping_mul(16u64)));
				v135 = (v94.wrapping_mul(v48) as u64);
				v136 = v10.wrapping_add(v135);
				v138 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
				v143 = v13.wrapping_add(v135.wrapping_mul(8u64));
				v148 = v18.wrapping_add((((v117.wrapping_mul(v46).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v150 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v81.0[r], vdupq_n_s32(-4)); r += 1; } R(_o) }).0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
				v151 = v92.checked_div(16u32).unwrap_or(0);
				v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v154 = (words4(v150)[first(&v2) & 15] as u32);
				if ((v154 < v153)) {
					v157 = v154;
					'l21: loop {
						'b27: {
							'b26: {
								v159 = (((v114 as u32)) != 0u32);
								if v159 {
									v169 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v169.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v178 = any(&v2);
							if v178 {
								'b37: {
									if v178 {
										(v182, v183) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v185 = v157.wrapping_mul(32u32).wrapping_add(v182);
												v186 = add_r(splat(v185 as u32), v93);
												v187 = clt_r(v186, splat(v46 as u32));
												v188 = v187;
												v189 = and_r(v2, v188);
												v190 = bic_r(v2, v188);
												v193 = add64(splat64(v123 as u64), mul64(cat_w(v186, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64)));
												v194 = ld_i16(base_on(&v189, 0u64.wrapping_add((v123 as u64))), ix_on(v189, v186), 2);
												v197 = and_r(bsl_r(v190, splat(0u32 as u32), v194), splat(0xffff));
												if v159 {
													v205 = v197;
													v209 = v205;
													break 'b44;
												} else {
													'b50: {
														v207 = any(&v189);
														if v207 {
															v220 = mul_r(splat(2u32 as u32), v186);
															v224 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v220), 4);
															v225 = v224;
															v226 = and_r(v225, splat((2147483647i64 as i32) as u32));
															v227 = add_r(v220, splat(1u32 as u32));
															v231 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v227), 4);
															v232 = v231;
															v236 = bsl_r(v189, ceq_r(orr_r(v226, and_r(v232, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v187);
															v239 = v236;
															break 'b50;
														} else {
															v239 = v187;
															break 'b50;
														}
													}
													v240 = v239;
													v241 = bic_r(v2, v240);
													v244 = bsl_r(v241, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v209 = v244;
													break 'b44;
												}
											}
											'b55: {
												v210 = and_r(v209, splat(0xffff));
												v211 = v210;
												v212 = ((-1i64 as i32) as u16);
												v213 = (v212 as i32);
												v216 = and_r(v187, cne_r(v211, splat(v213 as u32)));
												v217 = and_r(v2, v216);
												v218 = any(&v217);
												if v218 {
													v248 = add64(splat64(v143 as u64), mul64(cat_w(v210, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64)));
													v249 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v217, v210), 8);
													v251 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v217, v210), 8);
													v252 = ceq_r(v249, splat((-1i64 as i32) as u32));
													v255 = orr_r(v252, ceq_r(v251, splat((-1i64 as i32) as u32)));
													v256 = and_r(v217, v255);
													v257 = bic_r(v217, v255);
													v258 = bsl_r(v256, splat(v212 as u32), v210);
													v259 = any(&v257);
													if v259 {
														'b62: {
															v277 = add64(splat64(v141 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
															v279 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v257, v258), 40);
															v280 = and_r(v279, splat(65535u32 as u32));
															v281 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v279.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v283 = mul64(cat_w(v280, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
															v285 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v257, v280), 4);
															v287 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v257, v280), 4);
															v290 = add64(splat64(v14 as u64), mul64(cat_w(v287, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v292 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v257, v280), 4);
															v293 = mul_r(v292, v186);
															v294 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v293.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v295 = and_r(v293, splat(31u32 as u32));
															v299 = lda_u32(add64(v290, mul64(cat_w(v294, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v257);
															v300 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v299.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v295.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
															v303 = cgt_r(add_r(v295, v292), splat(32u32 as u32));
															v304 = and_r(v257, v303);
															v309 = lda_u32(add64(v290, mul64(cat_w(add_r(v294, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v304);
															v313 = bsl_r(v304, orr_r(v300, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v309.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v295).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v300);
															v316 = and_r(v313, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v292.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
															v318 = ceq_r(v285, splat(1u32 as u32));
															v319 = bic_r(v257, v318);
															v321 = and_r(cge_r(v316, v281), splat(1));
															v322 = any(&v319);
															if v322 {
																'b64: {
																	v326 = ceq_r(v285, splat(2u32 as u32));
																	v327 = and_r(v319, v326);
																	v328 = bic_r(v319, v326);
																	v329 = any(&v327);
																	if v329 {
																		v341 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v327, v258), 40);
																		v345 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v341, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v347 = and_r(v316, splat(0xffff));
																		v348 = clt_r(v347, splat(512u32 as u32));
																		v349 = v348;
																		v350 = and_r(v327, v349);
																		v355 = lda_u32(add64(v345, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v347.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v350);
																		v362 = and_r(ceq_r(and_r(v348, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v355.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v347, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
																		v365 = v362;
																		break 'b64;
																	} else {
																		v365 = splat(v38 as u32);
																		break 'b64;
																	}
																}
																v369 = bsl_r(v319, bsl_r(v328, and_r(cne_r(v316, v281), splat(1)), v365), v321);
																v332 = v369;
																break 'b62;
															} else {
																v332 = v321;
																break 'b62;
															}
														}
														v334 = cne_r(v332, R([vdupq_n_u32(0); 4]));
														v335 = bic_r(v257, v334);
														v338 = bsl_r(v257, and_r(bsl_r(v335, v249, v251), splat(0xffff)), v258);
														v262 = v338;
														break 'b55;
													} else {
														v262 = v258;
														break 'b55;
													}
												} else {
													v262 = v210;
													break 'b55;
												}
											}
											'b63: {
												v263 = v262;
												v265 = and_r(v187, cne_r(v263, v211));
												v266 = cne_r(v263, splat(v213 as u32));
												v267 = and_r(v265, v266);
												v271 = and_r(v187, cne_r(v263, v197));
												v272 = and_r(v2, v271);
												v273 = any(&v272);
												if v273 {
													stj_u16(v272, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v262.0[r])))); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v185 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											'b69: {
												v376 = and_r(v187, v266);
												v377 = and_r(v2, v376);
												v378 = bits(&v377) as u32;
												v379 = (v183 | v378);
												v380 = v267;
												v381 = and_r(v2, v380);
												v382 = bits(&v381) as u32;
												v384 = (((v382 as i32)) as u32);
												v385 = (v384.count_ones() as u32);
												v387 = (((v385 as u16)) as u32);
												if ((v387 != 0u32)) {
													'b70: {
														v391 = ceq_r(v93, splat(0u32 as u32));
														v392 = and_r(v2, v391);
														v393 = any(&v392);
														if v393 {
															v396 = { let b = bits(&v392); let x = (v387 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
															v397 = (words4(v396)[first(&v392) & 15] as u32);
															v398 = bsl_r(v392, splat(v397 as u32), splat(0u32 as u32));
															v401 = v398;
															break 'b70;
														} else {
															v401 = splat(0u32 as u32);
															break 'b70;
														}
													}
													v402 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v401.0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
													v408 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v384 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
													v409 = any(&v381);
													if v409 {
														v413 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v381, v262), 1);
														v414 = v413;
														v415 = add_r(v402, v408);
														v418 = add64(splat64(v133 as u64), mul64(cat_w(v415, R([vdupq_n_u32(0); 4])), splat64(16u64 as u64)));
														{ let i = words4(v415); stj_u32(v381, v186, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words4(v415); stj_u16(v381, v262, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words4(v415); stj_u16(v381, v414, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v424 = add64(v418, splat64(8u64 as u64));
														v425 = add64(v424, splat64(0u64 as u64));
														v426 = mul_r(splat(2u32 as u32), v186);
														v430 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v381, v426), 4);
														{ let i = words4(v415); stj_u32(v381, v430, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v432 = add64(v424, splat64(4u64 as u64));
														v433 = add_r(v426, splat(1u32 as u32));
														v437 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v381, v433), 4);
														{ let i = words4(v415); stj_u32(v381, v437, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														break 'b69;
													} else {
														break 'b69;
													}
												} else {
													break 'b69;
												}
											}
											if v178 {
												v441 = v182.wrapping_add(16u32);
												if v178 {
													if ((v441 < 32u32)) {
														(v182, v183) = (v441, v379);
														continue 'l36;
													} else {
														v199 = v379;
														break 'b37;
													}
												} else {
													v199 = v379;
													break 'b37;
												}
											} else {
												v199 = v379;
												break 'b37;
											}
										}
									} else {
										v199 = 0u32;
										break 'b37;
									}
								}
								'b47: {
									v200 = (v199 == 0u32);
									if v200 {
										v449 = ceq_r(v93, splat(0u32 as u32));
										v452 = v449;
										break 'b47;
									} else {
										v452 = splat(if v200 { u32::MAX } else { 0 });
										break 'b47;
									}
								}
								v453 = v452;
								v454 = and_r(v2, v453);
								v455 = any(&v454);
								if v455 {
									v460 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v454); let xs = words4(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v460 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v163 = any(&v2);
						if v163 {
							v467 = v157.wrapping_add(v151);
							if v163 {
								if ((v467 < v153)) {
									v157 = v467;
									continue 'l21;
								} else {
									return;
								}
							} else {
								return;
							}
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn i9dba7304ac74db9f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, a0: u64, a1: u16, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1, k_2, k_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<4>;
	let mut v11: u16;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: i32;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let (_a, _b) = (splat(v17 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v14), 4);
			v38 = v23;
			v40 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v14), 4);
			v58 = v23;
			v60 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v70), 4);
			v75 = v26;
			v76 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v76, bsl_r(v79, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}


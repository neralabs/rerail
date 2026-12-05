//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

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

/// `ch_negates_own`, called.
pub(super) unsafe fn i2d384e18eb01a5f0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<2>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v69: R<2>;
	let mut v99: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = i81aa33c4dfaa890a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v48, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v48, v90, v47);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v99 = if any(&v95) { v49.wrapping_add(1u32) } else { v49 };
					if v96 {
						if ((v99 < v43)) {
							(v46, v47, v48, v49) = (v93, v94, v92, v99);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `named_blocks_named_blocks`'s chunk of every lane.
pub(super) unsafe fn i2d3f1352096b47f5(cx: Cx) {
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
	i578a2f6bcfd72ef2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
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

/// `merge_passes_items_n`, called.
pub(super) unsafe fn i2d73a68135fc0c96(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (((v14 as u64)) as *const u64).read_unaligned();
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v30 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v30 < v28)) {
			v35 = v28;
			break 'b3;
		} else {
			v35 = 0u32;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i2d9f23d9decfe8ea(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `keys_of`, called.
pub(super) unsafe fn i2deba05a353074f0(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: bool;
	let mut v39: bool;
	let mut v36: u32;
	let mut v40: bool;
	let mut v44: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: bool;
	let mut v45: bool;
	let mut v73: bool;
	let mut v110: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v57: u32;
	let mut v69: bool;
	let mut v58: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: bool;
	let mut v130: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v78: u32;
	let mut v93: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v135: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v221: u64;
	let mut v81: bool;
	let mut v94: u64;
	let mut v95: u32;
	let mut v100: u64;
	let mut v101: u32;
	let mut v162: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v189: u64;
	let mut v190: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v205: u32;
	let mut v207: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v235: u32;
	let mut v213: u32;
	let mut v229: u32;
	let mut v230: bool;
	let mut v275: u32;
	let mut v246: u32;
	let mut v247: u32;
	let mut v249: bool;
	let mut v252: bool;
	let mut v253: u32;
	let mut v278: u64;
	let mut v255: u32;
	let mut v259: u32;
	let mut v257: u32;
	let mut v260: u32;
	let mut v265: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31) = (0u32, false);
			'l3: loop {
				'b9: {
					v36 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36 != 8u32)) {
						v44 = v31;
						break 'b9;
					} else {
						'b16: {
							v48 = v22.wrapping_add(56u64);
							v49 = (((v22 as u64)) as *const u32).read_unaligned();
							v53 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v48.wrapping_add((((v49 as u64)).wrapping_mul(32u64))));
							v54 = (v53 == v25);
							v55 = (0u32 < v53);
							if v55 {
								v73 = v54;
								break 'b16;
							} else {
								v73 = v55;
								break 'b16;
							}
						}
						'b31: {
							if v73 {
								v57 = 0u32;
								'l30: loop {
									v58 = (((v22 as u64)) as *const u32).read_unaligned();
									v61 = v48.wrapping_add((((v58 as u64)).wrapping_mul(32u64)));
									v65 = (((v61.wrapping_add((((v57 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v66 = (v65 == v57);
									v67 = any(&v4);
									if v67 {
										v78 = if any(&v4) { v57.wrapping_add(1u32) } else { v57 };
										if v67 {
											'b65: {
												v81 = (v78 < v53);
												if v81 {
													v84 = if any(&v4) { v66 } else { v81 };
													v87 = v84;
													break 'b65;
												} else {
													v87 = v81;
													break 'b65;
												}
											}
											if v87 {
												v57 = v78;
												continue 'l30;
											} else {
												v69 = v66;
												break 'b31;
											}
										} else {
											v69 = v66;
											break 'b31;
										}
									} else {
										v69 = v66;
										break 'b31;
									}
								}
							} else {
								v69 = v54;
								break 'b31;
							}
						}
						'b48: {
							if v31 {
								v93 = v31;
								break 'b48;
							} else {
								v93 = v69;
								break 'b48;
							}
						}
						v94 = v22.wrapping_add(36u64);
						v95 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v94.wrapping_add((((v95 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v100 = v22.wrapping_add(16u64);
						v101 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v22 as u64)) as *mut u32).write_unaligned(v101.wrapping_add(1u32));
						(((v100.wrapping_add((((v101 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v53);
						v44 = v93;
						break 'b9;
					}
				}
				v45 = any(&v4);
				if v45 {
					v110 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v45 {
						if ((v110 < v27)) {
							(v30, v31) = (v110, v44);
							continue 'l3;
						} else {
							v39 = v44;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v39 = false;
			break 'b4;
		}
	}
	v40 = any(&v4);
	if v40 {
		'b19: {
			if ((v25 <= 8u32)) {
				if ((!v39)) {
					'b34: {
						if v40 {
							if ((0u32 < v25)) {
								v130 = 0u32;
								'l42: loop {
									v131 = v22.wrapping_add(56u64);
									v132 = (((v22 as u64)) as *const u32).read_unaligned();
									v135 = v131.wrapping_add((((v132 as u64)).wrapping_mul(32u64)));
									(((v135.wrapping_add((((v130 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v130);
									if v40 {
										v162 = if any(&v4) { v130.wrapping_add(1u32) } else { v130 };
										if v40 {
											if ((v162 < v25)) {
												v130 = v162;
												continue 'l42;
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
						} else {
							break 'b34;
						}
					}
					v141 = v22.wrapping_add(36u64);
					v142 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v141.wrapping_add((((v142 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v147 = v22.wrapping_add(16u64);
					v148 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v148.wrapping_add(1u32));
					(((v147.wrapping_add((((v148 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v126 = (cx.fp as u64).wrapping_add(6660);
			v127 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v126 as u64)) as *mut u32).write_unaligned(v127);
			if v40 {
				if v28 {
					(v170, v171) = (0u32, v8);
					'l43: loop {
						'b59: {
							v176 = (((v21.wrapping_add(((64u32.wrapping_add(v170.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v177 = if any(&v4) { v176 } else { v171 };
							if ((((v177 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v40 {
									v189 = v22.wrapping_add(36u64);
									v190 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v189.wrapping_add((((v190 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v177);
									v195 = v22.wrapping_add(16u64);
									v196 = (((v22 as u64)) as *const u32).read_unaligned();
									v199 = v195.wrapping_add((((v196 as u64)).wrapping_mul(4u64)));
									v200 = v22.wrapping_add(56u64);
									v201 = (((v22 as u64)) as *const u32).read_unaligned();
									v205 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v170, v200.wrapping_add((((v201 as u64)).wrapping_mul(32u64))));
									(((v199 as u64)) as *mut u32).write_unaligned(v205);
									v207 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v207.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v40 {
							v213 = if any(&v4) { v170.wrapping_add(1u32) } else { v170 };
							if v40 {
								if ((v213 < v27)) {
									(v170, v171) = (v213, v177);
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v40 {
			'b64: {
				v221 = (cx.fp as u64).wrapping_add(6668);
				(((v221 as u64)) as *mut u32).write_unaligned(0u32);
				if v40 {
					if v28 {
						(v225, v226, v227) = (0u32, v8, v8);
						'l70: loop {
							'b82: {
								v229 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v230 = (v229 != 0u32);
								if v230 {
									v246 = (((v21.wrapping_add(((64u32.wrapping_add(v225.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v247 = if any(&v4) { v246 } else { v226 };
									v249 = if any(&v4) { ((v247 == 32u32)) } else { v230 };
									(v252, v253) = (v249, v247);
									break 'b82;
								} else {
									(v252, v253) = (v230, v226);
									break 'b82;
								}
							}
							'b85: {
								if v252 {
									v255 = if any(&v4) { 1u32 } else { v227 };
									v259 = v255;
									break 'b85;
								} else {
									v257 = if any(&v4) { 0u32 } else { v227 };
									v259 = v257;
									break 'b85;
								}
							}
							v260 = (((v221 as u64)) as *const u32).read_unaligned();
							(((v221 as u64)) as *mut u32).write_unaligned(v260.wrapping_add(v259));
							if v40 {
								v265 = if any(&v4) { v225.wrapping_add(1u32) } else { v225 };
								if v40 {
									if ((v265 < v27)) {
										(v225, v226, v227) = (v265, v253, v259);
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v232 = (cx.fp as u64).wrapping_add(6664);
				v233 = (((v221 as u64)) as *const u32).read_unaligned();
				v235 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v235 == 3u32)) {
					v275 = v25;
					break 'b79;
				} else {
					v275 = 0u32;
					break 'b79;
				}
			}
			(((v232 as u64)) as *mut u32).write_unaligned(v233.wrapping_add(v275));
			v278 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v278 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe fn i2e7e34ab282440fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i574d0f52a8d5489e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `semi_change_clear`'s chunk of every lane.
pub(super) unsafe fn i2eb44cbe3b23a67d(cx: Cx) {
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
	i884aff777726dabf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_header_items_inner`, called.
pub(super) unsafe fn i2ec8dbe245e020e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `clif_f17_cell`, called.
pub(super) unsafe fn i2ecb6c58c96045f5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b3: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v12 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words2(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `rl_find`, called.
pub(super) unsafe fn i2ecbc90d00634f07(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 2]);
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (0u32, v6, v7, v6);
					'l6: loop {
						'b10: {
							v31 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = orr_r(v23, v1);
								(v44, v45) = (v41, v21);
								break 'b10;
							} else {
								(v44, v45) = (v23, v22);
								break 'b10;
							}
						}
						v46 = bic_r(v1, v44);
						v47 = any(&v46);
						if v47 {
							v50 = if any(&v46) { v21.wrapping_add(1u32) } else { v21 };
							if v47 {
								v53 = (((v15 as u64)) as *const u32).read_unaligned();
								v54 = if any(&v46) { v53 } else { v24 };
								if ((v50 < v54)) {
									(v21, v22, v23, v24) = (v50, v45, v44, v54);
									continue 'l6;
								} else {
									(v34, v35) = (v44, v45);
									break 'b7;
								}
							} else {
								(v34, v35) = (v44, v45);
								break 'b7;
							}
						} else {
							(v34, v35) = (v44, v45);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v7, v6);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `phase_encplan`, called.
pub(super) unsafe fn i2f11b958ef2a5263(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v264: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v207: R<2>;
	let mut v293: R<2>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u64;
	let mut v313: R<2>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v323: R<2>;
	let mut v324: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v338: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v342: R<2>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v402: u32;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v230: u32;
	let mut v345: u32;
	let mut v421: u64;
	let mut v422: i64;
	let mut v423: i64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v350: R<2>;
	let mut v427: i64;
	let mut v428: u64;
	let mut v429: i64;
	let mut v496: bool;
	let mut v811: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: u64;
	let mut v833: u64;
	let mut v834: u32;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v840: u32;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: u64;
	let mut v855: u64;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: bool;
	let mut v221: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v435: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u32;
	let mut v458: R<2>;
	let mut v459: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u32;
	let mut v769: R<2>;
	let mut v773: R<2>;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v814: u32;
	let mut v866: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v868: bool;
	let mut v360: R<2>;
	let mut v498: R<4>;
	let mut v508: R<4>;
	let mut v500: u64;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: u64;
	let mut v506: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v876: R<2>;
	let mut v878: u32;
	let mut v882: R<2>;
	let mut v883: u32;
	let mut v891: u64;
	let mut v893: u32;
	let mut v894: bool;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: bool;
	let mut v797: u32;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v936: R<2>;
	let mut v898: R<2>;
	let mut v513: bool;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v939: u32;
	let mut v901: R<2>;
	let mut v903: R<2>;
	let mut v905: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v908: u32;
	let mut v915: R<2>;
	let mut v916: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v932: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<4>;
	let mut v523: R<4>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v555: R<2>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v559: R<2>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v569: bool;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v677: u64;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v691: R<2>;
	let mut v692: u32;
	let mut v700: u64;
	let mut v703: u64;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<4>;
	let mut v708: bool;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v640: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v722: R<2>;
	let mut v723: u32;
	let mut v731: u64;
	let mut v733: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: R<2>;
	let mut v600: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v606: u64;
	let mut v609: u64;
	let mut v613: u32;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v643: u32;
	let mut v740: bool;
	let mut v741: u64;
	let mut v742: u64;
	let mut v617: R<4>;
	let mut v627: R<4>;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v622: u64;
	let mut v625: R<4>;
	let mut v748: R<2>;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: u32;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v765: u32;
	let mut v766: R<2>;
	let mut v628: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v636: R<2>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i2f337d7d7d773f70(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v221 = if any(&v217) { v172.wrapping_add(1u32) } else { v172 };
								if v218 {
									if ((v221 < v61)) {
										(v172, v173) = (v221, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v230 = if any(&v208) { v153.wrapping_add(1u32) } else { v153 };
					if v209 {
						if ((v230 < v59)) {
							(v153, v154) = (v230, v207);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v261 = add_r(splat(v140 as u32), mul_r(v239, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b46: {
								v293 = add_r(splat(v55 as u32), v239);
								v294 = (cx.fp as u64).wrapping_add(13568);
								v295 = (cx.fp as u64).wrapping_add(57344);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v297 = (cx.fp as u64).wrapping_add(57384);
								v298 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v299 = (cx.fp as u64).wrapping_add(57440);
								v300 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v307 = bsl_r(v238, add_r(splat(v298 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v300 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v240);
								v308 = (words2(v307)[first(&v238) & 7] as u32);
								v309 = (cx.fp as u64).wrapping_add(17664);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v308);
								v311 = (cx.fp as u64).wrapping_add(60928);
								if any(&v238) { core::ptr::copy((v311 as u64) as *const u8, (v309 as u64) as *mut u8, 88); }
								v313 = add_r(splat(v59 as u32), v293);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v315 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v316 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = bsl_r(v238, add_r(splat(v315 as u32), mul_r(add_r(mul_r(add_r(mul_r(v313, splat(v316 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v241);
								v324 = (words2(v323)[first(&v238) & 7] as u32);
								v328 = (((base_on(&v238, (v51.wrapping_add(((v324.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (cx.fp as u64).wrapping_add(15616);
								i0582cd0c291f06a2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v309, v328);
								v331 = (cx.fp as u64).wrapping_add(80896);
								if any(&v238) { core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64); }
								if any(&v238) { core::ptr::copy((v329 as u64) as *const u8, (v294 as u64) as *mut u8, 64); }
								v334 = add_r(v261, splat(8u32 as u32));
								v335 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v335 == 5u32)) {
									v340 = bsl_r(v238, splat(2u32 as u32), v242);
									v344 = v340;
									break 'b46;
								} else {
									v342 = bsl_r(v238, splat(0u32 as u32), v242);
									v344 = v342;
									break 'b46;
								}
							}
							'b67: {
								v345 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v345 == 5u32)) {
									v348 = bsl_r(v238, v293, v243);
									v352 = v348;
									break 'b67;
								} else {
									v350 = bsl_r(v238, splat(0u32 as u32), v243);
									v352 = v350;
									break 'b67;
								}
							}
							v353 = (words2(v334)[first(&v238) & 7] as u32);
							v354 = (words2(v344)[first(&v238) & 7] as u32);
							v355 = (words2(v239)[first(&v238) & 7] as u32);
							v356 = (words2(v352)[first(&v238) & 7] as u32);
							v357 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a1, v50, v353, v294, v354, v355, v356, 0u32, a2);
							if ((!v357)) {
								v360 = orr_r(v244, v238);
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v360, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						} else {
							v338 = any(&v238);
							if v338 {
								'b59: {
									v363 = (cx.fp as u64).wrapping_add(13312);
									v364 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v366 = (cx.fp as u64).wrapping_add(57384);
									v367 = (((v366 as u64)) as *const u32).read_unaligned();
									v368 = (cx.fp as u64).wrapping_add(57440);
									v369 = (((v368 as u64)) as *const u32).read_unaligned();
									v376 = bsl_r(v238, add_r(splat(v367 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v369 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v245);
									v377 = (words2(v376)[first(&v238) & 7] as u32);
									v378 = (cx.fp as u64).wrapping_add(67840);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v51, v377);
									v380 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
									v382 = (cx.fp as u64).wrapping_add(59904);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v378, 4294967295u32);
									v384 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
									v386 = (cx.fp as u64).wrapping_add(57856);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v382);
									v388 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v390 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
									v392 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v390 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									core::ptr::copy((v392 as u64) as *const u8, (v363 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v363 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
									v397 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v363 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
									v399 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v401 = (((v366 as u64)) as *const u32).read_unaligned();
									v402 = (((v368 as u64)) as *const u32).read_unaligned();
									v409 = bsl_r(v238, add_r(splat(v401 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v402 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v246);
									v410 = (words2(v409)[first(&v238) & 7] as u32);
									v411 = (cx.fp as u64).wrapping_add(25344);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v410);
									v413 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 88);
									core::ptr::copy((v411 as u64) as *const u8, (v399 as u64) as *mut u8, 88);
									v416 = (words2(v239)[first(&v238) & 7] as u32);
									v417 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v49, v59, v416);
									if ((v63 > 16u32)) {
										v421 = (cx.fp as u64).wrapping_add(22536);
										v422 = (((v421 as u64)) as *const i64).read_unaligned();
										v423 = (((v399 as u64)) as *const i64).read_unaligned();
										if ((v422 >= v423)) {
											v427 = (((v421 as u64)) as *const i64).read_unaligned();
											v428 = (v427 as u64);
											v429 = (((v399 as u64)) as *const i64).read_unaligned();
											if ((v428.wrapping_sub(((v429 as u64))) >= 262144u64)) {
												'b91: {
													v435 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v435 as u64) as *mut u8, 0, 12);
													(((v435 as u64)) as *mut u32).write_unaligned(1u32);
													v438 = (cx.fp as u64).wrapping_add(28932);
													(((v438 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(28936);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v442 as u64) as *mut u8, 0, 12);
													(((v442 as u64)) as *mut u32).write_unaligned(3u32);
													v445 = (cx.fp as u64).wrapping_add(29444);
													(((v445 as u64)) as *mut u32).write_unaligned(4u32);
													v447 = (cx.fp as u64).wrapping_add(29448);
													(((v447 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v450 = (((v366 as u64)) as *const u32).read_unaligned();
													v451 = (((v368 as u64)) as *const u32).read_unaligned();
													v458 = bsl_r(v238, add_r(splat(v450 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v451 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v247);
													v459 = (words2(v458)[first(&v238) & 7] as u32);
													v460 = (cx.fp as u64).wrapping_add(40192);
													i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, 0u32, v63, v459);
													v462 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v462 as u64) as *const u8, (v460 as u64) as *mut u8, 88);
													v464 = (cx.fp as u64).wrapping_add(32256);
													i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v460, 4294967295u32);
													v466 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v466 as u64) as *const u8, (v464 as u64) as *mut u8, 248);
													v468 = (cx.fp as u64).wrapping_add(30208);
													id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v464);
													v470 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v470 as u64) as *const u8, (v468 as u64) as *mut u8, 64);
													v472 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v468 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
													v474 = (((v472 as u64)) as *const u32).read_unaligned();
													if ((v474 == 0u32)) {
														v498 = bsl_w(v238, splat64(0u64 as u64), v248);
														v508 = v498;
														break 'b91;
													} else {
														v500 = (cx.fp as u64).wrapping_add(57392);
														v501 = (((v500 as u64)) as *const u64).read_unaligned();
														v502 = (cx.fp as u64).wrapping_add(57400);
														v503 = (((v502 as u64)) as *const u64).read_unaligned();
														v506 = bsl_w(v238, splat64(8u64.wrapping_mul(v501.wrapping_add(v503)) as u64), v248);
														v508 = v506;
														break 'b91;
													}
												}
												'b105: {
													v509 = bsl_w(v238, v508, v249);
													v510 = add64(v509, splat64(128u64 as u64));
													v511 = (v417 != 0u32);
													if v511 {
														v513 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, v63);
														v514 = bsl_r(v238, splat(if v513 { u32::MAX } else { 0 }), splat(if v511 { u32::MAX } else { 0 }));
														v517 = v514;
														break 'b105;
													} else {
														v517 = splat(if v511 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v338 {
														(v519, v520, v521, v522, v523, v524, v525) = (v238, splat(0u32 as u32), v250, v251, v252, v510, splat(3u32 as u32));
														'l112: loop {
															'b119: {
																v526 = cgt_r(v520, splat(0u32 as u32));
																v528 = and_r(v526, splat(if ((v417 == 0u32)) { u32::MAX } else { 0 }));
																v529 = ceq_r(v520, splat(1u32 as u32));
																v534 = orr_r(v528, and_r(and_r(v529, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), v517));
																v535 = and_r(v519, v534);
																v536 = bic_r(v519, v535);
																v537 = bic_r(v536, v244);
																v538 = any(&v537);
																if v538 {
																	v550 = mul64(cat_w(v520, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v552 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v537, v520), 4);
																	(v563, v564, v565, v566, v567, v568) = (v537, v552, v521, v522, v523, splat64(0u64 as u64));
																	'l118: loop {
																		'b130: {
																			v569 = any(&v563);
																			if v569 {
																				v583 = ld_u32((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v563, v520), 4);
																				v585 = clt_r(v564, v583);
																				v586 = and_r(v563, v585);
																				v587 = any(&v586);
																				if v587 {
																					'b140: {
																						core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																						v591 = (((v366 as u64)) as *const u32).read_unaligned();
																						v592 = (((v368 as u64)) as *const u32).read_unaligned();
																						v599 = bsl_r(v586, add_r(splat(v591 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v592 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v564), splat(128u32 as u32))), v565);
																						v600 = (words2(v599)[first(&v586) & 7] as u32);
																						v601 = (cx.fp as u64).wrapping_add(54016);
																						v602 = (words2(v239)[first(&v586) & 7] as u32);
																						v603 = (words2(v564)[first(&v586) & 7] as u32);
																						i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, a0, v602, v603, v63, v600);
																						core::ptr::copy((v462 as u64) as *const u8, (v601 as u64) as *mut u8, 88);
																						v606 = (cx.fp as u64).wrapping_add(46080);
																						i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v601, 4294967295u32);
																						core::ptr::copy((v466 as u64) as *const u8, (v606 as u64) as *mut u8, 248);
																						v609 = (cx.fp as u64).wrapping_add(44032);
																						id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v606);
																						core::ptr::copy((v470 as u64) as *const u8, (v609 as u64) as *mut u8, 64);
																						core::ptr::copy((v609 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
																						v613 = (((v472 as u64)) as *const u32).read_unaligned();
																						if ((v613 == 0u32)) {
																							v617 = bsl_w(v586, splat64(0u64 as u64), v566);
																							v627 = v617;
																							break 'b140;
																						} else {
																							v619 = (cx.fp as u64).wrapping_add(57392);
																							v620 = (((v619 as u64)) as *const u64).read_unaligned();
																							v621 = (cx.fp as u64).wrapping_add(57400);
																							v622 = (((v621 as u64)) as *const u64).read_unaligned();
																							v625 = bsl_w(v586, splat64(8u64.wrapping_mul(v620.wrapping_add(v622)) as u64), v566);
																							v627 = v625;
																							break 'b140;
																						}
																					}
																					v628 = bsl_w(v586, v627, v567);
																					v631 = bsl_w(v586, add64(v568, add64(v628, splat64(128u64 as u64))), v568);
																					v632 = bic_r(v586, v244);
																					v633 = any(&v632);
																					if v633 {
																						v636 = bsl_r(v632, add_r(v564, splat(1u32 as u32)), v564);
																						(v563, v564, v565, v566, v567, v568) = (v632, v636, v599, v627, v628, v631);
																						continue 'l118;
																					} else {
																						(v571, v572, v573, v574) = (v631, v599, v627, v628);
																						break 'b130;
																					}
																				} else {
																					(v571, v572, v573, v574) = (v568, v565, v566, v567);
																					break 'b130;
																				}
																			} else {
																				(v571, v572, v573, v574) = (v568, v565, v566, v567);
																				break 'b130;
																			}
																		}
																		v575 = bic_r(v537, v244);
																		v577 = lt64(v571, v524);
																		v578 = and_r(v575, v577);
																		v579 = bsl_w(v578, v571, v524);
																		v580 = bsl_r(v578, v520, v525);
																		(v555, v556, v557, v558, v559) = (v572, v573, v574, v579, v580);
																		break 'b119;
																	}
																} else {
																	(v555, v556, v557, v558, v559) = (v521, v522, v523, v524, v525);
																	break 'b119;
																}
															}
															v560 = bic_r(v519, v244);
															v561 = any(&v560);
															if v561 {
																v640 = bsl_r(v560, add_r(v520, splat(1u32 as u32)), v520);
																if v561 {
																	v643 = (words2(v640)[first(&v560) & 7] as u32);
																	if ((v643 < 3u32)) {
																		(v519, v520, v521, v522, v523, v524, v525) = (v560, v640, v555, v556, v557, v558, v559);
																		continue 'l112;
																	} else {
																		(v540, v541, v542, v543) = (v559, v555, v556, v557);
																		break 'b113;
																	}
																} else {
																	(v540, v541, v542, v543) = (v559, v555, v556, v557);
																	break 'b113;
																}
															} else {
																(v540, v541, v542, v543) = (v559, v555, v556, v557);
																break 'b113;
															}
														}
													} else {
														(v540, v541, v542, v543) = (splat(3u32 as u32), v250, v251, v252);
														break 'b113;
													}
												}
												v544 = bic_r(v238, v244);
												v545 = any(&v544);
												if v545 {
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v650 = (((v366 as u64)) as *const u32).read_unaligned();
													v651 = (((v368 as u64)) as *const u32).read_unaligned();
													v658 = bsl_r(v544, add_r(splat(v650 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v651 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
													v659 = (words2(v658)[first(&v544) & 7] as u32);
													v663 = (((v51.wrapping_add(((v659.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v664 = (v663 != 0u32);
													v665 = clt_r(v540, splat(3u32 as u32));
													v666 = ceq_r(v540, splat(1u32 as u32));
													v672 = and_r(v665, ceq_r(and_r(and_r(v666, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), splat(if v664 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v673 = and_r(v544, v672);
													v674 = any(&v673);
													if v674 {
														'b133: {
															v677 = (cx.fp as u64).wrapping_add(43520);
															v680 = add64(splat64(v435 as u64), mul64(cat_w(v540, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v681 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
															v683 = (((v366 as u64)) as *const u32).read_unaligned();
															v684 = (((v368 as u64)) as *const u32).read_unaligned();
															v691 = bsl_r(v673, add_r(splat(v683 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v684 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v681), splat(128u32 as u32))), v254);
															v692 = (words2(v691)[first(&v673) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v51, v692);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
															i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v378, 4294967295u32);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
															id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v382);
															core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
															v700 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v390 as u64) as *const u8, (v700 as u64) as *mut u8, 64);
															core::ptr::copy((v700 as u64) as *const u8, (v677 as u64) as *mut u8, 64);
															v703 = (cx.fp as u64).wrapping_add(47616);
															v704 = v666;
															v705 = and_r(v673, v704);
															v706 = bic_r(v673, v704);
															v707 = bsl_w(v705, splat64(v677 as u64), v255);
															v708 = any(&v706);
															if v708 {
																v711 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v706, v540), 4);
																v712 = add_r(v711, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																v714 = (((v366 as u64)) as *const u32).read_unaligned();
																v715 = (((v368 as u64)) as *const u32).read_unaligned();
																v722 = bsl_r(v706, add_r(splat(v714 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v715 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v712), splat(128u32 as u32))), v256);
																v723 = (words2(v722)[first(&v706) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v51, v723);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
																i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v378, 4294967295u32);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
																id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v382);
																core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
																v731 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v390 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
																v733 = bsl_w(v706, splat64(v731 as u64), v707);
																(v736, v737) = (v733, v722);
																break 'b133;
															} else {
																(v736, v737) = (v707, v256);
																break 'b133;
															}
														}
														{ let f = l64(v736); core::ptr::copy(f[first(&v673) & 7] as *const u8, (v703 as u64) as *mut u8, 64); }
														v740 = (words2(cne_r(v540, splat(1u32 as u32)))[first(&v673) & 7] != 0);
														v741 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v677, v703, v740);
														v742 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v363, v363, false);
														if ((v741 < v742)) {
															core::ptr::copy((v677 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
															core::ptr::copy((v703 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
															v748 = bsl_r(v706, splat(18u32 as u32), bsl_r(v705, splat(0u32 as u32), v257));
															v749 = (words2(v748)[first(&v673) & 7] as u32);
															v750 = bsl_r(v673, splat(v749 as u32), splat(0u32 as u32));
															v752 = ceq_r(v540, splat(0u32 as u32));
															v753 = and_r(v673, v752);
															v754 = bic_r(v673, v752);
															v756 = bsl_r(v754, splat(1u32 as u32), bsl_r(v753, splat(0u32 as u32), v258));
															v757 = (words2(v756)[first(&v673) & 7] as u32);
															v758 = bsl_r(v673, splat(v757 as u32), splat(0u32 as u32));
															v759 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															v760 = bsl_r(v673, v759, splat(0u32 as u32));
															v761 = bsl_r(v705, splat(0u32 as u32), v259);
															v762 = ld_u32(base_on(&v706, 0u64.wrapping_add((v435 as u64))), ix_on(v706, v540), 4);
															v764 = bsl_r(v706, add_r(v762, splat(1u32 as u32)), v761);
															v765 = (words2(v764)[first(&v673) & 7] as u32);
															v766 = bsl_r(v673, splat(v765 as u32), splat(0u32 as u32));
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, v750, v758, v760, v766, v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v748, v756, v764);
															break 'b59;
														} else {
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v257, v258, v259);
															break 'b59;
														}
													} else {
														(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v254, v255, v256, v257, v258, v259);
														break 'b59;
													}
												} else {
													(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v253, v254, v255, v256, v257, v258, v259);
													break 'b59;
												}
											} else {
												(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
												break 'b59;
											}
										} else {
											(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
											break 'b59;
										}
									} else {
										(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
										break 'b59;
									}
								}
								v496 = any(&v478);
								if v496 {
									v769 = add_r(v261, splat(0u32 as u32));
									{ let i = words2(v769); stj_u32(v478, v479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v773 = add_r(v261, splat(4u32 as u32));
									{ let i = words2(v773); stj_u32(v478, v480, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v778 = (words2(add_r(v261, splat(8u32 as u32)))[first(&v478) & 7] as u32);
									v779 = (words2(v239)[first(&v478) & 7] as u32);
									v780 = (words2(v481)[first(&v478) & 7] as u32);
									v781 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v478, a1, v50, v778, v395, 0u32, v779, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 2]));
									v784 = and_r(v478, v783);
									v785 = orr_r(v244, v784);
									v786 = bic_r(v478, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v479, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v797 = (words2(add_r(v261, splat(72u32 as u32)))[first(&v792) & 7] as u32);
												v798 = (words2(v239)[first(&v792) & 7] as u32);
												v799 = (words2(v482)[first(&v792) & 7] as u32);
												v800 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v797, v397, 0u32, v798, v799, 0u32, a2);
												v802 = bsl_r(v792, ceq_r(v800, R([vdupq_n_u32(0); 2])), v790);
												v805 = v802;
												break 'b100;
											} else {
												v805 = v790;
												break 'b100;
											}
										}
										v806 = v805;
										v807 = and_r(v786, v806);
										v808 = orr_r(v785, v807);
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v808, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									} else {
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v785, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									}
								} else {
									(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
									break 'b49;
								}
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						}
					}
					v290 = bic_r(v238, v270);
					v291 = any(&v290);
					if v291 {
						v811 = bsl_r(v290, add_r(v239, splat(1u32 as u32)), v239);
						if v291 {
							v814 = (words2(v811)[first(&v290) & 7] as u32);
							if ((v814 < v59)) {
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v290, v811, v271, v272, v273, v274, v270, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289);
								continue 'l18;
							} else {
								v264 = v270;
								break 'b19;
							}
						} else {
							v264 = v270;
							break 'b19;
						}
					} else {
						v264 = v270;
						break 'b19;
					}
				}
			} else {
				v264 = v20;
				break 'b19;
			}
		}
		v265 = bic_r(v9, v264);
		v266 = any(&v265);
		if v266 {
			if v266 {
				if v73 {
					(v822, v823, v824, v825, v826, v827) = (v265, splat(0u32 as u32), splat(v19 as u32), v264, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v829 = add_r(splat(v150 as u32), mul_r(v823, splat(200u32 as u32)));
							v830 = add_r(v829, splat(8u32 as u32));
							v831 = (cx.fp as u64).wrapping_add(57344);
							if any(&v822) { core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104); }
							v833 = (cx.fp as u64).wrapping_add(57392);
							v834 = (((base_on(&v822, (v833 as u64)) as u64)) as *const u32).read_unaligned();
							v835 = mul_r(splat(2u32 as u32), v823);
							v839 = bsl_r(v822, add_r(splat(v834 as u32), mul_r(add_r(v835, splat(0u32 as u32)), splat(128u32 as u32))), v824);
							v840 = (words2(v839)[first(&v822) & 7] as u32);
							v841 = (cx.fp as u64).wrapping_add(67840);
							i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v840);
							v843 = (cx.fp as u64).wrapping_add(76288);
							if any(&v822) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88); }
							v845 = (cx.fp as u64).wrapping_add(59904);
							i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
							v847 = (cx.fp as u64).wrapping_add(88064);
							if any(&v822) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248); }
							v849 = (cx.fp as u64).wrapping_add(57856);
							id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
							v851 = (cx.fp as u64).wrapping_add(85504);
							if any(&v822) { core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v853 = (cx.fp as u64).wrapping_add(70656);
							if any(&v822) { core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64); }
							v855 = (cx.fp as u64).wrapping_add(13312);
							if any(&v822) { core::ptr::copy((v853 as u64) as *const u8, (v855 as u64) as *mut u8, 64); }
							v857 = (words2(v830)[first(&v822) & 7] as u32);
							v858 = (words2(v823)[first(&v822) & 7] as u32);
							v859 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v857, v855, 1u32, v858, 0u32, 0u32, a2);
							if ((!v859)) {
								v866 = orr_r(v825, v822);
								(v870, v871, v872) = (v866, v826, v827);
								break 'b86;
							} else {
								v868 = any(&v822);
								if v868 {
									v876 = add_r(v829, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
									v878 = (((v833 as u64)) as *const u32).read_unaligned();
									v882 = bsl_r(v822, add_r(splat(v878 as u32), mul_r(add_r(v835, splat(1u32 as u32)), splat(128u32 as u32))), v826);
									v883 = (words2(v882)[first(&v822) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v883);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
									core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
									v891 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v853 as u64) as *const u8, (v891 as u64) as *mut u8, 64);
									v893 = (words2(v876)[first(&v822) & 7] as u32);
									v894 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v893, v891, 1u32, v858, 1u32, 0u32, a2);
									if ((!v894)) {
										v898 = orr_r(v825, v822);
										(v870, v871, v872) = (v898, v882, v827);
										break 'b86;
									} else {
										if v868 {
											v901 = add_r(v829, splat(136u32 as u32));
											v903 = add_r(splat(v59.wrapping_add(v65) as u32), v823);
											core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
											v905 = (cx.fp as u64).wrapping_add(57384);
											v906 = (((v905 as u64)) as *const u32).read_unaligned();
											v907 = (cx.fp as u64).wrapping_add(57440);
											v908 = (((v907 as u64)) as *const u32).read_unaligned();
											v915 = bsl_r(v822, add_r(splat(v906 as u32), mul_r(add_r(mul_r(add_r(mul_r(v903, splat(v908 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v827);
											v916 = (words2(v915)[first(&v822) & 7] as u32);
											i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v916);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
											i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
											id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
											core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
											v924 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v853 as u64) as *const u8, (v924 as u64) as *mut u8, 64);
											v926 = (words2(v901)[first(&v822) & 7] as u32);
											v927 = (words2(v903)[first(&v822) & 7] as u32);
											v928 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v926, v924, 0u32, v927, 0u32, 0u32, a2);
											if ((!v928)) {
												v932 = orr_r(v825, v822);
												(v870, v871, v872) = (v932, v882, v915);
												break 'b86;
											} else {
												(v870, v871, v872) = (v825, v882, v915);
												break 'b86;
											}
										} else {
											(v870, v871, v872) = (v825, v882, v827);
											break 'b86;
										}
									}
								} else {
									(v870, v871, v872) = (v825, v826, v827);
									break 'b86;
								}
							}
						}
						v873 = bic_r(v822, v870);
						v874 = any(&v873);
						if v874 {
							v936 = bsl_r(v873, add_r(v823, splat(1u32 as u32)), v823);
							if v874 {
								v939 = (words2(v936)[first(&v873) & 7] as u32);
								if ((v939 < v55)) {
									(v822, v823, v824, v825, v826, v827) = (v873, v936, v839, v870, v871, v872);
									continue 'l62;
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

/// `enc_join`, called.
pub(super) unsafe fn i2f337d7d7d773f70(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v33: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: i64;
	let mut v45: u64;
	let mut v46: i64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v84: bool;
	let mut v90: u32;
	let mut v205: i64;
	let mut v203: i64;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: i64;
	let mut v207: u64;
	let mut v142: i64;
	let mut v140: i64;
	let mut v215: i64;
	let mut v210: i64;
	let mut v212: i64;
	let mut v213: i64;
	let mut v144: i64;
	let mut v218: u64;
	let mut v219: i64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: i64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: i64;
	let mut v252: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v267: u64;
	let mut v268: i64;
	let mut v272: u64;
	let mut v273: i64;
	let mut v277: u64;
	let mut v278: i64;
	let mut v282: u64;
	let mut v150: i64;
	let mut v148: i64;
	let mut v286: u32;
	let mut v152: i64;
	let mut v158: i64;
	let mut v156: i64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v190: bool;
	let mut v188: bool;
	let mut v191: bool;
	let mut v193: u32;
	'b4: {
		v4 = k;
		v33 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(12800);
		(((v40 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v42 = (cx.fp as u64).wrapping_add(12808);
		v43 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v42 as u64)) as *mut i64).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(12816);
		v46 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v45 as u64)) as *mut i64).write_unaligned(v46);
		v48 = v40.wrapping_add(40u64);
		v49 = (cx.fp as u64).wrapping_add(20992);
		(((v49 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v52 = (cx.fp as u64).wrapping_add(21000);
		(((v52 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v54 = (cx.fp as u64).wrapping_add(21504);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v56 = (cx.fp as u64).wrapping_add(15616);
		core::ptr::copy((v54 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		core::ptr::copy((v56 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v59 = v40.wrapping_add(56u64);
		(((v49 as u64)) as *mut u64).write_unaligned(0u64);
		(((v52 as u64)) as *mut i64).write_unaligned(v43);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v63 = (cx.fp as u64).wrapping_add(16128);
		core::ptr::copy((v54 as u64) as *const u8, (v63 as u64) as *mut u8, 16);
		core::ptr::copy((v63 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
		v66 = (cx.fp as u64).wrapping_add(12872);
		(((v66 as u64)) as *mut u64).write_unaligned(0u64);
		v68 = (cx.fp as u64).wrapping_add(12880);
		(((v68 as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (cx.fp as u64).wrapping_add(12884);
		(((v70 as u64)) as *mut u32).write_unaligned(v35);
		if ((0u32 < v35)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v37.wrapping_add(v74.wrapping_mul(v39));
					v79 = v35.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v33.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v33.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64).wrapping_add(18176);
					v102 = (((v33.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64).wrapping_add(18184);
					v108 = (((v33.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64).wrapping_add(18688);
					v114 = (((v33.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64).wrapping_add(18696);
					v120 = (((v33.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v33.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v33.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v128 as u64)) as *mut u64).write_unaligned(v129);
					v133 = v33.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v133 as u64)) as *mut u32).write_unaligned(v134);
					v136 = (((v40 as u64)) as *const i64).read_unaligned();
					if ((v93 < v136)) {
						v142 = v93;
						break 'b15;
					} else {
						v140 = (((v40 as u64)) as *const i64).read_unaligned();
						v142 = v140;
						break 'b15;
					}
				}
				'b21: {
					(((v40 as u64)) as *mut i64).write_unaligned(v142);
					v144 = (((v42 as u64)) as *const i64).read_unaligned();
					if ((v97 > v144)) {
						v150 = v97;
						break 'b21;
					} else {
						v148 = (((v42 as u64)) as *const i64).read_unaligned();
						v150 = v148;
						break 'b21;
					}
				}
				'b25: {
					(((v42 as u64)) as *mut i64).write_unaligned(v150);
					v152 = (((v45 as u64)) as *const i64).read_unaligned();
					if ((v93 > v152)) {
						v158 = v93;
						break 'b25;
					} else {
						v156 = (((v45 as u64)) as *const i64).read_unaligned();
						v158 = v156;
						break 'b25;
					}
				}
				'b28: {
					(((v45 as u64)) as *mut i64).write_unaligned(v158);
					v160 = (cx.fp as u64).wrapping_add(19456);
					if57421571a470243(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v48, v98);
					v162 = (cx.fp as u64).wrapping_add(22528);
					core::ptr::copy((v162 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
					core::ptr::copy((v160 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
					v165 = (cx.fp as u64).wrapping_add(19968);
					i974c0c5897beef13(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v59, v110);
					core::ptr::copy((v162 as u64) as *const u8, (v165 as u64) as *mut u8, 16);
					core::ptr::copy((v165 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
					v169 = (v125 & 65535u32);
					v170 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v68 as u64)) as *mut u32).write_unaligned(v170.wrapping_add(v169));
					v173 = (v90 as u64);
					v174 = (v97 as u64);
					v177 = (v174.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v181 = v173.wrapping_mul(((64u32.wrapping_sub(((v177 as u32))) as u64)));
					v182 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v66 as u64)) as *mut u64).write_unaligned(v182.wrapping_add(v181));
					if v75 {
						v190 = v75;
						break 'b28;
					} else {
						v188 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v190 = v188;
						break 'b28;
					}
				}
				v191 = any(&v4);
				if v191 {
					v193 = v74.wrapping_add(1u32);
					if v191 {
						if ((v193.wrapping_mul(128u32) < v35)) {
							(v74, v75) = (v193, v190);
							continue 'l3;
						} else {
							v82 = v190;
							break 'b4;
						}
					} else {
						v82 = v190;
						break 'b4;
					}
				} else {
					v82 = v190;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = (cx.fp as u64).wrapping_add(12824);
		v84 = (v35 == 0u32);
		if v84 {
			v205 = (0i64 as i64);
			break 'b10;
		} else {
			v203 = iaeace452ddbdfa35(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, 0u32);
			v205 = v203;
			break 'b10;
		}
	}
	'b16: {
		(((v83 as u64)) as *mut i64).write_unaligned(v205);
		v207 = (cx.fp as u64).wrapping_add(12832);
		if v84 {
			v215 = (0i64 as i64);
			break 'b16;
		} else {
			v210 = (((v83 as u64)) as *const i64).read_unaligned();
			v212 = iaeace452ddbdfa35(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, v35.wrapping_sub(1u32));
			v213 = ib1123b0d95e2f0a9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v210, v212, v35);
			v215 = v213;
			break 'b16;
		}
	}
	'b22: {
		(((v207 as u64)) as *mut i64).write_unaligned(v215);
		v218 = v33.wrapping_add(((a2 as u64)));
		v219 = (((v40 as u64)) as *const i64).read_unaligned();
		(((v218 as u64)) as *mut i64).write_unaligned(v219);
		v223 = v33.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v224 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v223 as u64)) as *mut i64).write_unaligned(v224);
		v228 = v33.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v229 = (cx.fp as u64).wrapping_add(12840);
		v230 = (((v229 as u64)) as *const u64).read_unaligned();
		(((v228 as u64)) as *mut u64).write_unaligned(v230);
		v234 = v33.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v235 = (cx.fp as u64).wrapping_add(12848);
		v236 = (((v235 as u64)) as *const i64).read_unaligned();
		(((v234 as u64)) as *mut i64).write_unaligned(v236);
		v240 = v33.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v241 = (cx.fp as u64).wrapping_add(12856);
		v242 = (((v241 as u64)) as *const u64).read_unaligned();
		(((v240 as u64)) as *mut u64).write_unaligned(v242);
		v246 = v33.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v247 = (cx.fp as u64).wrapping_add(12864);
		v248 = (((v247 as u64)) as *const i64).read_unaligned();
		(((v246 as u64)) as *mut i64).write_unaligned(v248);
		v252 = v33.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v253 = (((v66 as u64)) as *const u64).read_unaligned();
		(((v252 as u64)) as *mut u64).write_unaligned(v253);
		v257 = v33.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v258 = (((v68 as u64)) as *const u32).read_unaligned();
		(((v257 as u64)) as *mut u32).write_unaligned(v258);
		v262 = v33.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v263 = (((v70 as u64)) as *const u32).read_unaligned();
		(((v262 as u64)) as *mut u32).write_unaligned(v263);
		v267 = v33.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v268 = (((v45 as u64)) as *const i64).read_unaligned();
		(((v267 as u64)) as *mut i64).write_unaligned(v268);
		v272 = v33.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v273 = (((v83 as u64)) as *const i64).read_unaligned();
		(((v272 as u64)) as *mut i64).write_unaligned(v273);
		v277 = v33.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v278 = (((v207 as u64)) as *const i64).read_unaligned();
		(((v277 as u64)) as *mut i64).write_unaligned(v278);
		v282 = v33.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v82 {
			v286 = 1u32;
			break 'b22;
		} else {
			v286 = 0u32;
			break 'b22;
		}
	}
	(((v282 as u64)) as *mut u32).write_unaligned(v286);
	return ;
}

/// `clif_f16_size`, called.
pub(super) unsafe fn i2f87bb8829a640be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i7ca07c053788e3d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}


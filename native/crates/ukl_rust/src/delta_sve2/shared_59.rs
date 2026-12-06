//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `rr_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id519a699fcd50f7d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: u32;
	let mut v70: bool;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v74: u8;
	let mut v76: bool;
	let mut v79: bool;
	let mut v84: u64;
	let mut v85: u8;
	let mut v97: u32;
	let mut v91: u8;
	let mut v81: u32;
	let mut v104: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: bool;
	let mut v113: u8;
	let mut v115: u32;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v129: u64;
	let mut v126: R<2>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: bool;
	let mut v136: u64;
	let mut v156: i64;
	let mut v160: i64;
	let mut v158: i64;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v162: bool;
	let mut v145: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v27 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v28 = a0.wrapping_add(8u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = i2e1227397afd0974(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v29, v30, v31, a1);
		v37 = (((v27.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((v37 & 65535u32)) != 44u32)) {
			v70 = false;
			break 'b3;
		} else {
			'b6: {
				v42 = (cx.fp as u64).wrapping_add(4608);
				core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
				v44 = (((a0 as u64)) as *const u64).read_unaligned();
				(((v42 as u64)) as *mut u64).write_unaligned(v44);
				v46 = (cx.fp as u64).wrapping_add(4616);
				v47 = (((v28 as u64)) as *const u64).read_unaligned();
				v48 = (((v28 as u64)) as *const u64).read_unaligned();
				v49 = ic25a8409dfe167d5(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v47, v30, v48, a1);
				(((v46 as u64)) as *mut u32).write_unaligned(v49);
				v51 = (cx.fp as u64).wrapping_add(4620);
				v52 = (((v28 as u64)) as *const u64).read_unaligned();
				v53 = (((v28 as u64)) as *const u64).read_unaligned();
				v54 = i151739f2598ad80f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v52, v30, v53, a1);
				(((v51 as u64)) as *mut u32).write_unaligned(v54);
				v56 = (cx.fp as u64).wrapping_add(4624);
				(((v56 as u64)) as *mut u8).write_unaligned((false as u8));
				v58 = (cx.fp as u64).wrapping_add(5632);
				core::ptr::copy((v42 as u64) as *const u8, (v58 as u64) as *mut u8, 24);
				v60 = (cx.fp as u64).wrapping_add(1536);
				core::ptr::copy((v58 as u64) as *const u8, (v60 as u64) as *mut u8, 24);
				v63 = (((v60.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v65 = (((v60.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = (v65 < v67);
				if v68 {
					v74 = (((v63.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v76 = (((v74 as i32)) == (45i64 as i32));
					v79 = v76;
					break 'b6;
				} else {
					v79 = v68;
					break 'b6;
				}
			}
			'b11: {
				if v68 {
					'b12: {
						v84 = v63.wrapping_add(((v65 as u64)));
						v85 = (((v84 as u64)) as *const u8).read_unaligned();
						if ((((v85 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v91 = (((v84 as u64)) as *const u8).read_unaligned();
							if ((((v91 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v97 = v65;
								break 'b11;
							}
						}
					}
					v81 = v65.wrapping_add(1u32);
					v97 = v81;
					break 'b11;
				} else {
					v97 = v65;
					break 'b11;
				}
			}
			if ((v97 == v67)) {
				v70 = false;
				break 'b3;
			} else {
				'b19: {
					if v79 {
						v104 = 9223372036854775808u64;
						break 'b19;
					} else {
						v104 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v97 < v67)) {
						(v107, v108, v109, v110) = (v97, 0u64, v9, v25);
						'l22: loop {
							'b33: {
								'b28: {
									v113 = (((v63.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
									v115 = ((v113 as u32)).wrapping_sub(48u32);
									if ((v115 > 9u32)) {
										break 'b28;
									} else {
										v129 = (v115 as u64);
										if ((v108 > v104.wrapping_sub(v129).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v136 = v108.wrapping_mul(10u64).wrapping_add(v129);
											(v138, v139, v140) = (v109, v136, v110);
											break 'b33;
										}
									}
								}
								v126 = orr_r(v109, v5);
								(v138, v139, v140) = (v126, v108, false);
								break 'b33;
							}
							v141 = bic_r(v5, v138);
							v142 = any(&v141);
							if v142 {
								v145 = if any(&v141) { v107.wrapping_add(1u32) } else { v107 };
								if v142 {
									if ((v145 < v67)) {
										(v107, v108, v109, v110) = (v145, v139, v138, v140);
										continue 'l22;
									} else {
										(v118, v119, v120) = (v138, v139, v140);
										break 'b23;
									}
								} else {
									(v118, v119, v120) = (v138, v139, v140);
									break 'b23;
								}
							} else {
								(v118, v119, v120) = (v138, v139, v140);
								break 'b23;
							}
						}
					} else {
						(v118, v119, v120) = (v9, 0u64, v25);
						break 'b23;
					}
				}
				v121 = bic_r(v5, v118);
				v122 = any(&v121);
				if v122 {
					'b34: {
						if v79 {
							v156 = (0u64.wrapping_sub(v119) as i64);
							v160 = v156;
							break 'b34;
						} else {
							v158 = (v119 as i64);
							v160 = v158;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v160);
					v162 = if any(&v121) { true } else { v120 };
					v70 = v162;
					break 'b3;
				} else {
					v70 = v120;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id528aef835c229bf(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id52a22ce80b05f4d(cx: Cx) {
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
	i16889e69c73eda40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5afd7f80b270000(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5b45018c0cd7e08(cx: Cx) {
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
	if22790f796e3e801(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id5bb4745f4f1133d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i64d14a43c88a6e4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ibe4e30fed5923070(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id606ae23880ac6d1(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
						continue 'l1;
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
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id609192ff7bb04d6(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = i30c6b316df8bd544(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `wv_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6336a7c460285a5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = i5474e97f18480715(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i3d3c071f24bfc993(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						'b14: {
							v33 = (((v9 as u64)) as *const u64).read_unaligned();
							v34 = (((v9 as u64)) as *const u64).read_unaligned();
							v35 = i3d732b6c0d1b17e8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v33, v11, v34, v16);
							v36 = (((v9 as u64)) as *const u64).read_unaligned();
							v37 = (((v9 as u64)) as *const u64).read_unaligned();
							v38 = i3d732b6c0d1b17e8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v36, v11, v37, a1);
							if ((v35 < v38)) {
								v44 = v35;
								break 'b14;
							} else {
								v44 = 4294967295u32;
								break 'b14;
							}
						}
						if v31 {
							if ((v44 != 4294967295u32)) {
								(v16, v17) = (v44, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `enc_sizes`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id64104da6135821c(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: i64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: i64;
	let mut v36: u32;
	let mut v38: i64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: bool;
	let mut v49: bool;
	let mut v47: bool;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: bool;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: i64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: i64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v90: i64;
	let mut v91: u64;
	let mut v96: u64;
	let mut v99: u64;
	let mut v101: i64;
	let mut v102: i64;
	let mut v104: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: u64;
	let mut v154: bool;
	let mut v156: u64;
	let mut v166: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v180: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v192: u64;
	let mut v193: u64;
	let mut v198: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: u64;
	let mut v250: u64;
	'b3: {
		v9 = k;
		v27 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0 as u64)) as *const i64).read_unaligned();
		v30 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v31 = a0.wrapping_add(40u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v36 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v40 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 88);
		v43 = (cx.fp as u64).wrapping_add(3160);
		v44 = (v27 == 0u32);
		if v44 {
			v49 = v44;
			break 'b3;
		} else {
			v47 = (v28 == v30);
			v49 = v47;
			break 'b3;
		}
	}
	'b6: {
		(((v43 as u64)) as *mut u8).write_unaligned((v49 as u8));
		v51 = v41.wrapping_add(96u64);
		if v44 {
			v55 = (0i64 as i64);
			break 'b6;
		} else {
			v55 = v28;
			break 'b6;
		}
	}
	v56 = (cx.fp as u64).wrapping_add(11008);
	ib06a2fce0b72014e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v27, v55);
	v58 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 64);
	v61 = ((((v43 as u64)) as *const u8).read_unaligned() != 0);
	if v61 {
		v63 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v63 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v66 = a0.wrapping_add(56u64);
			v67 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v66 as u64) as *const u8, (v67 as u64) as *mut u8, 16);
			v69 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v31 as u64) as *const u8, (v69 as u64) as *mut u8, 16);
			v71 = (((v67 as u64)) as *const u64).read_unaligned();
			v72 = (((v69 as u64)) as *const u64).read_unaligned();
			v73 = v71.wrapping_sub(v72);
			v74 = (cx.fp as u64).wrapping_add(23560);
			v75 = (((v74 as u64)) as *const i64).read_unaligned();
			v76 = (v75 as u64);
			v77 = (cx.fp as u64).wrapping_add(24072);
			v78 = (((v77 as u64)) as *const i64).read_unaligned();
			v80 = v76.wrapping_sub(((v78 as u64)));
			v81 = (((v67 as u64)) as *const u64).read_unaligned();
			v82 = (((v69 as u64)) as *const u64).read_unaligned();
			if ((v81 < v82)) {
				v87 = 1u32;
				break 'b11;
			} else {
				v87 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v90 = (v80.wrapping_sub(((v87 as u64))) as i64);
			v91 = (cx.fp as u64).wrapping_add(25088);
			(((v91.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v73);
			(((v91.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v90);
			v96 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v91 as u64) as *const u8, (v96 as u64) as *mut u8, 16);
			v99 = (((v96.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v101 = (((v96.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v102 = (v32 as i64);
			v104 = (v102.wrapping_shr((63i64 as i64) as u32) == v34);
			v105 = (cx.fp as u64).wrapping_add(3304);
			v106 = (!0u64);
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (cx.fp as u64).wrapping_add(3248);
			(((v108 as u64)) as *mut u32).write_unaligned(64u32);
			v110 = (cx.fp as u64).wrapping_add(3256);
			(((v110 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v101 == (0i64 as i64))) {
				if v104 {
					v116 = (v99.leading_zeros() as u64);
					(((v108 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v116 as u32))));
					v120 = (v27 as u64);
					v121 = (((v108 as u64)) as *const u32).read_unaligned();
					(((v105 as u64)) as *mut u64).write_unaligned(v120.wrapping_mul(((v121 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
					(((v110 as u64)) as *mut i64).write_unaligned(v102);
					break 'b16;
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b19: {
			v131 = (cx.fp as u64).wrapping_add(3232);
			v132 = (v30 as u64);
			v133 = (v28 as u64);
			v135 = (v132.wrapping_sub(v133).leading_zeros() as u64);
			(((v131 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v135 as u32))));
			v139 = (cx.fp as u64).wrapping_add(3264);
			v140 = (v27 as u64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			(((v139 as u64)) as *mut u64).write_unaligned(v140.wrapping_mul(((v141 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v148 = (cx.fp as u64).wrapping_add(3236);
			v149 = (v140.leading_zeros() as u64);
			(((v148 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v149 as u32))));
			v153 = (cx.fp as u64).wrapping_add(3272);
			v154 = (v36 > a1);
			if v154 {
				v156 = v106.checked_div(4u64).unwrap_or(0);
				v166 = v156;
				break 'b19;
			} else {
				v158 = (v36 as u64);
				v159 = (((v131 as u64)) as *const u32).read_unaligned();
				v164 = v158.wrapping_mul(((v159 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v166 = v164;
				break 'b19;
			}
		}
		'b22: {
			(((v153 as u64)) as *mut u64).write_unaligned(v166);
			v168 = (cx.fp as u64).wrapping_add(3280);
			if v154 {
				v170 = v106.checked_div(4u64).unwrap_or(0);
				v180 = v170;
				break 'b22;
			} else {
				v172 = (v36 as u64);
				v173 = (((v148 as u64)) as *const u32).read_unaligned();
				v178 = v172.wrapping_mul(((v173 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v180 = v178;
				break 'b22;
			}
		}
		'b25: {
			(((v168 as u64)) as *mut u64).write_unaligned(v180);
			v184 = v27.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v185 = (cx.fp as u64).wrapping_add(3240);
			v188 = ((((v38 as u64)).wrapping_sub(v133)).leading_zeros() as u64);
			(((v185 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v188 as u32))));
			v192 = (cx.fp as u64).wrapping_add(3244);
			v193 = (v40.leading_zeros() as u64);
			(((v192 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v193 as u32)))));
			v198 = (cx.fp as u64).wrapping_add(3288);
			(((v198 as u64)) as *mut u64).write_unaligned(v40.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v202 = (cx.fp as u64).wrapping_add(3296);
			v203 = (v184 as u64);
			v204 = (((v185 as u64)) as *const u32).read_unaligned();
			v209 = v203.wrapping_mul(((v204 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v210 = (((v192 as u64)) as *const u32).read_unaligned();
			(((v202 as u64)) as *mut u64).write_unaligned(v209.wrapping_add(v203.wrapping_mul(((v210 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v218 = (((v139 as u64)) as *const u64).read_unaligned();
			v219 = (((v153 as u64)) as *const u64).read_unaligned();
			v220 = (((v168 as u64)) as *const u64).read_unaligned();
			if ((v219.wrapping_add(v220) < v218)) {
				v224 = (((v153 as u64)) as *const u64).read_unaligned();
				v225 = (((v168 as u64)) as *const u64).read_unaligned();
				v226 = v224.wrapping_add(v225);
				v229 = v226;
				break 'b25;
			} else {
				v229 = v218;
				break 'b25;
			}
		}
		'b28: {
			v230 = (((v105 as u64)) as *const u64).read_unaligned();
			if ((v230 < v229)) {
				v233 = (((v105 as u64)) as *const u64).read_unaligned();
				v236 = v233;
				break 'b28;
			} else {
				v236 = v229;
				break 'b28;
			}
		}
		'b31: {
			v237 = (((v198 as u64)) as *const u64).read_unaligned();
			v238 = (((v202 as u64)) as *const u64).read_unaligned();
			if ((v237.wrapping_add(v238) < v236)) {
				v242 = (((v198 as u64)) as *const u64).read_unaligned();
				v243 = (((v202 as u64)) as *const u64).read_unaligned();
				v244 = v242.wrapping_add(v243);
				v247 = v244;
				break 'b31;
			} else {
				v247 = v236;
				break 'b31;
			}
		}
		v248 = (cx.fp as u64).wrapping_add(3312);
		(((v248 as u64)) as *mut u64).write_unaligned(v247);
		v250 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v250 as u64) as *mut u8, 248);
		return ;
	}
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6564b5bf8e0bbef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `po_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id65db1fba35c06ce(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v217: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v34 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v35 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v49 = i7dff1e4f48c09a07(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v50 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v51 = i1b8a90c154705e12(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v50);
		v52 = v27.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v54), 1);
		v58 = ceq_r(v57, v51);
		v59 = v27.wrapping_add(936u32);
		v61 = add_r(splat(v59 as u32), mul_r(splat(8u32 as u32), a2));
		v64 = ld_u64((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v61), 1);
		v65 = i927fa87d38bbc336(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = ibdddef3abe456130(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v68, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
			v72 = i92de5c226d2c3e33(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v68, a0, v30, v71, 4u32);
			v73 = i36b37df30a4eda43(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v68, v28, v72);
			v74 = bsl_r(v68, v73, v66);
			v77 = v74;
			break 'b3;
		} else {
			v77 = v66;
			break 'b3;
		}
	}
	'b6: {
		v78 = v77;
		v79 = and_r(v2, v78);
		v80 = any(&v79);
		if v80 {
			{ let i = words2(iota(0)); stj_u32(v79, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v83 = v58;
			v84 = and_r(v79, v83);
			v85 = bic_r(v79, v83);
			v87 = lt64(v64, splat64(65536u64 as u64));
			v88 = bic_r(v84, v87);
			{ let i = words2(iota(0)); stj_u64(v79, bsl_w(v85, splat64(65536u64 as u64), bsl_w(v88, splat64(65536u64 as u64), v64)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v79, orr_r(bsl_r(v85, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v95 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v79, v95, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v79, 48);
			v101 = v79;
			break 'b6;
		} else {
			v101 = v14;
			break 'b6;
		}
	}
	v102 = bic_r(v2, v101);
	v103 = any(&v102);
	if v103 {
		'b11: {
			v105 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v106 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v107 = i1d5e5703004e8f9e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v102, splat64(a0 as u64), splat64(a1 as u64), a2, v105, v106);
			v108 = ceq_r(v107, splat(4294967295u32 as u32));
			v109 = v108;
			v110 = and_r(v102, v109);
			v111 = any(&v110);
			if v111 {
				v114 = ibdddef3abe456130(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
				v115 = i92de5c226d2c3e33(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, a0, v30, v114, 5u32);
				v116 = i7dff1e4f48c09a07(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v110, a0, a1, a2);
				v117 = icdd5aa58cbebf697(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v110, v28, v115, v116);
				v119 = bsl_r(v110, cne_r(v117, splat(4294967295u32 as u32)), v108);
				v122 = v119;
				break 'b11;
			} else {
				v122 = v108;
				break 'b11;
			}
		}
		v123 = v122;
		v124 = and_r(v102, v123);
		v125 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v124, 48);
		v127 = orr_r(v101, v124);
		v128 = bic_r(v102, v127);
		v129 = any(&v128);
		if v129 {
			'b18: {
				v131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v133 = cne_r(v131, splat(4294967295u32 as u32));
				v134 = and_r(v128, v133);
				v135 = bic_r(v128, v133);
				v136 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v137 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v138 = bsl_r(v135, v137, v136);
				v139 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v140 = ic5a8be4c9533760c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, v49, v51, v139);
				{ let i = words2(iota(0)); stj_u32(v128, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v142 = i43dcc8bd9e618b7a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, a0, v138, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v128, v142, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v144 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v146 = id1adc6934301b2e7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, splat64(a0 as u64), v138, v140, v144, add64(v35, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v128, v146, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v148 = i927fa87d38bbc336(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v128, a0, a1, a2);
				v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
				v151 = and_r(v128, v150);
				v152 = any(&v151);
				if v152 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v151, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v151, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v157 = v58;
						v158 = and_r(v151, v157);
						v159 = any(&v158);
						if v159 {
							v167 = lt64(v64, splat64(65536u64 as u64));
							v168 = bic_r(v158, v167);
							{ let i = words2(iota(0)); stj_u64(v158, bsl_w(v168, splat64(65536u64 as u64), v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v158, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v174 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v151, orr_r(v174, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v177 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v151, v177, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v151, 48);
					v180 = orr_r(v127, v151);
					v162 = v180;
					break 'b18;
				} else {
					v162 = v127;
					break 'b18;
				}
			}
			v163 = bic_r(v128, v162);
			v164 = any(&v163);
			if v164 {
				'b26: {
					v182 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v183 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v184 = ia4d89eb43a5137e2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v163, splat64(a0 as u64), splat64(a1 as u64), a2, v138, v51, v182, v183);
					v185 = v58;
					v186 = bic_r(v163, v185);
					{ let i = words2(iota(0)); stj_u64(v163, bsl_w(v186, v184, v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v189 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v163, bsl_r(v186, v189, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v192 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = and_r(v163, v194);
					v196 = any(&v195);
					if v196 {
						'b27: {
							v199 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v201 = lt64(splat64(65536u64 as u64), v199);
							v202 = and_r(v195, v201);
							v203 = any(&v202);
							if v203 {
								{ let i = words2(iota(0)); stj_u64(v202, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v217 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v195, orr_r(v217, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v206 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v163, v206, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v208 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v210 = cne_r(v208, splat(0u32 as u32));
					v211 = bic_r(v163, v210);
					v212 = any(&v211);
					if v212 {
						v221 = ib109d33c97c6c008(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v211, a0, a1, a2, a3, v184);
						v222 = bsl_w(v211, v221, splat64(18446744073709551615u64 as u64));
						v225 = v222;
						break 'b30;
					} else {
						v225 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v227 = ne64(v225, splat64(18446744073709551615u64 as u64));
					v228 = and_r(v163, v227);
					v229 = any(&v228);
					if v229 {
						{ let i = words2(iota(0)); stj_u64(v228, v225, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v163, 48);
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

/// `ch_rule_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6c122653f555be3(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v26: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v26 = splat(0u32 as u32);
					break 'b8;
				} else {
					v19 = fla((cx.fp as u64).wrapping_add(13568), 80);
					i83715d3910217908(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v8);
					v21 = fla((cx.fp as u64).wrapping_add(25600), 80);
					cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(25600), &v0, 80);
					v24 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v26 = v24;
					break 'b8;
				}
			}
			v27 = cge_r(a1, v26);
			v13 = v27;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v29 = i0e19e7da699b640a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v8, a1);
			v31 = bsl_r(v15, ceq_r(v29, R([vdupq_n_u32(0); 2])), v13);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v13;
			break 'b9;
		}
	}
	v35 = v34;
	v36 = and_r(v0, v35);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, a1, splat(4294967295u32 as u32));
}

/// `wv_match_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6c1774582e2c222(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	'b5: {
		v1 = k;
		v16 = i2def7db6ad1d5ca3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<2, 4>(v16);
		v19 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = i02a58ce991e39657(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = lda_u64(v52, v75);
										v80 = lda_u64(v52, v75);
										v81 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v75, v79, v54, v80, v63);
										v82 = lda_u64(v52, v75);
										v83 = lda_u64(v52, v75);
										v84 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v75, v82, v54, v83, v17);
										v86 = clt_r(v81, v84);
										v87 = bic_r(v75, v86);
										v88 = bsl_r(v87, splat(4294967295u32 as u32), v81);
										(v62, v63, v64) = (v75, v88, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id6e33b2117711167(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v79: R<4>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = ic90d7c2d4ab3f2cf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words2(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words2(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((cx.fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((cx.fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), 8u32);
							v131 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words2(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, v148, v129, v149, 4u32);
								iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((cx.fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words2(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((cx.fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), 8u32);
								v209 = fla((cx.fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
									v233 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words2(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
						continue 'l1;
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

/// `enc_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id709e38253fa622d(cx: Cx, k: R<2>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<2>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `runs_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id71445ec00960843(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = ib5efc646a79094d7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, splat(v25 as u32));
							v42 = ib5efc646a79094d7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = if256db1c5d9041ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `own_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id7e3ba4c1fb88747(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v42: u64;
	let mut v44: u64;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(7168);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64).wrapping_add(7176);
	(((v18 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
	v24 = (cx.fp as u64).wrapping_add(7184);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
	v29 = (cx.fp as u64).wrapping_add(7188);
	v30 = (cx.fp as u64).wrapping_add(15104);
	i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v13);
	v32 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	(((v29 as u64)) as *mut u32).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(7192);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(((v37 as u64)) as *mut u8).write_unaligned((((v39 != 0u32)) as u8));
	v42 = v16.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 216);
	v44 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v16 as u64) as *const u8, (v44 as u64) as *mut u8, 248);
	return ;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id81da07040a2c493(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v134: R<2>;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v227: u32;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v305: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v454: u32;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v370: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v324: u32;
	let mut v327: R<4>;
	let mut v378: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v483: u32;
	let mut v484: u64;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v504: R<2>;
	let mut v510: R<2>;
	let mut v516: R<2>;
	let mut v522: R<2>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v530: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<4>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v380: R<2>;
	let mut v382: u32;
	let mut v384: R<4>;
	let mut v389: R<4>;
	let mut v390: i32;
	let mut v394: R<2>;
	let mut v417: bool;
	let mut v413: R<2>;
	let mut v551: R<2>;
	let mut v553: R<4>;
	let mut v558: R<2>;
	let mut v564: R<2>;
	let mut v581: R<2>;
	let mut v585: R<2>;
	let mut v586: R<4>;
	let mut v589: R<2>;
	let mut v590: u32;
	let mut v408: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v569: u32;
	let mut v570: u64;
	let mut v571: R<4>;
	let mut v573: R<2>;
	let mut v591: bool;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v419: R<2>;
	let mut v422: R<4>;
	let mut v579: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v443: u32;
	let mut v603: R<4>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v609: u32;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v624: R<2>;
	let mut v626: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v638: u32;
	let mut v639: u64;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v664: u32;
	let mut v665: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v669: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v88 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v106 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v111 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v106, splat(v111 as u32));
			v113 = v112;
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b8: {
					v118 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v119 = (v118 != 0u32);
					if v119 {
						v134 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v130 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v132 = bsl_r(v114, splat(if ((v130 != 0u32)) { u32::MAX } else { 0 }), splat(if v119 { u32::MAX } else { 0 }));
						v134 = v132;
						break 'b8;
					}
				}
				v135 = bsl_r(v114, v134, v112);
				v122 = v135;
				break 'b7;
			} else {
				v122 = v112;
				break 'b7;
			}
		}
		v123 = v122;
		v124 = and_r(v14, v123);
		v125 = bic_r(v14, v124);
		v126 = any(&v125);
		if v126 {
			v138 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v139 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v138);
			v141 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v141);
			v144 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v145 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v144);
			v147 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v148 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v147);
			v150 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v151 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v150);
			v153 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v154 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v153);
			v155 = v151.wrapping_add(324u64);
			v156 = (((v155 as u64)) as *const u32).read_unaligned();
			v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v106), splat(3u32 as u32))));
			v163 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v125, v160), 1);
			v166 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v167 = and_r(v125, v166);
			v168 = orr_r(v124, v167);
			v169 = bic_r(v125, v168);
			v170 = any(&v169);
			if v170 {
				v173 = (((v95 as u64)) as *const u32).read_unaligned();
				v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = if93b3ad50496045c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173);
				v177 = i91c8a19505a4c70d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173, v175);
				v178 = cne_r(v177, splat(4294967295u32 as u32));
				v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
				v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
				v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v187 = and_r(v169, v186);
				v188 = orr_r(v168, v187);
				v189 = bic_r(v169, v188);
				v190 = any(&v189);
				if v190 {
					'b19: {
						v193 = (((v155 as u64)) as *const u32).read_unaligned();
						v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v106), splat(0u32 as u32))));
						v200 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
						v201 = i66f0d16b01f4045c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v200, v173);
						v202 = and_r(v163, splat(268435455u32 as u32));
						v203 = add_r(v201, splat(8u32 as u32));
						v206 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
						v207 = (cx.fp as u64).wrapping_add(23552);
						v208 = v92.wrapping_add(56u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v209);
						v211 = v92.wrapping_add(60u64);
						v212 = (((v211 as u64)) as *const u32).read_unaligned();
						v213 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v212);
						v215 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v216 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v215);
						v217 = (cx.fp as u64).wrapping_add(25344);
						ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v92, v210, v213, 5u32, v175, 2u32, v216);
						v219 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v219 as u64) as *const u8, (v217 as u64) as *mut u8, 56);
						core::ptr::copy((v217 as u64) as *const u8, (v207 as u64) as *mut u8, 56);
						v223 = (((v217.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v225 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
						v227 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v230 = add_r(add_r(splat(v227 as u32), mul_r(splat(128u32 as u32), v225)), splat(8u32 as u32));
						v233 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v230), 1);
						v234 = cne_r(v233, splat(0u32 as u32));
						v235 = i479612f1637a5b49(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v148, v151, v106, v173);
						v237 = cne_r(v235, splat(4294967295u32 as u32));
						v238 = and_r(v189, v237);
						v239 = any(&v238);
						if v239 {
							v242 = ie950d0587f347962(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v238, splat64(v78 as u64), v139, v142, v145, v148, v207, v151, v154, v106, v173, v175);
							v244 = ceq_r(v242, splat(4294967295u32 as u32));
							v245 = and_r(v238, v244);
							v246 = orr_r(v188, v245);
							v247 = bic_r(v238, v246);
							v248 = any(&v247);
							if v248 {
								'b25: {
									v255 = mul_r(splat(4u32 as u32), v242);
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(2u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v258), 1);
									v262 = cat_w(v261, R([vdupq_n_u32(0); 2]));
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(1u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v265), 1);
									v271 = add64(v262, sx64(v268));
									v272 = cne_r(v202, splat(268435455u32 as u32));
									v275 = and_r(v272, cne_r(v202, splat(268435454u32 as u32)));
									v276 = and_r(v247, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add_r(splat(5u32 as u32), v177);
										v284 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v280.0[r], v276.0[r])));
										v285 = ibfdafa87fbfd59bd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v276, v78, v284);
										(v303, v304) = (v276, 0u32);
										'l24: loop {
											'b36: {
												v305 = any(&v303);
												if v305 {
													v313 = clt_r(splat(v304 as u32), v206);
													v314 = and_r(v303, v313);
													v315 = any(&v314);
													if v315 {
														v318 = if858500abd1b46ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v78, v139, v142, v145, v148, v207, v151, v106, v201, v304);
														ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v285, v202, splat(v304 as u32), v318);
														v320 = bic_r(v314, v246);
														v321 = any(&v320);
														if v321 {
															v324 = v304.wrapping_add(1u32);
															(v303, v304) = (v320, v324);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v307 = bic_r(v276, v246);
												v308 = v234;
												v309 = and_r(v307, v308);
												v310 = any(&v309);
												if v310 {
													v327 = i1c89167b0cb40ba1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v78, v139, v148, v207, v151, v106);
													ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v285, v202, v206, v327);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v332 = eq64(v262, splat64((0i64 as i64) as u64));
											v333 = bic_r(v307, v332);
											v335 = bsl_r(v333, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v337 = lda_u64(add64(v285, splat64(600u64 as u64)), v307);
											v342 = add64(v285, add64(v337, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
											v343 = v335;
											sta_u32(v342, v307, v343);
											i264d971e933677b0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v307, v285, v202, v343);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(3u32 as u32))));
								v293 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v290), 1);
								v294 = eq64(v262, v271);
								v297 = orr_r(v294, ceq_r(v293, splat(268435455u32 as u32)));
								v298 = and_r(v247, v297);
								v299 = orr_r(v246, v298);
								v300 = bic_r(v247, v299);
								v301 = any(&v300);
								if v301 {
									'b45: {
										v347 = i479612f1637a5b49(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v300, v139, v148, v151, v106, v173);
										v351 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v347), splat(4u32 as u32))));
										v354 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v300, v351), 1);
										v356 = add_r(splat(5u32 as u32), and_r(v354, splat(7)));
										v360 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v356.0[r], v300.0[r])));
										v361 = ibfdafa87fbfd59bd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v300, v78, v360);
										v363 = lt64s(splat64((0i64 as i64) as u64), v262);
										v364 = and_r(v300, v363);
										v365 = any(&v364);
										if v365 {
											(v376, v377) = (v364, 0u32);
											'l44: loop {
												'b58: {
													v378 = any(&v376);
													if v378 {
														v397 = clt_r(splat(v377 as u32), v206);
														v398 = and_r(v376, v397);
														v399 = any(&v398);
														if v399 {
															v402 = if858500abd1b46ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v78, v139, v142, v145, v148, v207, v151, v106, v201, v377);
															ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v361, v293, splat(v377 as u32), v402);
															v404 = bic_r(v398, v299);
															v405 = any(&v404);
															if v405 {
																v408 = v377.wrapping_add(1u32);
																(v376, v377) = (v404, v408);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v380 = bic_r(v364, v299);
												ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v380, v361, v293, v206, v262);
												v382 = ((-1i64 as i32) as u32);
												v384 = lda_u64(add64(v361, splat64(600u64 as u64)), v380);
												v389 = add64(v361, add64(v384, cat_w(mul_r(splat(4u32 as u32), v293), R([vdupq_n_u32(0); 2]))));
												v390 = (v382 as i32);
												sta_u32(v389, v380, splat(v390 as u32));
												i264d971e933677b0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v380, v361, v293, splat(v390 as u32));
												v394 = bsl_r(v380, add_r(v293, splat(1u32 as u32)), v293);
												v370 = v394;
												break 'b45;
											}
										} else {
											v370 = v293;
											break 'b45;
										}
									}
									'b60: {
										v372 = lt64s(splat64((0i64 as i64) as u64), v271);
										v373 = and_r(v300, v372);
										v374 = any(&v373);
										if v374 {
											(v415, v416) = (v373, 0u32);
											'l59: loop {
												'b73: {
													v417 = any(&v415);
													if v417 {
														v432 = clt_r(splat(v416 as u32), v206);
														v433 = and_r(v415, v432);
														v434 = any(&v433);
														if v434 {
															v437 = if858500abd1b46ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v78, v139, v142, v145, v148, v207, v151, v106, v201, v416);
															ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v361, v370, splat(v416 as u32), v437);
															v439 = bic_r(v433, v299);
															v440 = any(&v439);
															if v440 {
																v443 = v416.wrapping_add(1u32);
																(v415, v416) = (v439, v443);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v419 = bic_r(v373, v299);
												ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v419, v361, v370, v206, v271);
												v422 = lda_u64(add64(v361, splat64(600u64 as u64)), v419);
												sta_u32(add64(v361, add64(v422, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v419, splat((1i64 as i32) as u32));
												i264d971e933677b0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v419, v361, v370, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v413 = orr_r(v299, v300);
									v251 = v413;
									break 'b19;
								} else {
									v251 = v299;
									break 'b19;
								}
							} else {
								v251 = v246;
								break 'b19;
							}
						} else {
							v251 = v188;
							break 'b19;
						}
					}
					v252 = bic_r(v189, v251);
					v253 = any(&v252);
					if v253 {
						v447 = ceq_r(v202, splat(268435455u32 as u32));
						v448 = and_r(v252, v447);
						v449 = orr_r(v251, v448);
						v450 = bic_r(v252, v449);
						v451 = any(&v450);
						if v451 {
							'b39: {
								v454 = (((v155 as u64)) as *const u32).read_unaligned();
								v458 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v454 as u32), v106), splat(2u32 as u32))));
								v461 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v450, v458), 1);
								v463 = v461;
								v464 = i9879ebed1b65d3c5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v139, v148, v151, v106, v173, v175);
								v465 = i47c30f80ead7e462(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v78, v139, v142, v145, v148, v207, v151, v154, v106, v201, v464, v173, v175);
								v467 = and_r(v234, splat(if ((v223 != 0u32)) { u32::MAX } else { 0 }));
								v468 = v467;
								v469 = and_r(v450, v468);
								v470 = any(&v469);
								if v470 {
									v473 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v474 = i5ddd292d06dfef16(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v469, splat64(v78 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v151 as u64), v106, v201, v473);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v477 = v463;
								v479 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v480 = and_r(v450, v479);
								v481 = any(&v480);
								if v481 {
									'b61: {
										v483 = (((v208 as u64)) as *const u32).read_unaligned();
										v484 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v480, v78, v483);
										v485 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v480, 176);
										v487 = mul_r(splat(8u32 as u32), v176);
										v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(2u32 as u32))));
										v492 = add64(splat64(v148 as u64), cat_w(v490, R([vdupq_n_u32(0); 2])));
										v493 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v480, v490), 1);
										v494 = i4c5b6fa6f784f3a6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v480, v485, splat64(v154 as u64), v465, v206, v493);
										v495 = mul_r(splat(8u32 as u32), v202);
										v498 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(0u32 as u32))));
										{ let i = words2(v498); stj_u32(v480, v176, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v504 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(1u32 as u32))));
										{ let i = words2(v504); stj_u32(v480, v494, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v510 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(2u32 as u32))));
										{ let i = words2(v510); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v516 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(3u32 as u32))));
										{ let i = words2(v516); stj_u32(v480, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v522 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(4u32 as u32))));
										v524 = add64(splat64(v484 as u64), cat_w(v522, R([vdupq_n_u32(0); 2])));
										v525 = and_r(v480, v468);
										v526 = bic_r(v480, v468);
										v527 = any(&v525);
										if v527 {
											v534 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v490), 1);
											v537 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(1u32 as u32))));
											v540 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v537), 1);
											v542 = i31e39d665370abfc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, v78, v534, v494, sub_r(v540, splat(1u32 as u32)));
											v543 = lo::<2, 4>(v542);
											v546 = v543;
											break 'b61;
										} else {
											v546 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v522); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), v546), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v551 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(5u32 as u32))));
										v553 = add64(splat64(v484 as u64), cat_w(v551, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v551); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v558 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(6u32 as u32))));
										{ let i = words2(v558); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v564 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(7u32 as u32))));
										{ let i = words2(v564); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v527 {
											v569 = (((v211 as u64)) as *const u32).read_unaligned();
											v570 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, v78, v569);
											v571 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v573 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i4e9b7bd87831e17d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v570 as u64), v177, v571, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v573, add_r(v202, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v579 = orr_r(v449, v480);
									v530 = v579;
									break 'b55;
								} else {
									v530 = v449;
									break 'b55;
								}
							}
							v531 = bic_r(v450, v530);
							v532 = any(&v531);
							if v532 {
								v581 = add_r(splat(5u32 as u32), v177);
								v585 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v581.0[r], v531.0[r])));
								v586 = ibfdafa87fbfd59bd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v531, v78, v585);
								(v589, v590) = (v531, 0u32);
								'l70: loop {
									'b81: {
										v591 = any(&v589);
										if v591 {
											v598 = clt_r(splat(v590 as u32), v206);
											v599 = and_r(v589, v598);
											v600 = any(&v599);
											if v600 {
												v603 = if858500abd1b46ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v599, v78, v139, v142, v145, v148, v207, v151, v106, v201, v590);
												ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v599, v586, v202, splat(v590 as u32), v603);
												v605 = bic_r(v599, v530);
												v606 = any(&v605);
												if v606 {
													v609 = v590.wrapping_add(1u32);
													(v589, v590) = (v605, v609);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v593 = v234;
										v594 = and_r(v531, v593);
										v595 = any(&v594);
										if v595 {
											v615 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v465), splat(2u32 as u32))));
											v618 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v594, v615), 1);
											ib0b9c34aa7ffcdfe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v594, v586, v202, v206, cat_w(sub_r(splat(4294967295u32 as u32), v618), R([vdupq_n_u32(0); 2])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v624 = v477;
										v626 = lda_u64(add64(v586, splat64(600u64 as u64)), v531);
										v631 = add64(v586, add64(v626, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
										v632 = v624;
										sta_u32(v631, v531, v632);
										i264d971e933677b0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v531, v586, v202, v632);
										v635 = and_r(v531, v468);
										v636 = any(&v635);
										if v636 {
											v638 = (((v211 as u64)) as *const u32).read_unaligned();
											v639 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v635, v78, v638);
											v640 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v641 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v635, 176);
											v646 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
											v649 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v635, v646), 1);
											v650 = i4c5b6fa6f784f3a6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v635, v641, splat64(v154 as u64), v465, v206, v649);
											v651 = cne_r(v650, splat(4294967295u32 as u32));
											v652 = R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i4e9b7bd87831e17d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v635, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v639 as u64), v177, v640, v206, v651, orr_r(v652, add_r(v202, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v660 = and_r(v467, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v661 = and_r(v531, v660);
									v662 = any(&v661);
									if v662 {
										v664 = (((v211 as u64)) as *const u32).read_unaligned();
										v665 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, v78, v664);
										v666 = (((v208 as u64)) as *const u32).read_unaligned();
										v667 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, v78, v666);
										v669 = (((v667.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i676dce48a80f420b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, splat64(v665 as u64), splat(v669 as u32), v177, v586, v202);
										return ;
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

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id869d4cb46cbbdb2(cx: Cx) {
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
	ie6753e932adadc9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id8988527687e3df2(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i0ce30639e476e154(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = i92de5c226d2c3e33(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v34, a0, v15, v20, 2u32);
					v38 = i92de5c226d2c3e33(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v34, a0, v15, v20, 3u32);
					v39 = i7937a1649c3af60c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, a1, a2, false, v37, v38);
					v40 = bsl_r(v34, v39, v20);
					if v35 {
						v43 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v43, v40);
						continue 'l1;
					} else {
						v23 = v40;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}


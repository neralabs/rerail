//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_rank_put`, called.
pub(super) unsafe fn ifc8785e48fa36c0b(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn ifd35f4442a7f09c3(cx: Cx) {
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
	i1c6dc1e71eeb7c4d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn ifd938e66064df2fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6d81a54d447e5a6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64).wrapping_add(14592);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = (cx.fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			i22399b802ce3fb06(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
						continue 'l3;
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

/// `claim`, called.
pub(super) unsafe fn ifdd4f685f4fa5cfb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `drop_part`, called.
pub(super) unsafe fn ifdea81e0e2be2b2b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v200: R<2>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v204: R<2>;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((cx.fp as u64).wrapping_add(19200), 8);
				id20b95b1e6f18436(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
				v30 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v34 = v25.wrapping_mul(4u64);
				v35 = add64(v33, splat64(v34 as u64));
				v36 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v3, v36, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v39 = add64(v38, splat64(v34 as u64));
				v40 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v41 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v3, v41, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v69 = add64(v66, splat64(v68 as u64));
							v70 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v71 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v73 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
										v109 = cat_w(v65, R([vdupq_n_u32(0); 2]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v114 = lda_u32(add64(v66, mul64(v109, splat64(4u64 as u64))), v95);
										v115 = i9af3ff89ec739d9d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 2]));
					v133 = add64(v130, mul64(v131, splat64(4u64 as u64)));
					v134 = lda_u32(v133, v86);
					sta_u32(v133, v86, add_r(v134, splat(1u32 as u32)));
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 2]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = ie86b62fcf3613887(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(a4, v57);
												v224 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, v138, v134, splat(v201 as u32));
												i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, a3, v223, v201, v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v204 = add_r(a4, v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words2(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i1766998323a8b9e9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v188, a3, v204, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
pub(super) unsafe fn ife151b3907863f79(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<4>;
	v0 = k;
	v6 = ie7f4a2338500567f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i015fb575fe7847bb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<2, 4>(v7)));
}

/// `phase_enc`, called.
pub(super) unsafe fn ife3444b111da2122(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v21: i64;
	let mut v28: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: i64;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v172: bool;
	let mut v158: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v174: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v206: bool;
	let mut v341: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v251: u64;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v308: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: u64;
	let mut v366: u64;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v377: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v391: R<2>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v403: R<4>;
	let mut v405: R<2>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: u64;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v331: u32;
	let mut v334: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v429: u32;
	v6 = k;
	v10 = 0u32;
	v21 = 0i64;
	v28 = 0u64;
	v37 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v39 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v42 = a0.wrapping_add(240u64);
	v43 = (((v42 as u64)) as *const u64).read_unaligned();
	v44 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v37 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v45 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v37 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v46 = id438824751a49d32(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v42, v39, v44);
	v48 = ceq_r(v46, splat(0u32 as u32));
	v49 = and_r(v6, v48);
	v50 = bic_r(v6, v49);
	v51 = any(&v50);
	if v51 {
		'b5: {
			v53 = fla((cx.fp as u64).wrapping_add(12288), 32);
			if ((v41 == 2u32)) {
				v58 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v45, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v61 = v58;
				break 'b5;
			} else {
				v61 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v62 = fla((cx.fp as u64).wrapping_add(13312), 32);
			ie987a7bac582feaa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, v42, v44, 0u32, v61);
			v64 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v50, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v50, 32);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v70 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v72 = sub_r(mul_r(v45, splat(128u32 as u32)), v68);
			v73 = add_r(v72, splat(128u32 as u32));
			v75 = clt_r(v70, v73);
			v76 = bic_r(v50, v75);
			v77 = bsl_r(v76, v73, v70);
			v78 = ceq_r(v46, splat(6u32 as u32));
			v79 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, splat(0u32 as u32));
			v80 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, splat(0u32 as u32), v78);
			v81 = sub_r(v70, splat(1u32 as u32));
			v82 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, v81);
			v83 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, v81, v78);
			v84 = cgt_r(v72, splat(0u32 as u32));
			v85 = v84;
			v86 = and_r(v50, v85);
			v87 = bic_r(v50, v85);
			v88 = any(&v86);
			if v88 {
				v91 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)));
				v94 = v91;
				break 'b8;
			} else {
				v94 = splat64(v21 as u64);
				break 'b8;
			}
		}
		'b11: {
			v95 = bsl_w(v87, splat64((0i64 as i64) as u64), v94);
			if v88 {
				v98 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)), v78);
				v101 = v98;
				break 'b11;
			} else {
				v101 = splat64(v21 as u64);
				break 'b11;
			}
		}
		v102 = bsl_w(v87, splat64((0i64 as i64) as u64), v101);
		(v104, v105) = (v50, 0u32);
		'l12: loop {
			'b17: {
				v106 = any(&v104);
				if v106 {
					v109 = clt_r(splat(v105 as u32), v46);
					v110 = and_r(v104, v109);
					v111 = any(&v110);
					if v111 {
						v114 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v115 = (v105 as u64);
						v116 = v115.wrapping_mul(8u64);
						v117 = add64(v114, splat64(v116 as u64));
						v118 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v79, v80);
						{ let i = words2(iota(0)); stj_u64(v110, v118, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v120 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v121 = add64(v120, splat64(v116 as u64));
						v122 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v116 as u64))) as *const u8, iota(0), 48);
						v123 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v82, v83);
						v124 = ia594d4904cebeef4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v122, v123, v70);
						{ let i = words2(iota(0)); stj_u64(v110, v124, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v126 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v129 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v130 = add64(v129, splat64(v116 as u64));
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words2(iota(0)); stj_u64(v110, splat64(v131 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v133 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v134 = add64(v133, splat64(v116 as u64));
						v135 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v95, v102);
						{ let i = words2(iota(0)); stj_u64(v110, v135, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v137 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v138 = add64(v137, splat64(v116 as u64));
						{ let i = words2(iota(0)); stj_u64(v110, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v141 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v144 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v147 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(v131 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v150 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v151 = v115.wrapping_mul(4u64);
						{ let i = words2(iota(0)); stj_u32(v110, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v154 = bic_r(v110, v49);
						v155 = any(&v154);
						if v155 {
							v158 = v105.wrapping_add(1u32);
							(v104, v105) = (v154, v158);
							continue 'l12;
						} else {
							(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
							break 'b17;
						}
					} else {
						(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
						break 'b17;
					}
				} else {
					(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v172 = any(&v161);
					if v172 {
						v177 = clt_r(v162, v77);
						v178 = and_r(v161, v177);
						v179 = any(&v178);
						if v179 {
							v182 = i083d77c1c1463ae7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v178, a0, v53, v162);
							v183 = i08b62e79e326b39f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v178, a0, v53, v162, v78);
							v184 = v182;
							v187 = sub64(v184, v183);
							v188 = eor_r(v182, v183);
							v194 = bsl_r(v178, orr_r(v163, and_r(v78, lt64s(and_r(v188, eor_r(v182, v187)), splat64((0i64 as i64) as u64)))), v163);
							(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v178, 0u32, v165, v166, v167, v168, v169, v170, v171);
							'l25: loop {
								'b33: {
									v206 = any(&v197);
									if v206 {
										v220 = clt_r(splat(v198 as u32), v46);
										v221 = and_r(v197, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v198, v182, v183);
											v226 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v227 = (v198 as u64);
											v228 = v227.wrapping_mul(8u64);
											v229 = add64(v226, splat64(v228 as u64));
											v230 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v232 = lt64s(v225, v230);
											v233 = and_r(v221, v232);
											v234 = bic_r(v221, v232);
											v235 = bsl_w(v233, v225, v199);
											v236 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v237 = bsl_w(v234, v236, v235);
											{ let i = words2(iota(0)); stj_u64(v221, v237, |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v239 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v240 = add64(v239, splat64(v228 as u64));
											v241 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v243 = lt64s(v241, v225);
											v244 = and_r(v221, v243);
											v245 = bic_r(v221, v243);
											v246 = bsl_w(v244, v225, v200);
											v247 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v248 = bsl_w(v245, v247, v246);
											{ let i = words2(iota(0)); stj_u64(v221, v248, |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v250 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v251 = v227.wrapping_mul(4u64);
											v252 = add64(v250, splat64(v251 as u64));
											v253 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v254 = v253;
											v255 = bic_r(v221, v254);
											v256 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v257 = add64(v256, splat64(v228 as u64));
											v258 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v261 = orr_r(v253, ne64(v225, v258));
											v262 = and_r(v221, v261);
											v263 = bic_r(v221, v261);
											v265 = bsl_r(v263, splat(0u32 as u32), bsl_r(v262, splat(1u32 as u32), v201));
											v266 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v251 as u64))) as *const u8, iota(0), 24);
											{ let i = words2(iota(0)); stj_u32(v221, add_r(v266, v265), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v251 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v225, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v270 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v271 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v273 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v274 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v276 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v277 = fla((cx.fp as u64).wrapping_add(33792), 16);
											i4899ec5747c1e171(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v225, v273, v162, v276);
											v279 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v221, 16);
											v282 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v283 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v284 = add64(v283, splat64(v228 as u64));
											v285 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v285, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v287 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v288 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v289 = add64(v288, splat64(v228 as u64));
											v290 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v290, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v292 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v293 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v294 = add64(v293, splat64(v228 as u64));
											v295 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v295, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v297 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v298 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v299 = add64(v298, splat64(v228 as u64));
											v300 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v300, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v302 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i77e9c29e3eb22874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v282, v270);
											v304 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v221, 16);
											v308 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v310 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v311 = bsl_w(v221, v308, v202);
											v312 = bsl_w(v221, v310, v203);
											v313 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i8e93ee3f396af2a4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v292, v270);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v221, 16);
											v318 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v320 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v321 = bsl_w(v221, v318, v204);
											v322 = bsl_w(v221, v320, v205);
											{ let i = words2(iota(0)); stj_u64(v221, v311, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v312, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v321, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v322, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v327 = bic_r(v221, v49);
											v328 = any(&v327);
											if v328 {
												v331 = v198.wrapping_add(1u32);
												(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v327, v331, v237, v248, v265, v311, v312, v321, v322);
												continue 'l25;
											} else {
												(v208, v209, v210, v211, v212, v213, v214) = (v237, v248, v265, v311, v312, v321, v322);
												break 'b33;
											}
										} else {
											(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
											break 'b33;
										}
									} else {
										(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
										break 'b33;
									}
								}
								v215 = bic_r(v178, v49);
								v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v164);
								v217 = any(&v215);
								if v217 {
									v334 = add_r(v162, splat(1u32 as u32));
									(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v215, v334, v194, v216, v208, v209, v210, v211, v212, v213, v214);
									continue 'l17;
								} else {
									v174 = v194;
									break 'b24;
								}
							}
						} else {
							v174 = v163;
							break 'b24;
						}
					} else {
						v174 = v163;
						break 'b24;
					}
				}
				(v337, v338, v339, v340) = (v50, 0u32, splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v341 = any(&v337);
					if v341 {
						v344 = clt_r(splat(v338 as u32), v46);
						v345 = and_r(v337, v344);
						v346 = any(&v345);
						if v346 {
							'b42: {
								v349 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), [(v42 as u64); 8], &v345, 104);
								v351 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v352 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v353 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v354 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v361 = bsl_r(v345, add_r(v352, mul_r(add_r(mul_r(add_r(mul_r(v44, v354), v45), splat(6u32 as u32)), splat(v338 as u32)), splat(64u32 as u32))), v339);
								v363 = add64(splat64(v43 as u64), cat_w(v361, R([vdupq_n_u32(0); 2])));
								v364 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v365 = (v338 as u64);
								v366 = v365.wrapping_mul(8u64);
								v368 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v361); stj_u64(v345, v368, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v370 = add_r(v361, splat(8u32 as u32));
								v372 = add64(splat64(v43 as u64), cat_w(v370, R([vdupq_n_u32(0); 2])));
								v373 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v375 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v370); stj_u64(v345, v375, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(v361, splat(16u32 as u32));
								v379 = add64(splat64(v43 as u64), cat_w(v377, R([vdupq_n_u32(0); 2])));
								v380 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v382 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v377); stj_u64(v345, v382, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v384 = add_r(v361, splat(24u32 as u32));
								v386 = add64(splat64(v43 as u64), cat_w(v384, R([vdupq_n_u32(0); 2])));
								v387 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v389 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v384); stj_u64(v345, v389, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v391 = add_r(v361, splat(32u32 as u32));
								v393 = add64(splat64(v43 as u64), cat_w(v391, R([vdupq_n_u32(0); 2])));
								v394 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v396 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v391); stj_u64(v345, v396, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v398 = add_r(v361, splat(40u32 as u32));
								v400 = add64(splat64(v43 as u64), cat_w(v398, R([vdupq_n_u32(0); 2])));
								v401 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v403 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v398); stj_u64(v345, v403, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v405 = add_r(v361, splat(56u32 as u32));
								v407 = add64(splat64(v43 as u64), cat_w(v405, R([vdupq_n_u32(0); 2])));
								v408 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v409 = v365.wrapping_mul(4u64);
								v411 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v409 as u64))) as *const u8, iota(0), 24);
								v412 = (v338 == 0u32);
								if v412 {
									v415 = bsl_r(v345, v174, splat(if v412 { u32::MAX } else { 0 }));
									v418 = v415;
									break 'b42;
								} else {
									v418 = splat(if v412 { u32::MAX } else { 0 });
									break 'b42;
								}
							}
							v419 = v418;
							v420 = and_r(v345, v419);
							v421 = bic_r(v345, v419);
							v423 = bsl_r(v421, splat(0u32 as u32), bsl_r(v420, splat(65536u32 as u32), v340));
							{ let i = words2(v405); stj_u32(v345, orr_r(v411, v423), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v426 = bic_r(v345, v49);
							v427 = any(&v426);
							if v427 {
								v429 = v338.wrapping_add(1u32);
								(v337, v338, v339, v340) = (v426, v429, v361, v423);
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

/// `state_live`, called.
pub(super) unsafe fn ife693ae17cd2f843(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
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
		v5 = if985a4598842b976(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = id5d25765f4c5a288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, splat(a2 as u32));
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

/// `clif_f16_first_child`, called.
pub(super) unsafe fn ife9a8c937e76ad40(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i2f87bb8829a640be(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `cache_open_open_inner`, called.
pub(super) unsafe fn ifec2bbb9c39fd95d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v146: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					if v139 {
						v146 = 1u32;
						break 'b18;
					} else {
						v146 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					if ((!v139)) {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_form`, called.
pub(super) unsafe fn ifec66faf3ca05934(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `refs_header`'s chunk of every lane.
pub(super) unsafe fn iff5a223f484b2908(cx: Cx) {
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
	i20287b8a136fd758(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe fn iffa29dcb8111d0b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `merge_rowsout_items_n`, called.
pub(super) unsafe fn iffbc459479ad99b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v19 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v29, v25);
		v32 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v35);
		v37 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (cx.fp as u64).wrapping_add(25088);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				v51 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (cx.fp as u64).wrapping_add(32000);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `wv_holds`, called.
pub(super) unsafe fn iffffbee9000e5b86(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v2 = k;
		v17 = i099718a45bd3b0ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i099718a45bd3b0ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}


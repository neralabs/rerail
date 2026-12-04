//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96e29e41053aee80(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i2f14842d3e188e6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97078d4c70049b6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i6333e068dd67f89d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i40962b2763c11eb4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i973e351afc8d5f1f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpyb((cx.fp as u64 + 5120), (cx.fp as u64 + 4096), &v2, 32);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i974d3c2388322481(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(v13, v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v13)))), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v13.0[r], vdupq_n_u32(31))))))), v17);
					if v30 {
						v55 = bsl_r(v29, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v29, v55, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i977b91b1033bfdf0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	v4 = k;
	v42 = (l64(a3)[first(&v4)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v4, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 47104);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v4, v56);
		v58 = bic_r(v4, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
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
				v122 = fla(cx.fp as u64 + 19968, 144);
				v123 = fla(cx.fp as u64 + 24576, 144);
				v124 = (l64(v71)[first(&v119)] as u64);
				v125 = (l64(v77)[first(&v119)] as u64);
				ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v48, v124, v125);
				v127 = fla(cx.fp as u64 + 44544, 144);
				cpyb((cx.fp as u64 + 24576), (cx.fp as u64 + 44544), &v119, 144);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 24576), &v119, 144);
				v131 = lda_u32(add64(v71, splat64(4u64 as u64)), v119);
				v132 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v48, v131);
				v133 = i094146a53e234a12(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v122);
				v134 = fla(cx.fp as u64 + 20076, 144);
				v135 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v136 = (((cx.fp as u64 + 20076).wrapping_add(first(&v119) as u64 * 144)) as *const u32).read_unaligned();
				v137 = ia1701c397be095f6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v122, v136, v90);
				v141 = add64(v132, cat_w(add_r(v133, mul_r(splat(4u32 as u32), v137)), R([vdupq_n_u32(0); 1])));
				v142 = fla(cx.fp as u64 + 20012, 144);
				v143 = ld_u32(((cx.fp as u64 + 20012)) as *const u8, iota(0), 144);
				sta_u32(v141, v119, add_r(v143, v90));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2137858498cba4f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9793bdadcbcddefc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v9: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v31: i64;
	let mut v32: i64;
	let mut v33: i64;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v72: u64;
	let mut v73: bool;
	let mut v60: bool;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v93: i64;
	let mut v63: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v83: bool;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: i64;
	'b3: {
		v0 = R([vdupq_n_u32(0); 1]);
		v3 = k;
		v9 = 0u32;
		v26 = i232e60d41f7e58d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v3, a0, a2);
		v27 = (v26 & 65535u32);
		if ((v27 == 42u32)) {
			v31 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v32 = (a2 as i64);
			v33 = i804fdfe1dd34c571(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a2);
			i3546b1e06686cde2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a1, 3u32, v31, v32, v33, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			(v38, v39) = (v9, v3);
			break 'b3;
		} else {
			if ((v27 == 46u32)) {
				'b10: {
					v42 = a0.wrapping_add(16u64);
					v43 = (((v42 as u64)) as *const u64).read_unaligned();
					v48 = ((((328u32.wrapping_add(8u32.wrapping_mul(a2)) as u64)).wrapping_add(4u64)) as u64);
					v50 = (((v43.wrapping_add(v48) as u64)) as *const u32).read_unaligned();
					if ((v50 == 0u32)) {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						(v58, v59) = (v0, 0u32);
						break 'b10;
					} else {
						(v58, v59) = (v3, v9);
						break 'b10;
					}
				}
				v60 = any(&v58);
				if v60 {
					v63 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
					v64 = (a2 as i64);
					v65 = (((v42 as u64)) as *const u64).read_unaligned();
					v67 = (((v65.wrapping_add(v48) as u64)) as *const u32).read_unaligned();
					i3d02b41a31e4f4a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v58, a1, 4u32, v63, v64, ((v67 as i64)), (0i64 as i64), (0i64 as i64), (0i64 as i64));
					(v38, v39) = (v59, v58);
					break 'b3;
				} else {
					(v38, v39) = (v59, v58);
					break 'b3;
				}
			} else {
				if ((v27 == 44u32)) {
					'b17: {
						v72 = (cx.fp as u64 + 1280);
						v73 = i04908d2224e550b0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a2, v72);
						if ((!v73)) {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							(v81, v82) = (v0, 1u32);
							break 'b17;
						} else {
							(v81, v82) = (v3, v9);
							break 'b17;
						}
					}
					v83 = any(&v81);
					if v83 {
						v86 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v87 = (a2 as i64);
						v88 = (((v72 as u64)) as *const i64).read_unaligned();
						i6680ee9b546f16a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v81, a1, 5u32, splat64(v86 as u64), splat64(v87 as u64), splat64(v88 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v38, v39) = (v82, v81);
						break 'b3;
					} else {
						(v38, v39) = (v82, v81);
						break 'b3;
					}
				} else {
					if ((v27 == 43u32)) {
						v93 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						i3546b1e06686cde2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a1, 6u32, v93, ((a2 as i64)), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v38, v39) = (v9, v3);
						break 'b3;
					} else {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						(v38, v39) = (2u32, v0);
						break 'b3;
					}
				}
			}
		}
	}
	return (if any(&v39) { 4294967295u32 } else { v38 });
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d4bf44b3172be7(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25164, 104);
			v102 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v103 = mul_r(splat(2u32 as u32), v102);
			v104 = fla(cx.fp as u64 + 25180, 104);
			v105 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(v103, v105), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i6d96d8e4cddf4195(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9806f06f1950e29d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(v22, v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = mul_r(splat(5u32 as u32), v22);
					v47 = add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v63 = add_r(v60, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v72 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32))));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v81 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i8e364a0a524962eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, splat64(a3 as u64), a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v55); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v101 = add_r(v98, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32))));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v124 = bsl_r(v38, add_r(v22, splat(1u32 as u32)), v22);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v124, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
					continue 'l1;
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

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i980aa7247856ac64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i81945b3ffeb5400f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i81945b3ffeb5400f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i985c5da37faf2a20(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla(cx.fp as u64 + 9728, 48);
					cpy(at((cx.fp as u64 + 9728), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla(cx.fp as u64 + 9760, 48);
					v58 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla(cx.fp as u64 + 9764, 48);
					v63 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = i8af909a1615c495b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i15ee4eb8baefc9e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9863b814aced7d66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 38400);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(16u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9873c623b742452b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v15 = (l64(a4)[first(&v3)] as u64);
		v17 = eq64(a4, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
			v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
			v24 = cne_r(v23, a2);
			v25 = v24;
			v26 = bic_r(v3, v25);
			v27 = add_r(a1, splat(4u32 as u32));
			v30 = ld_u32(base_on(&v26, 0u64.wrapping_add((a0 as u64))), ix_on(v26, v27), 1);
			v33 = orr_r(v24, cne_r(v30, splat(a3 as u32)));
			v34 = and_r(v3, v33);
			v35 = bic_r(v3, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48) = (v35, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v34);
				'l6: loop {
					'b11: {
						v49 = any(&v44);
						if v49 {
							v57 = clt_r(v45, splat(a3 as u32));
							v58 = and_r(v44, v57);
							v59 = any(&v58);
							if v59 {
								v62 = add64(v22, splat64(8u64 as u64));
								v66 = lda_u16(add64(v62, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 1]))), v58);
								v68 = bsl_r(v58, v66, v46);
								v72 = lda_u32(add64(a4, mul64(cat_w(v45, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
								v74 = cne_r(v68, v72);
								v75 = and_r(v58, v74);
								v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v47);
								v77 = orr_r(v48, v75);
								v78 = bic_r(v58, v77);
								v79 = any(&v78);
								if v79 {
									v83 = bsl_r(v78, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48) = (v78, v83, v68, v76, v77);
									continue 'l6;
								} else {
									(v51, v52) = (v77, v76);
									break 'b11;
								}
							} else {
								(v51, v52) = (v48, v47);
								break 'b11;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b11;
						}
					}
					v53 = bic_r(v35, v51);
					v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
					v40 = v54;
					break 'b5;
				}
			} else {
				v40 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = i248f9523d9d4ffae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, a0, a1, a2, a3, v15);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i988d0d3535796c64(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i66fe7066f5be86c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98a3753b08ddcc79(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = iecc687afc7fc15d3(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = iecc687afc7fc15d3(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = i9ee00f55477a3ef0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98ce5c6c4580df03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: i64;
	let mut v49: i32;
	let mut v55: u64;
	let mut v58: u64;
	v2 = k;
	v15 = (((a0 as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a1.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1 as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64 + 18688);
	(((v27 as u64)) as *mut u64).write_unaligned(v15);
	v29 = (cx.fp as u64 + 18696);
	(((v29 as u64)) as *mut u64).write_unaligned(a2);
	v31 = (cx.fp as u64 + 18704);
	(((v31 as u64)) as *mut u32).write_unaligned(v17);
	v33 = (cx.fp as u64 + 18708);
	(((v33 as u64)) as *mut u32).write_unaligned(v19);
	v35 = (cx.fp as u64 + 18712);
	(((v35 as u64)) as *mut u32).write_unaligned(v21.wrapping_sub(1u32));
	v38 = (cx.fp as u64 + 18716);
	(((v38 as u64)) as *mut u32).write_unaligned(v23);
	v40 = (cx.fp as u64 + 18720);
	(((v40 as u64)) as *mut u32).write_unaligned(v24);
	v42 = (cx.fp as u64 + 18724);
	v43 = v26.wrapping_add(112u32);
	v46 = (((v43 & ((!7u32)))) as i64);
	v49 = (((a2.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
	(((v42 as u64)) as *mut u32).write_unaligned(((v46.wrapping_add((((v49 as i64)).wrapping_mul((8i64 as i64)))) as u32)));
	v55 = v27.wrapping_add(40u64);
	{ let f = [(a1.wrapping_add(232u64) as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v55 as u64) as *mut u8, 240); }
	v58 = (cx.fp as u64 + 27648);
	{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 280); }
	return ;
}

/// `i128_max`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98d4623904159fd1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpyb((cx.fp as u64 + 4096), (cx.fp as u64 + 3328), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpyb((cx.fp as u64 + 1024), (cx.fp as u64 + 4096), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1024), &v0, 16);
	return ;
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98e3dc7fa44b909f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i48e35d80661a6b13(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i48e35d80661a6b13(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98f10227acb6a1be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9923a1faa3316064(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v11);
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v15);
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v22);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v25);
		v27 = fla(cx.fp as u64 + 7168, 168);
		v29 = splat(if ((v12 == v12)) { u32::MAX } else { 0 });
		v30 = bic_r(v3, v29);
		v32 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v33 = bic_r(v3, v32);
		v34 = orr_r(v30, v33);
		v36 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v37 = bic_r(v3, v36);
		v38 = orr_r(v34, v37);
		v40 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
		v41 = bic_r(v3, v40);
		v42 = orr_r(v38, v41);
		v43 = any(&v42);
		if v43 {
			i6bdfb9320d63db4e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, splat64(v12 as u64), splat64(v13 as u64), splat64(v16 as u64), splat64(v18 as u64), splat64(v20 as u64), splat64(v23 as u64), splat64(v26 as u64));
			v46 = fla(cx.fp as u64 + 25600, 168);
			cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 25600), &v3, 168);
			break 'b3;
		} else {
			i71d5f4c2eda5f3be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 25600), &v3, 168);
			break 'b3;
		}
	}
	v53 = fla(cx.fp as u64 + 12800, 168);
	cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7168), &v3, 168);
	return ;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9933775d5da19263(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ie4a121053d49f7ca(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i995205143545d75d(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v184: u32;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v189: u32;
	let mut v193: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: u32;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v257: R<2>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v260: R<2>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: bool;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v467: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v353: R<1>;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v410: u32;
	let mut v385: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v394: R<2>;
	let mut v398: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v401: u32;
	let mut v402: u32;
	let mut v405: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v421: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = 0u32;
		v54 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v94 = (cx.fp as u64 + 60416);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v16, v14, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v16, v14, v97);
			v105 = v12.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v13.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v15.wrapping_add(v114);
			v116 = v16.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v43.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v164 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v164);
				v166 = (cx.fp as u64 + 43520);
				{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v166 as u64) as *mut u8, 176); }
				v168 = (((v108 as u64)) as *const u64).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v10, v166, ((v168 as u32)));
				v172 = (((v105.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v172);
				v175 = (((v170.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v176 = (v175 as u32);
				v180 = v165.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v176)) as u64)));
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v184 = 400u32.wrapping_add(4u32.wrapping_mul(v176.wrapping_add(1u32)));
				if ((v181 > 0u32)) {
					v189 = v181;
					break 'b28;
				} else {
					v189 = 1u32;
					break 'b28;
				}
			}
			v193 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v116, 2u32, ((v184.wrapping_add(40u32.wrapping_mul(v189)) as u64)));
			if ((!v193)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v117)) {
						(v199, v200) = (0u32, 0u32);
						'l33: loop {
							v205 = (((v165.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v199)) as u64))) as u64)) as *const u32).read_unaligned();
							v206 = v200.wrapping_add(v205);
							v207 = v199.wrapping_add(1u32);
							if ((v207 < v117)) {
								(v199, v200) = (v207, v206);
								continue 'l33;
							} else {
								v210 = v206;
								break 'b34;
							}
						}
					} else {
						v210 = 0u32;
						break 'b34;
					}
				}
				v211 = fla(cx.fp as u64 + 30720, 168);
				v212 = fla(cx.fp as u64 + 36096, 168);
				ib7a6d2737873d915(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v170, v173, v117);
				v214 = fla(cx.fp as u64 + 55296, 168);
				cpyb((cx.fp as u64 + 36096), (cx.fp as u64 + 55296), &v10, 168);
				cpyb((cx.fp as u64 + 30720), (cx.fp as u64 + 36096), &v10, 168);
				v217 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v10, v91, v170, v117);
				if ((0u32 < v217)) {
					(v224, v225, v226, v227, v228, v229, v230, v231, v232, v233, v234) = (0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), v210, splat(v44 as u32), splat(v44 as u32));
					'l39: loop {
						'b42: {
							v235 = add_r(splat(v224 as u32), v89);
							v236 = clt_r(v235, splat(v217 as u32));
							v237 = v236;
							v238 = any(&v237);
							if v238 {
								v242 = iec00f003658494c8(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v237, v211, v235);
								v243 = bsl_r(v237, v242, v236);
								v246 = v243;
								break 'b42;
							} else {
								v246 = v236;
								break 'b42;
							}
						}
						'b51: {
							v247 = fla(cx.fp as u64 + 42496, 8);
							v248 = v246;
							v249 = bic_r(v10, v248);
							v251 = bsl_r(v249, splat(0u32 as u32), bsl_r(v248, splat(1u32 as u32), v225));
							v252 = and_r(v89, splat(15));
							v253 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
							v254 = v90.checked_div(16u32).unwrap_or(0);
							if ((v254 <= 1u32)) {
								v257 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
								(v262, v263, v264) = (v251, 1u32, v226);
								'l45: loop {
									v265 = { let v = words1(v262); let l = words1(splat(v263 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v266 = iota(cx.lid0 % 32);
									v268 = cge_r(v266, splat(v263 as u32));
									v269 = bic_r(v10, v268);
									v271 = bsl_r(v269, v262, bsl_r(v268, v265, v264));
									v273 = cge_r(v252, splat(v263 as u32));
									v275 = bsl_r(v273, add_r(v262, v271), v262);
									v276 = v263.wrapping_shl(1u32 as u32);
									if ((v276 < 16u32)) {
										(v262, v263, v264) = (v275, v276, v271);
										continue 'l45;
									} else {
										v280 = { let v = words1(v275); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v280; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
										v282 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v275, v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v285 = fla(cx.fp as u64 + 45316, 8);
										v286 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v287 = (((cx.fp as u64 + 45568).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v287 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v289 = fla(cx.fp as u64 + 46592, 8);
										cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 45312), &v10, 8);
										(v292, v293, v294, v295) = (v271, v227, v228, v229);
										break 'b51;
									}
								}
							} else {
								v260 = fla(cx.fp as u64 + 45568, 4);
								(v302, v303, v304) = (v251, 1u32, v227);
								'l46: loop {
									v305 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v306 = iota(cx.lid0 % 32);
									v308 = cge_r(v306, splat(v303 as u32));
									v309 = bic_r(v10, v308);
									v311 = bsl_r(v309, v302, bsl_r(v308, v305, v304));
									v313 = cge_r(v252, splat(v303 as u32));
									v315 = bsl_r(v313, add_r(v302, v311), v302);
									v316 = v303.wrapping_shl(1u32 as u32);
									if ((v316 < 16u32)) {
										(v302, v303, v304) = (v315, v316, v311);
										continue 'l46;
									} else {
										'b56: {
											{ let v: R<1> = v315; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
											v322 = ceq_r(v252, splat(15u32 as u32));
											v323 = any(&v322);
											if v323 {
												v327 = add64(splat64(v43 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v328 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(v253); stj_u32(v322, v328, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b70: {
											if ((v254 <= 16u32)) {
												v336 = clt_r(v252, splat(v254 as u32));
												v337 = bic_r(v10, v336);
												v341 = ld_u32(base_on(&v336, 0u64.wrapping_add((v43 as u64))), ix_on(v336, v252), 4);
												v343 = bsl_r(v337, splat(0u32 as u32), bsl_r(v336, v341, v228));
												(v353, v354, v355) = (v343, 1u32, v229);
												'l62: loop {
													v356 = { let v = words1(v353); let l = words1(splat(v354 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v358 = cge_r(v306, splat(v354 as u32));
													v359 = bic_r(v10, v358);
													v361 = bsl_r(v359, v353, bsl_r(v358, v356, v355));
													v363 = cge_r(v252, splat(v354 as u32));
													v365 = bsl_r(v363, add_r(v353, v361), v353);
													v366 = v354.wrapping_shl(1u32 as u32);
													if ((v366 < 16u32)) {
														(v353, v354, v355) = (v365, v366, v361);
														continue 'l62;
													} else {
														v370 = fla(cx.fp as u64 + 45312, 8);
														v371 = sub_r(v365, v343);
														v373 = { let v = words1(v371); let l = words1(and_r(v253, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v373, v374), v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v378 = fla(cx.fp as u64 + 45316, 8);
														v379 = { let v = words1(v365); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v379, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v346, v347) = (v343, v361);
														break 'b70;
													}
												}
											} else {
												'b69: {
													if v120 {
														'b73: {
															if v120 {
																if ((0u32 < v254)) {
																	(v401, v402) = (0u32, 0u32);
																	'l74: loop {
																		v405 = v43.wrapping_add((((v401 as u64)).wrapping_mul(4u64)));
																		v406 = (((v405 as u64)) as *const u32).read_unaligned();
																		(((v405 as u64)) as *mut u32).write_unaligned(v402);
																		v408 = v402.wrapping_add(v406);
																		if v120 {
																			v421 = v401.wrapping_add(1u32);
																			if v120 {
																				if ((v421 < v254)) {
																					(v401, v402) = (v421, v408);
																					continue 'l74;
																				} else {
																					v410 = v408;
																					break 'b73;
																				}
																			} else {
																				v410 = v408;
																				break 'b73;
																			}
																		} else {
																			v410 = v408;
																			break 'b73;
																		}
																	}
																} else {
																	v410 = 0u32;
																	break 'b73;
																}
															} else {
																v410 = 0u32;
																break 'b73;
															}
														}
														(((v43.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v410);
														break 'b69;
													} else {
														break 'b69;
													}
												}
												v385 = fla(cx.fp as u64 + 45312, 8);
												v389 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v253, 4);
												v390 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v389, v390), v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v394 = fla(cx.fp as u64 + 45316, 8);
												v398 = (((v43.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v398 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v346, v347) = (v228, v229);
												break 'b70;
											}
										}
										v349 = fla(cx.fp as u64 + 45312, 8);
										v350 = fla(cx.fp as u64 + 46592, 8);
										cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 45312), &v10, 8);
										(v292, v293, v294, v295) = (v226, v311, v346, v347);
										break 'b51;
									}
								}
							}
						}
						'b57: {
							v296 = fla(cx.fp as u64 + 46592, 8);
							v297 = fla(cx.fp as u64 + 42752, 8);
							cpyb((cx.fp as u64 + 42752), (cx.fp as u64 + 46592), &v10, 8);
							cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 42752), &v10, 8);
							v300 = any(&v248);
							if v300 {
								v429 = bsl_r(v248, splat(v184 as u32), v230);
								v430 = (((v180 as u64)) as *const u32).read_unaligned();
								v431 = bsl_r(v248, splat(v430 as u32), v231);
								v433 = add_r(v429, mul_r(splat(32u32 as u32), v431));
								v434 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v439 = add_r(v433, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v232 as u32), v434)), splat(0u32 as u32))));
								{ let i = words1(v439); stj_u32(v248, splat(v117 as u32), |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v443 = bsl_r(v248, splat(v184 as u32), v233);
								v444 = (((v180 as u64)) as *const u32).read_unaligned();
								v445 = bsl_r(v248, splat(v444 as u32), v234);
								v447 = add_r(v443, mul_r(splat(32u32 as u32), v445));
								v448 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v453 = add_r(v447, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v232 as u32), v448)), splat(1u32 as u32))));
								{ let i = words1(v453); stj_u32(v248, v235, |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v459, v460, v461, v462) = (v429, v431, v443, v445);
								break 'b57;
							} else {
								(v459, v460, v461, v462) = (v230, v231, v233, v234);
								break 'b57;
							}
						}
						v463 = fla(cx.fp as u64 + 42500, 8);
						v464 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v465 = (((cx.fp as u64 + 42500).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
						v466 = v232.wrapping_add(v465);
						v467 = v224.wrapping_add(v90);
						if ((v467 < v217)) {
							(v224, v225, v226, v227, v228, v229, v230, v231, v232, v233, v234) = (v467, v251, v292, v293, v294, v295, v459, v460, v466, v461, v462);
							continue 'l39;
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

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9962c9f5801e10d3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: i64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v186: bool;
	let mut v176: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v188: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v216: bool;
	let mut v370: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v363: R<1>;
	let mut v462: R<1>;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v343: u64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = (l64(a0)[first(&v6)] as u64);
	v34 = eq64(a0, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = any(&v35);
	if v36 {
		v38 = add64(a0, splat64(328u64 as u64));
		v39 = lda_u32(v38, v6);
		v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v41 = lda_u32(v38, v6);
		v42 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v41); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v43 = add64(a0, splat64(240u64 as u64));
		v45 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
		v46 = i9933775d5da19263(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v43, v45, v40);
		v48 = ceq_r(v46, splat(0u32 as u32));
		v49 = and_r(v6, v48);
		v50 = bic_r(v6, v49);
		v51 = any(&v50);
		if v51 {
			'b7: {
				v55 = fla(cx.fp as u64 + 12288, 32);
				v57 = lda_u32(add64(a0, splat64(312u64 as u64)), v50);
				v59 = ceq_r(v57, splat(2u32 as u32));
				v60 = bic_r(v50, v59);
				v61 = mul_r(v42, splat(128u32 as u32));
				v63 = bsl_r(v60, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
				v64 = fla(cx.fp as u64 + 13312, 32);
				v65 = (l64(v43)[first(&v50)] as u64);
				v67 = eq64(v43, splat64(v65 as u64));
				v68 = bic_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					ibe62f49278e57da5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, v43, v40, splat(0u32 as u32), v63);
					v73 = fla(cx.fp as u64 + 41984, 32);
					cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v50, 32);
					break 'b7;
				} else {
					if1304e34ef8d576e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, v65, v40, 0u32, v63);
					v77 = fla(cx.fp as u64 + 41984, 32);
					cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v50, 32);
					break 'b7;
				}
			}
			'b10: {
				cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v50, 32);
				v81 = fla(cx.fp as u64 + 12304, 32);
				v82 = ld_u32(((cx.fp as u64 + 12304)) as *const u8, iota(0), 32);
				v83 = sub_r(v61, v82);
				v84 = fla(cx.fp as u64 + 12308, 32);
				v85 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v86 = add_r(v83, splat(128u32 as u32));
				v88 = clt_r(v85, v86);
				v89 = bic_r(v50, v88);
				v90 = bsl_r(v89, v86, v85);
				v91 = ceq_r(v46, splat(6u32 as u32));
				v92 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, a0, v55, splat(0u32 as u32));
				v93 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, a0, v55, splat(0u32 as u32), v91);
				v94 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v96 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, a0, v55, sub_r(v94, splat(1u32 as u32)));
				v97 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
				v99 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, a0, v55, sub_r(v97, splat(1u32 as u32)), v91);
				v100 = cgt_r(v83, splat(0u32 as u32));
				v101 = v100;
				v102 = and_r(v50, v101);
				v103 = bic_r(v50, v101);
				v104 = any(&v102);
				if v104 {
					v107 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)));
					v110 = v107;
					break 'b10;
				} else {
					v110 = splat64(v19 as u64);
					break 'b10;
				}
			}
			'b13: {
				v111 = bsl_w(v103, splat64((0i64 as i64) as u64), v110);
				if v104 {
					v114 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)), v91);
					v117 = v114;
					break 'b13;
				} else {
					v117 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v118 = bsl_w(v103, splat64((0i64 as i64) as u64), v117);
			(v120, v121) = (v50, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v122 = any(&v120);
					if v122 {
						v125 = clt_r(v121, v46);
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							v130 = fla(cx.fp as u64 + 15104, 48);
							v131 = cat_w(v121, R([vdupq_n_u32(0); 1]));
							v132 = mul64(v131, splat64(8u64 as u64));
							v133 = add64(v130, v132);
							v134 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v126, v121, v92, v93);
							sta_u64(v133, v126, v134);
							v136 = fla(cx.fp as u64 + 16640, 48);
							v137 = add64(v136, v132);
							v138 = lda_u64(v133, v126);
							v139 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v126, v121, v96, v99);
							v140 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
							v141 = ia90ab351844bcc15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v126, v138, v139, v140);
							sta_u64(v137, v126, v141);
							v143 = fla(cx.fp as u64 + 18176, 48);
							sta_u64(add64(v143, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v146 = fla(cx.fp as u64 + 19712, 48);
							v147 = add64(v146, v132);
							v148 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
							sta_u64(v147, v126, splat64(v148 as u64));
							v150 = fla(cx.fp as u64 + 21248, 48);
							v151 = add64(v150, v132);
							v152 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v126, v121, v111, v118);
							sta_u64(v151, v126, v152);
							v154 = fla(cx.fp as u64 + 22784, 48);
							v155 = add64(v154, v132);
							sta_u64(v155, v126, splat64(((!0u64)) as u64));
							v158 = fla(cx.fp as u64 + 25856, 48);
							sta_u64(add64(v158, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v161 = fla(cx.fp as u64 + 24320, 48);
							sta_u64(add64(v161, v132), v126, splat64(0u64 as u64));
							v164 = fla(cx.fp as u64 + 27392, 48);
							sta_u64(add64(v164, v132), v126, splat64(v148 as u64));
							v167 = fla(cx.fp as u64 + 28928, 24);
							sta_u32(add64(v167, mul64(v131, splat64(4u64 as u64))), v126, splat(0u32 as u32));
							v171 = bic_r(v126, v49);
							v172 = any(&v171);
							if v172 {
								v176 = bsl_r(v171, add_r(v121, splat(1u32 as u32)), v121);
								(v120, v121) = (v171, v176);
								continue 'l14;
							} else {
								(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
								break 'b19;
							}
						} else {
							(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
							break 'b19;
						}
					} else {
						(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b26: {
						v186 = any(&v179);
						if v186 {
							v191 = clt_r(v180, v90);
							v192 = and_r(v179, v191);
							v193 = any(&v192);
							if v193 {
								v196 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v192, a0, v55, v180);
								v197 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v192, a0, v55, v180, v91);
								v198 = v196;
								v201 = sub64(v198, v197);
								v202 = eor_r(v196, v197);
								v208 = bsl_r(v192, orr_r(v181, and_r(v91, lt64s(and_r(v202, eor_r(v196, v201)), splat64((0i64 as i64) as u64)))), v181);
								(v211, v212, v213, v214, v215) = (v192, splat(0u32 as u32), v182, v183, v185);
								'l27: loop {
									'b35: {
										v216 = any(&v211);
										if v216 {
											v226 = clt_r(v212, v46);
											v227 = and_r(v211, v226);
											v228 = any(&v227);
											if v228 {
												'b44: {
													v231 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v212, v196, v197);
													v232 = fla(cx.fp as u64 + 18176, 48);
													v233 = cat_w(v212, R([vdupq_n_u32(0); 1]));
													v234 = mul64(v233, splat64(8u64 as u64));
													v235 = add64(v232, v234);
													v236 = lda_u64(v235, v227);
													v238 = lt64s(v231, v236);
													v239 = and_r(v227, v238);
													v240 = bic_r(v227, v238);
													v241 = bsl_w(v239, v231, v213);
													v242 = lda_u64(v235, v240);
													v243 = bsl_w(v240, v242, v241);
													sta_u64(v235, v227, v243);
													v245 = fla(cx.fp as u64 + 19712, 48);
													v246 = add64(v245, v234);
													v247 = lda_u64(v246, v227);
													v249 = lt64s(v247, v231);
													v250 = and_r(v227, v249);
													v251 = bic_r(v227, v249);
													v252 = bsl_w(v250, v231, v214);
													v253 = lda_u64(v246, v251);
													v254 = bsl_w(v251, v253, v252);
													sta_u64(v246, v227, v254);
													v256 = fla(cx.fp as u64 + 28928, 24);
													v258 = add64(v256, mul64(v233, splat64(4u64 as u64)));
													v259 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
													v260 = v259;
													v261 = bic_r(v227, v260);
													v262 = fla(cx.fp as u64 + 21248, 48);
													v263 = add64(v262, v234);
													v264 = lda_u64(v263, v261);
													v267 = orr_r(v259, ne64(v231, v264));
													v268 = and_r(v227, v267);
													v269 = bic_r(v227, v267);
													v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(1u32 as u32), v215));
													v272 = lda_u32(v258, v227);
													sta_u32(v258, v227, add_r(v272, v271));
													sta_u64(v263, v227, v231);
													v276 = fla(cx.fp as u64 + 33280, 16);
													v277 = fla(cx.fp as u64 + 15104, 48);
													v279 = lda_u64(add64(v277, v234), v227);
													v280 = fla(cx.fp as u64 + 16640, 48);
													v282 = lda_u64(add64(v280, v234), v227);
													v283 = fla(cx.fp as u64 + 33792, 16);
													i6d2993c4d4eaedce(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v231, v279, v180, v282);
													v285 = fla(cx.fp as u64 + 41472, 16);
													cpyb((cx.fp as u64 + 33792), (cx.fp as u64 + 41472), &v227, 16);
													cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 33792), &v227, 16);
													v288 = fla(cx.fp as u64 + 34304, 16);
													v289 = fla(cx.fp as u64 + 22784, 48);
													v290 = add64(v289, v234);
													v291 = lda_u64(v290, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v291, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v293 = fla(cx.fp as u64 + 34312, 16);
													v294 = fla(cx.fp as u64 + 25856, 48);
													v295 = add64(v294, v234);
													v296 = lda_u64(v295, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v296, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v298 = fla(cx.fp as u64 + 34816, 16);
													v299 = fla(cx.fp as u64 + 24320, 48);
													v300 = add64(v299, v234);
													v301 = lda_u64(v300, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v301, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v303 = fla(cx.fp as u64 + 34824, 16);
													v304 = fla(cx.fp as u64 + 27392, 48);
													v305 = add64(v304, v234);
													v306 = lda_u64(v305, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v306, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v308 = fla(cx.fp as u64 + 35328, 16);
													v309 = (l64(v288)[first(&v227)] as u64);
													v311 = eq64(v288, splat64(v309 as u64));
													v312 = bic_r(v227, v311);
													v313 = (l64(v276)[first(&v227)] as u64);
													v315 = eq64(v276, splat64(v313 as u64));
													v316 = bic_r(v227, v315);
													v317 = orr_r(v312, v316);
													v318 = any(&v317);
													if v318 {
														iaa0c83e6a1b9bb3d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v288, v276);
														v322 = fla(cx.fp as u64 + 38400, 16);
														cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 38400), &v227, 16);
														break 'b44;
													} else {
														i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v309, v313);
														v326 = (cx.fp as u64 + 38400);
														cpy(at((cx.fp as u64 + 35328), iota(0), 16), [(v326 as u64); 16], &v227, 16);
														break 'b44;
													}
												}
												'b47: {
													cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 35328), &v227, 16);
													v330 = fla(cx.fp as u64 + 35840, 16);
													v331 = (l64(v298)[first(&v227)] as u64);
													v333 = eq64(v298, splat64(v331 as u64));
													v334 = bic_r(v227, v333);
													v335 = orr_r(v334, v316);
													v336 = any(&v335);
													if v336 {
														i98d4623904159fd1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v298, v276);
														v339 = fla(cx.fp as u64 + 38400, 16);
														cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 38400), &v227, 16);
														break 'b47;
													} else {
														iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v227, v331, v313);
														v343 = (cx.fp as u64 + 38400);
														cpy(at((cx.fp as u64 + 35840), iota(0), 16), [(v343 as u64); 16], &v227, 16);
														break 'b47;
													}
												}
												cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35840), &v227, 16);
												v347 = ld_u64(((cx.fp as u64 + 34304)) as *const u8, iota(0), 16);
												sta_u64(v290, v227, v347);
												v349 = ld_u64(((cx.fp as u64 + 34312)) as *const u8, iota(0), 16);
												sta_u64(v295, v227, v349);
												v351 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 16);
												sta_u64(v300, v227, v351);
												v353 = ld_u64(((cx.fp as u64 + 34824)) as *const u8, iota(0), 16);
												sta_u64(v305, v227, v353);
												v355 = bic_r(v227, v49);
												v356 = any(&v355);
												if v356 {
													v359 = bsl_r(v355, add_r(v212, splat(1u32 as u32)), v212);
													(v211, v212, v213, v214, v215) = (v355, v359, v243, v254, v271);
													continue 'l27;
												} else {
													(v218, v219, v220) = (v243, v254, v271);
													break 'b35;
												}
											} else {
												(v218, v219, v220) = (v213, v214, v215);
												break 'b35;
											}
										} else {
											(v218, v219, v220) = (v213, v214, v215);
											break 'b35;
										}
									}
									v221 = bic_r(v192, v49);
									v222 = bsl_r(v221, splat(if true { u32::MAX } else { 0 }), v184);
									v223 = any(&v221);
									if v223 {
										v363 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
										(v179, v180, v181, v182, v183, v184, v185) = (v221, v363, v208, v218, v219, v222, v220);
										continue 'l19;
									} else {
										v188 = v208;
										break 'b26;
									}
								}
							} else {
								v188 = v181;
								break 'b26;
							}
						} else {
							v188 = v181;
							break 'b26;
						}
					}
					(v366, v367, v368, v369) = (v50, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
					'l28: loop {
						v370 = any(&v366);
						if v370 {
							v373 = clt_r(v367, v46);
							v374 = and_r(v366, v373);
							v375 = any(&v374);
							if v375 {
								v378 = fla(cx.fp as u64 + 36864, 104);
								cpy(at((cx.fp as u64 + 36864), iota(0), 104), l64(v43), &v374, 104);
								v380 = fla(cx.fp as u64 + 36900, 104);
								v381 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 104);
								v382 = fla(cx.fp as u64 + 36952, 104);
								v383 = ld_u32(((cx.fp as u64 + 36952)) as *const u8, iota(0), 104);
								v390 = bsl_r(v374, add_r(v381, mul_r(add_r(mul_r(add_r(mul_r(v40, v383), v42), splat(6u32 as u32)), v367), splat(64u32 as u32))), v368);
								v391 = lda_u64(v43, v374);
								v393 = add64(v391, cat_w(v390, R([vdupq_n_u32(0); 1])));
								v394 = fla(cx.fp as u64 + 18176, 48);
								v395 = cat_w(v367, R([vdupq_n_u32(0); 1]));
								v396 = mul64(v395, splat64(8u64 as u64));
								v398 = lda_u64(add64(v394, v396), v374);
								sta_u64(v393, v374, v398);
								v400 = lda_u64(v43, v374);
								v403 = add64(v400, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v404 = fla(cx.fp as u64 + 19712, 48);
								v406 = lda_u64(add64(v404, v396), v374);
								sta_u64(v403, v374, v406);
								v408 = lda_u64(v43, v374);
								v411 = add64(v408, cat_w(add_r(v390, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v412 = fla(cx.fp as u64 + 22784, 48);
								v414 = lda_u64(add64(v412, v396), v374);
								sta_u64(v411, v374, v414);
								v416 = lda_u64(v43, v374);
								v419 = add64(v416, cat_w(add_r(v390, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v420 = fla(cx.fp as u64 + 25856, 48);
								v422 = lda_u64(add64(v420, v396), v374);
								sta_u64(v419, v374, v422);
								v424 = lda_u64(v43, v374);
								v427 = add64(v424, cat_w(add_r(v390, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v428 = fla(cx.fp as u64 + 24320, 48);
								v430 = lda_u64(add64(v428, v396), v374);
								sta_u64(v427, v374, v430);
								v432 = lda_u64(v43, v374);
								v435 = add64(v432, cat_w(add_r(v390, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v436 = fla(cx.fp as u64 + 27392, 48);
								v438 = lda_u64(add64(v436, v396), v374);
								sta_u64(v435, v374, v438);
								v440 = lda_u64(v43, v374);
								v443 = add64(v440, cat_w(add_r(v390, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v444 = fla(cx.fp as u64 + 28928, 24);
								v447 = lda_u32(add64(v444, mul64(v395, splat64(4u64 as u64))), v374);
								v450 = and_r(ceq_r(v367, splat(0u32 as u32)), v188);
								v451 = and_r(v374, v450);
								v452 = bic_r(v374, v450);
								v454 = bsl_r(v452, splat(0u32 as u32), bsl_r(v451, splat(65536u32 as u32), v369));
								sta_u32(v443, v374, orr_r(v447, v454));
								v457 = bic_r(v374, v49);
								v458 = any(&v457);
								if v458 {
									v462 = bsl_r(v457, add_r(v367, splat(1u32 as u32)), v367);
									(v366, v367, v368, v369) = (v457, v462, v390, v454);
									continue 'l28;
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
	} else {
		i560d8e19abc93355(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, a1);
		return ;
	}
}

